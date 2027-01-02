//! Fetch-and-cache for the held-out-final corpora (Silesia, Canterbury).
//!
//! `research/corpus/POLICY.md`: "Borrowed corpora are never committed
//! (size and third-party copyright). `bench/corpus.toml` pins each file
//! by URL + SHA-256; the harness fetches and caches, and refuses to run
//! on a checksum mismatch."
//!
//! [`parse_manifest`] reads `bench/corpus.toml`'s `[[file]]` entries;
//! [`fetch_and_cache`] resolves one entry by name, serving it from a
//! local on-disk cache keyed by its pinned hash when present and
//! refusing to return bytes that don't match the pin. An entry may carry
//! one or more `mirror = "..."` lines alongside its primary `url`;
//! [`fetch_and_cache`] tries `url` first, then each mirror in listed
//! order, against the one unchanged `sha256` pin, stopping at the first
//! source whose bytes verify (issue #875: a host's download going dark
//! should not block the whole gate). A source that fails with an I/O
//! error is retried `FETCH_ATTEMPTS` times before the next source
//! is tried (issue #1568: one connection reset on a mirrorless origin
//! was the whole pass); an HTTP status answer is not retried (issue
//! #1572). The pinned bytes
//! are the compressed download, not the corpus file itself:
//! [`decompress_silesia`] unwraps one Silesia file's bzip2 stream, and
//! [`extract_canterbury`] lists every file inside Canterbury's
//! gzip-compressed tarball.

use sha2::{Digest, Sha256};
use std::fmt;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Attempts per source on an I/O error. A checksum mismatch is never
/// retried: the same URL serves the same wrong bytes. Neither is an HTTP
/// status answer ([`FetchError::Status`]): a 404 stays a 404, and a 429
/// or 503 asks the client to back off, which an immediate retry ignores.
const FETCH_ATTEMPTS: usize = 3;

/// Longest a socket read may block, so a hung origin fails in about a
/// minute instead of the OS's TCP timeout (twelve minutes in #1568).
const READ_TIMEOUT: Duration = Duration::from_secs(60);

/// One `[[file]]` entry from `bench/corpus.toml`: a pinned download.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManifestEntry {
    /// Short handle used to look the entry up, e.g. `"dickens"`.
    pub name: String,
    /// Which held-out-final corpus this file belongs to, e.g. `"silesia"`.
    pub corpus: String,
    /// Where to download the (compressed) bytes from.
    pub url: String,
    /// Fallback download locations, tried in order after `url`, each
    /// verified against the same `sha256` pin. Populated from zero or
    /// more `mirror = "..."` lines inside the entry's `[[file]]` table.
    pub mirrors: Vec<String>,
    /// SHA-256, lowercase hex, of the bytes as downloaded from `url`.
    pub sha256: String,
}

/// Parses `bench/corpus.toml`'s `[[file]]` entries.
///
/// Hand-rolled rather than pulling in a TOML crate: the manifest's shape
/// is fixed (flat string key/value pairs inside repeated `[[file]]`
/// tables, no nesting, no inline tables) and small enough that a
/// dependency buys nothing a short line-based parser doesn't already
/// have. Unrecognized keys and blank/comment lines are ignored; a
/// well-formed manifest round-trips exactly (see `corpus_manifest_parses`
/// below).
#[must_use]
pub fn parse_manifest(toml: &str) -> Vec<ManifestEntry> {
    let mut entries = Vec::new();
    let mut current: Option<ManifestEntry> = None;
    for line in toml.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line == "[[file]]" {
            entries.extend(current.take());
            current = Some(ManifestEntry {
                name: String::new(),
                corpus: String::new(),
                url: String::new(),
                mirrors: Vec::new(),
                sha256: String::new(),
            });
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim().trim_matches('"');
        if let Some(entry) = current.as_mut() {
            match key.trim() {
                "name" => value.clone_into(&mut entry.name),
                "corpus" => value.clone_into(&mut entry.corpus),
                "url" => value.clone_into(&mut entry.url),
                "mirror" => entry.mirrors.push(value.to_string()),
                "sha256" => value.clone_into(&mut entry.sha256),
                _ => {}
            }
        }
    }
    entries.extend(current);
    entries
}

/// Why [`fetch_and_cache`] failed to return trustworthy bytes.
#[derive(Debug)]
pub enum FetchError {
    /// No `[[file]]` entry in the manifest has this `name`.
    UnknownName(String),
    /// The download failed or the local cache couldn't be read/written.
    Io(std::io::Error),
    /// The origin answered with an HTTP status of 400 or above.
    Status(u16),
    /// The fetched bytes' SHA-256 doesn't match the manifest's pin.
    ChecksumMismatch {
        /// The entry that failed verification.
        name: String,
        /// The manifest's pinned hash.
        expected: String,
        /// The hash actually computed over the downloaded bytes.
        actual: String,
    },
}

impl fmt::Display for FetchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownName(name) => write!(f, "no corpus.toml entry named {name:?}"),
            Self::Io(err) => write!(f, "fetch-and-cache I/O error: {err}"),
            Self::Status(code) => write!(f, "origin answered HTTP status {code}"),
            Self::ChecksumMismatch {
                name,
                expected,
                actual,
            } => write!(
                f,
                "checksum mismatch for {name:?}: expected {expected}, got {actual}"
            ),
        }
    }
}

impl std::error::Error for FetchError {}

impl From<std::io::Error> for FetchError {
    fn from(err: std::io::Error) -> Self {
        Self::Io(err)
    }
}

/// SHA-256 of `data`, lowercase hex.
#[must_use]
pub fn sha256_hex(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest {
        // `write!` never fails on a `String` target.
        use fmt::Write as _;
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}

/// Fetches the entry named `name` from `manifest`, using `cache_dir` as a
/// local on-disk cache keyed by the entry's pinned SHA-256. Verifies
/// every byte against that pin before returning it or writing it to the
/// cache; a checksum mismatch is [`FetchError::ChecksumMismatch`], never
/// a silently wrong result (`research/corpus/POLICY.md`, "refuses to run
/// on a checksum mismatch"). Tries the entry's `url`, then each of its
/// `mirrors` in order, stopping at the first source whose bytes verify;
/// a source failing with an I/O error is tried up to `FETCH_ATTEMPTS`
/// times before the next one, and one source refusing the request (issue #875) does not fail the fetch
/// as long as a later source still produces the pinned bytes.
///
/// # Errors
///
/// Returns [`FetchError::UnknownName`] if `manifest` has no entry called
/// `name`. If every source (`url` and `mirrors`) fails, returns the last
/// source's error: [`FetchError::Io`] if it was a download/cache failure,
/// [`FetchError::Status`] if the origin answered an HTTP error status,
/// or [`FetchError::ChecksumMismatch`] if it was a hash that didn't match
/// the entry's pin.
pub fn fetch_and_cache(
    manifest: &[ManifestEntry],
    name: &str,
    cache_dir: &Path,
) -> Result<Vec<u8>, FetchError> {
    fetch_and_cache_with(manifest, name, cache_dir, http_get)
}

fn fetch_and_cache_with(
    manifest: &[ManifestEntry],
    name: &str,
    cache_dir: &Path,
    fetch: impl Fn(&str) -> Result<Vec<u8>, FetchError>,
) -> Result<Vec<u8>, FetchError> {
    let entry = manifest
        .iter()
        .find(|entry| entry.name == name)
        .ok_or_else(|| FetchError::UnknownName(name.to_string()))?;

    // A hash-keyed cache file whose content doesn't match its own key
    // means the file was tampered with or truncated on disk; don't trust
    // it, fall through to refetch instead.
    let cache_path = cache_path_for(cache_dir, entry);
    if let Ok(cached) = std::fs::read(&cache_path)
        && sha256_hex(&cached) == entry.sha256
    {
        return Ok(cached);
    }

    let sources =
        std::iter::once(entry.url.as_str()).chain(entry.mirrors.iter().map(String::as_str));
    let mut last_err = None;
    for url in sources {
        let mut attempt = 0;
        let result = loop {
            attempt += 1;
            let result = fetch(url).and_then(|bytes| {
                let actual = sha256_hex(&bytes);
                if actual == entry.sha256 {
                    Ok(bytes)
                } else {
                    Err(FetchError::ChecksumMismatch {
                        name: name.to_string(),
                        expected: entry.sha256.clone(),
                        actual,
                    })
                }
            });
            if !matches!(result, Err(FetchError::Io(_))) || attempt == FETCH_ATTEMPTS {
                break result;
            }
        };
        match result {
            Ok(bytes) => {
                std::fs::create_dir_all(cache_dir)?;
                std::fs::write(&cache_path, &bytes)?;
                return Ok(bytes);
            }
            Err(err) => last_err = Some(err),
        }
    }
    // `sources` always yields `entry.url` first, so the loop above runs
    // at least once and `last_err` is always set by the time it exits.
    Err(last_err.expect("at least one source (entry.url) is always tried"))
}

fn cache_path_for(cache_dir: &Path, entry: &ManifestEntry) -> PathBuf {
    cache_dir.join(&entry.sha256)
}

fn http_get(url: &str) -> Result<Vec<u8>, FetchError> {
    let response = ureq::AgentBuilder::new()
        .timeout_read(READ_TIMEOUT)
        .build()
        .get(url)
        .call()
        .map_err(|err| fetch_error(&err))?;
    let mut bytes = Vec::new();
    response.into_reader().read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// Maps a `ureq` error to the one [`FetchError`] variant whose retry
/// policy fits it: an answered status is [`FetchError::Status`], every
/// transport failure is [`FetchError::Io`].
fn fetch_error(err: &ureq::Error) -> FetchError {
    match err {
        ureq::Error::Status(code, _) => FetchError::Status(*code),
        ureq::Error::Transport(_) => FetchError::Io(std::io::Error::other(err.to_string())),
    }
}

/// Decompresses one Silesia corpus file from its pinned bzip2 download
/// (`bench/corpus.toml`'s `silesia` entries are the bzip2-compressed
/// bytes as served, not the raw corpus file).
///
/// # Errors
///
/// Returns an error if `compressed` isn't a valid bzip2 stream.
pub fn decompress_silesia(compressed: &[u8]) -> std::io::Result<Vec<u8>> {
    let mut out = Vec::new();
    bzip2_rs::DecoderReader::new(compressed).read_to_end(&mut out)?;
    Ok(out)
}

/// Extracts every file from Canterbury's pinned gzip-compressed tarball
/// download (`bench/corpus.toml`'s `cantrbry` entry), as `(path, bytes)`
/// pairs in tarball order. Directory entries are skipped; nothing is
/// written to disk.
///
/// # Errors
///
/// Returns an error if `compressed` isn't a valid gzip stream, isn't a
/// valid tar archive once decompressed, or contains an entry whose path
/// isn't valid UTF-8.
pub fn extract_canterbury(compressed: &[u8]) -> std::io::Result<Vec<(String, Vec<u8>)>> {
    let gunzipped = flate2::read::GzDecoder::new(compressed);
    let mut archive = tar::Archive::new(gunzipped);
    let mut files = Vec::new();
    for entry in archive.entries()? {
        let mut entry = entry?;
        if !entry.header().entry_type().is_file() {
            continue;
        }
        let path = entry
            .path()?
            .to_str()
            .ok_or_else(|| {
                std::io::Error::new(std::io::ErrorKind::InvalidData, "non-UTF-8 tar entry path")
            })?
            .to_string();
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes)?;
        files.push((path, bytes));
    }
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::{
        FetchError, ManifestEntry, decompress_silesia, extract_canterbury, fetch_and_cache,
        fetch_and_cache_with, parse_manifest,
    };
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::Duration;

    #[test]
    fn corpus_manifest_parses() {
        let toml = r#"
            # a comment, and a blank line above

            [[file]]
            name = "dickens"
            corpus = "silesia"
            url = "https://example.invalid/dickens.bz2"
            sha256 = "abc123"

            [[file]]
            name = "cantrbry"
            corpus = "canterbury"
            url = "https://example.invalid/cantrbry.tar.gz"
            mirror = "https://mirror-one.invalid/cantrbry.tar.gz"
            mirror = "https://mirror-two.invalid/cantrbry.tar.gz"
            sha256 = "def456"
        "#;
        let entries = parse_manifest(toml);
        assert_eq!(
            entries,
            vec![
                ManifestEntry {
                    name: "dickens".to_string(),
                    corpus: "silesia".to_string(),
                    url: "https://example.invalid/dickens.bz2".to_string(),
                    mirrors: Vec::new(),
                    sha256: "abc123".to_string(),
                },
                ManifestEntry {
                    name: "cantrbry".to_string(),
                    corpus: "canterbury".to_string(),
                    url: "https://example.invalid/cantrbry.tar.gz".to_string(),
                    mirrors: vec![
                        "https://mirror-one.invalid/cantrbry.tar.gz".to_string(),
                        "https://mirror-two.invalid/cantrbry.tar.gz".to_string(),
                    ],
                    sha256: "def456".to_string(),
                },
            ]
        );
    }

    #[test]
    fn real_manifest_parses_to_thirteen_entries_with_valid_pins() {
        let entries = parse_manifest(include_str!("../corpus.toml"));
        assert_eq!(entries.len(), 13);
        for entry in &entries {
            assert_ne!(entry.name, "");
            assert!(
                entry.url.starts_with("https://"),
                "{} url isn't https",
                entry.name
            );
            for mirror in &entry.mirrors {
                assert!(
                    mirror.starts_with("https://"),
                    "{} mirror isn't https",
                    entry.name
                );
            }
            assert_eq!(entry.sha256.len(), 64, "{} has a malformed pin", entry.name);
            assert!(
                entry.sha256.chars().all(|c| c.is_ascii_hexdigit()),
                "{} pin isn't hex",
                entry.name
            );
        }
        assert_eq!(entries.iter().filter(|e| e.corpus == "silesia").count(), 12);
        assert_eq!(
            entries.iter().filter(|e| e.corpus == "canterbury").count(),
            1
        );
    }

    fn temp_cache_dir(label: &str) -> std::path::PathBuf {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("mothergod-bench-corpus-test-{label}-{n}"));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    fn manifest_with_one_entry(sha256: &str) -> Vec<ManifestEntry> {
        vec![ManifestEntry {
            name: "fixture".to_string(),
            corpus: "test".to_string(),
            url: "https://example.invalid/fixture".to_string(),
            mirrors: Vec::new(),
            sha256: sha256.to_string(),
        }]
    }

    fn manifest_with_one_entry_and_mirror(sha256: &str, mirror: &str) -> Vec<ManifestEntry> {
        vec![ManifestEntry {
            name: "fixture".to_string(),
            corpus: "test".to_string(),
            url: "https://example.invalid/fixture".to_string(),
            mirrors: vec![mirror.to_string()],
            sha256: sha256.to_string(),
        }]
    }

    #[test]
    fn fetch_and_cache_verifies_and_writes_the_cache() {
        let payload = b"held-out final bytes".to_vec();
        let expected = super::sha256_hex(&payload);
        let manifest = manifest_with_one_entry(&expected);
        let cache_dir = temp_cache_dir("hit");

        let fetched = payload.clone();
        let result = fetch_and_cache_with(&manifest, "fixture", &cache_dir, move |_url| {
            Ok(fetched.clone())
        });
        assert_eq!(result.unwrap(), payload);
        assert!(cache_dir.join(&expected).exists());
    }

    #[test]
    fn fetch_and_cache_falls_back_to_a_mirror_when_the_primary_fails() {
        let payload = b"mirrored bytes".to_vec();
        let expected = super::sha256_hex(&payload);
        let manifest =
            manifest_with_one_entry_and_mirror(&expected, "https://mirror.invalid/fixture");
        let cache_dir = temp_cache_dir("mirror-fallback");

        let fetched = payload.clone();
        let result = fetch_and_cache_with(&manifest, "fixture", &cache_dir, move |url| {
            if url == "https://mirror.invalid/fixture" {
                Ok(fetched.clone())
            } else {
                Err(FetchError::Io(std::io::Error::other(
                    "primary host refused",
                )))
            }
        });
        assert_eq!(result.unwrap(), payload);
        assert!(cache_dir.join(&expected).exists());
    }

    #[test]
    fn fetch_and_cache_retries_a_source_after_an_io_error() {
        let payload = b"second attempt bytes".to_vec();
        let expected = super::sha256_hex(&payload);
        let manifest = manifest_with_one_entry(&expected);
        let cache_dir = temp_cache_dir("retry");

        let calls = std::cell::Cell::new(0);
        let result = fetch_and_cache_with(&manifest, "fixture", &cache_dir, |_url| {
            calls.set(calls.get() + 1);
            if calls.get() == 1 {
                Err(FetchError::Io(std::io::Error::other("connection reset")))
            } else {
                Ok(payload.clone())
            }
        });
        assert_eq!(result.unwrap(), payload);
        assert_eq!(calls.get(), 2);
        assert!(cache_dir.join(&expected).exists());
    }

    #[test]
    fn fetch_and_cache_requests_a_source_once_when_it_answers_a_status() {
        let manifest = manifest_with_one_entry(&super::sha256_hex(b"never served"));
        let cache_dir = temp_cache_dir("status-once");

        let calls = std::cell::Cell::new(0);
        let result = fetch_and_cache_with(&manifest, "fixture", &cache_dir, |_url| {
            calls.set(calls.get() + 1);
            Err(FetchError::Status(429))
        });
        assert_eq!(calls.get(), 1);
        assert!(matches!(result, Err(FetchError::Status(429))));
    }

    #[test]
    fn fetch_error_maps_an_answered_status_to_status() {
        for code in [403, 404, 429, 503] {
            let response = ureq::Response::new(code, "refused", "").unwrap();
            assert!(matches!(
                super::fetch_error(&ureq::Error::Status(code, response)),
                FetchError::Status(c) if c == code
            ));
        }
    }

    #[test]
    fn http_get_maps_a_refused_connection_to_io() {
        // A bound-then-dropped loopback port refuses the connection: a
        // real `ureq::Error::Transport`, which has no public constructor.
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/", listener.local_addr().unwrap());
        drop(listener);
        assert!(matches!(super::http_get(&url), Err(FetchError::Io(_))));
    }

    #[test]
    fn fetch_and_cache_gives_up_after_the_attempt_budget_with_the_last_error() {
        let manifest = manifest_with_one_entry(&super::sha256_hex(b"never served"));
        let cache_dir = temp_cache_dir("retry-exhausted");

        let calls = std::cell::Cell::new(0);
        let result = fetch_and_cache_with(&manifest, "fixture", &cache_dir, |_url| {
            calls.set(calls.get() + 1);
            Err(FetchError::Io(std::io::Error::other(format!(
                "reset {}",
                calls.get()
            ))))
        });
        assert_eq!(calls.get(), super::FETCH_ATTEMPTS);
        assert!(
            matches!(result, Err(FetchError::Io(err)) if err.to_string() == format!("reset {}", super::FETCH_ATTEMPTS))
        );
    }

    #[test]
    fn fetch_and_cache_does_not_retry_a_checksum_mismatch() {
        let manifest = manifest_with_one_entry(&super::sha256_hex(b"pinned"));
        let cache_dir = temp_cache_dir("no-retry-mismatch");

        let calls = std::cell::Cell::new(0);
        let result = fetch_and_cache_with(&manifest, "fixture", &cache_dir, |_url| {
            calls.set(calls.get() + 1);
            Ok(b"other".to_vec())
        });
        assert_eq!(calls.get(), 1);
        assert!(matches!(result, Err(FetchError::ChecksumMismatch { .. })));
    }

    #[test]
    fn fetch_and_cache_serves_from_cache_without_fetching_again() {
        let payload = b"cached bytes".to_vec();
        let expected = super::sha256_hex(&payload);
        let manifest = manifest_with_one_entry(&expected);
        let cache_dir = temp_cache_dir("cached");

        fetch_and_cache_with(&manifest, "fixture", &cache_dir, {
            let payload = payload.clone();
            move |_url| Ok(payload.clone())
        })
        .unwrap();

        // A fetch closure that panics if called at all proves the second
        // call served the cache instead of re-fetching.
        let result = fetch_and_cache_with(&manifest, "fixture", &cache_dir, |_url| {
            panic!("should not re-fetch a cache hit")
        });
        assert_eq!(result.unwrap(), payload);
    }

    #[test]
    fn fetch_and_cache_rejects_a_checksum_mismatch_and_does_not_cache_it() {
        let manifest = manifest_with_one_entry(
            "0000000000000000000000000000000000000000000000000000000000000000",
        );
        let cache_dir = temp_cache_dir("mismatch");

        let result = fetch_and_cache_with(&manifest, "fixture", &cache_dir, |_url| {
            Ok(b"not what was pinned".to_vec())
        });
        assert!(matches!(result, Err(FetchError::ChecksumMismatch { .. })));
        assert!(
            std::fs::read_dir(&cache_dir).is_err(),
            "a rejected download must not be cached"
        );
    }

    #[test]
    fn fetch_and_cache_rejects_an_unknown_name() {
        let manifest = manifest_with_one_entry("abc123");
        let cache_dir = temp_cache_dir("unknown");
        let result = fetch_and_cache(&manifest, "does-not-exist", &cache_dir);
        assert!(matches!(result, Err(FetchError::UnknownName(name)) if name == "does-not-exist"));
    }

    /// Times [`failed_sources`] asks one source before it reports it.
    const SOURCE_ASKS: usize = 3;

    /// Every source of `entry` that does not serve the pinned bytes on its
    /// own, as `name: url: error`. [`fetch_and_cache`] stops at the first
    /// source that verifies, so it says nothing about the others (#2382).
    /// Each source gets a fresh cache: the cache is keyed by the pin they
    /// share, so a common one would answer for every source after the first
    /// that verified. A source is asked up to [`SOURCE_ASKS`] times with a
    /// `pause` between, because an outage of a minute or two outlasts
    /// [`fetch_and_cache`]'s immediate retries and is not a dead source.
    fn failed_sources(
        entry: &ManifestEntry,
        fetch: impl Fn(&str) -> Result<Vec<u8>, FetchError>,
        pause: impl Fn(),
    ) -> Vec<String> {
        std::iter::once(&entry.url)
            .chain(&entry.mirrors)
            .filter_map(|url| {
                let alone = ManifestEntry {
                    url: url.clone(),
                    mirrors: Vec::new(),
                    ..entry.clone()
                };
                let manifest = [alone];
                let cache_dir = temp_cache_dir("one-source");
                let ask = || fetch_and_cache_with(&manifest, &entry.name, &cache_dir, &fetch);
                let mut answer = ask();
                for _ in 1..SOURCE_ASKS {
                    if answer.is_ok() {
                        break;
                    }
                    pause();
                    answer = ask();
                }
                answer
                    .err()
                    .map(|err| format!("{}: {url}: {err}", entry.name))
            })
            .collect()
    }

    #[test]
    fn failed_sources_names_each_dead_source_around_a_live_one() {
        let payload = b"served by the middle source".to_vec();
        let mut manifest = manifest_with_one_entry_and_mirror(
            &super::sha256_hex(&payload),
            "https://live.invalid/",
        );
        let entry = &mut manifest[0];
        entry.mirrors.push("https://drifted.invalid/".to_string());

        let pauses = std::cell::Cell::new(0);
        let failed = failed_sources(
            entry,
            |url| match url {
                "https://live.invalid/" => Ok(payload.clone()),
                "https://drifted.invalid/" => Ok(b"other bytes".to_vec()),
                _ => Err(FetchError::Status(403)),
            },
            || pauses.set(pauses.get() + 1),
        );
        assert_eq!(failed.len(), 2, "{failed:?}");
        assert_eq!(pauses.get(), 2 * (SOURCE_ASKS - 1), "a live source waits");
        assert_eq!(
            failed[0],
            "fixture: https://example.invalid/fixture: origin answered HTTP status 403"
        );
        assert!(
            failed[1].starts_with("fixture: https://drifted.invalid/: checksum mismatch"),
            "{failed:?}"
        );
    }

    #[test]
    fn failed_sources_passes_a_source_that_recovers_on_the_last_ask() {
        let payload = b"back after an outage".to_vec();
        let manifest = manifest_with_one_entry(&super::sha256_hex(&payload));
        let pauses = std::cell::Cell::new(0);
        let failed = failed_sources(
            &manifest[0],
            |_url| {
                if pauses.get() < SOURCE_ASKS - 1 {
                    Err(FetchError::Io(std::io::Error::other("timed out")))
                } else {
                    Ok(payload.clone())
                }
            },
            || pauses.set(pauses.get() + 1),
        );
        assert!(failed.is_empty(), "{failed:?}");
    }

    #[test]
    #[ignore = "hits the real network; run explicitly with `cargo test -- --ignored` to smoke-test corpus.toml's pins"]
    fn fetch_and_cache_smoke_tests_the_real_pins() {
        let manifest = parse_manifest(include_str!("../corpus.toml"));
        let failed: Vec<String> = ["xml", "cantrbry"]
            .into_iter()
            .flat_map(|name| {
                let entry = manifest
                    .iter()
                    .find(|entry| entry.name == name)
                    .unwrap_or_else(|| panic!("corpus.toml has no {name:?} entry"));
                failed_sources(entry, super::http_get, || {
                    std::thread::sleep(Duration::from_secs(60));
                })
            })
            .collect();
        assert!(
            failed.is_empty(),
            "corpus.toml lists sources that do not serve their pin:\n{}",
            failed.join("\n")
        );
    }

    /// `bz2.compress(b"hello, mothergod bzip2 fixture, repeated repeated
    /// repeated repeated", 9)`. `bzip2-rs` is decode-only, so this fixture
    /// is generated externally rather than round-tripped through this
    /// crate.
    const BZIP2_FIXTURE: &[u8] = &[
        0x42, 0x5a, 0x68, 0x39, 0x31, 0x41, 0x59, 0x26, 0x53, 0x59, 0xe0, 0x5c, 0x5a, 0xda, 0x00,
        0x00, 0x12, 0x99, 0x80, 0x40, 0x04, 0x10, 0x00, 0x37, 0xe6, 0xd6, 0x50, 0x20, 0x00, 0x54,
        0x44, 0x0c, 0x81, 0xa6, 0x4c, 0x04, 0xaa, 0x78, 0x8c, 0xa3, 0x47, 0xa9, 0x81, 0x56, 0x61,
        0x7a, 0x98, 0xfd, 0x01, 0xd9, 0x42, 0xf4, 0x0c, 0x04, 0xb0, 0x23, 0xac, 0x53, 0x73, 0xde,
        0x21, 0x2f, 0x9c, 0xd4, 0x34, 0xe0, 0xac, 0x00, 0xb0, 0x79, 0x89, 0x17, 0x72, 0x45, 0x38,
        0x50, 0x90, 0xe0, 0x5c, 0x5a, 0xda,
    ];

    #[test]
    fn decompress_silesia_recovers_the_original_bytes() {
        let expected =
            b"hello, mothergod bzip2 fixture, repeated repeated repeated repeated".to_vec();
        assert_eq!(decompress_silesia(BZIP2_FIXTURE).unwrap(), expected);
    }

    #[test]
    fn decompress_silesia_rejects_a_non_bzip2_stream() {
        assert!(decompress_silesia(b"not a bzip2 stream at all").is_err());
    }

    /// Builds a gzip-compressed tarball in memory: `tar`/`flate2` write as
    /// well as read, so the fixture and the assertion both exercise this
    /// crate's own code, not an externally generated blob.
    fn build_tar_gz(files: &[(&str, &[u8])]) -> Vec<u8> {
        let gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        let mut builder = tar::Builder::new(gz);
        for (name, data) in files {
            let mut header = tar::Header::new_gnu();
            header.set_size(data.len() as u64);
            header.set_mode(0o644);
            header.set_cksum();
            builder.append_data(&mut header, name, *data).unwrap();
        }
        builder.into_inner().unwrap().finish().unwrap()
    }

    #[test]
    fn extract_canterbury_lists_every_file_with_its_bytes() {
        let archive = build_tar_gz(&[("alice29.txt", b"a text file"), ("ptt5", b"a fax file")]);
        let mut files = extract_canterbury(&archive).unwrap();
        files.sort_by(|a, b| a.0.cmp(&b.0));
        assert_eq!(
            files,
            vec![
                ("alice29.txt".to_string(), b"a text file".to_vec()),
                ("ptt5".to_string(), b"a fax file".to_vec()),
            ]
        );
    }

    #[test]
    fn extract_canterbury_rejects_a_non_gzip_stream() {
        assert!(extract_canterbury(b"not a gzip stream at all").is_err());
    }

    #[test]
    fn extract_canterbury_smoke_tests_a_larger_archive() {
        // Guards against an implementation that only handles single-block
        // tarballs: enough entries and bytes to span multiple gzip/tar
        // blocks.
        let payload = vec![b'x'; 20_000];
        let files: Vec<(String, Vec<u8>)> = (0..30)
            .map(|i| (format!("file-{i}.bin"), payload.clone()))
            .collect();
        let refs: Vec<(&str, &[u8])> = files
            .iter()
            .map(|(name, data)| (name.as_str(), data.as_slice()))
            .collect();
        let archive = build_tar_gz(&refs);
        let extracted = extract_canterbury(&archive).unwrap();
        assert_eq!(extracted.len(), 30);
        for (name, data) in &extracted {
            assert_eq!(data.len(), 20_000, "{name} has the wrong length");
        }
    }
}
