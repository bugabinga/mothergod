//! The fixture rewrites a `FORMAT_VERSION` bump owes (issue #1914): the
//! `tests/golden/` pairs re-recorded under the new version, and the
//! `tests/adversarial/` seeds re-stamped to it. `bump_fixtures` is the
//! binary over them.
//!
//! Hard rule 5 makes both a hand step otherwise, declared in the bump's PR
//! body from memory. Neither rewrite is its own check: a golden pair
//! written from `compress()` matches `compress()` by construction, so
//! [`bump_golden`] reports each pair's length and digest before and after,
//! for the PR body to paste, and the reviewer reads the declaration against
//! them. The seeds keep an independent check in `tests/adversarial.rs`,
//! which pins each to the error variant it must reach; [`seed_failures`]
//! reads the same rows so the binary fails before the suite does.
//!
//! [`bump_golden`] applies the rule of `tests/golden.rs` its
//! [`Predecessor`] names. Before the first release the pair is renamed to
//! the new version and the old one is gone (ADR-0063). From the first
//! release the old pair stays unchanged, because a frame a release wrote
//! must keep decoding (ADR-0050), and the new pair is written beside it.
//!
//! [`bump_superseded`] applies the same rule to `tests/golden/superseded/`,
//! the decode-only pairs an encoder-only regeneration parked there: before
//! the first release a pair below the new version decodes no more, so the
//! bump deletes it, and from the first release it stays.

use std::fs;
use std::io;
use std::mem::discriminant;
use std::path::{Path, PathBuf};

use mothergod::crc32::crc32;
use mothergod::{MAGIC, compress_level, decompress};

// The two rule files `tests/golden.rs` and `tests/adversarial.rs` read, so a
// naming rule or a pin has one home.
#[path = "../../tests/support/adversarial_pins.rs"]
mod adversarial_pins;
#[path = "../../tests/support/golden_name.rs"]
mod golden_name;

/// Offset of a frame's version byte, straight after [`MAGIC`].
const VERSION_OFFSET: usize = MAGIC.len();
/// A frame's header: [`MAGIC`], the version byte and the method byte.
const HEADER_LEN: usize = VERSION_OFFSET + 2;
/// Width of the CRC-32 that closes a frame (`docs/format/SPEC.md`).
const CHECK_LEN: usize = size_of::<u32>();

/// What one `.mgdc` file's bytes were, for the declaration in a bump's PR
/// body.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Digest {
    /// The file's length in bytes.
    pub len: usize,
    /// The CRC-32 of every byte before the last four: for a frame its own
    /// check value. The CRC-32 of the whole file is no digest, because a
    /// frame ends in its own CRC-32 and that makes the whole a constant.
    pub crc32: u32,
}

impl Digest {
    fn of(bytes: &[u8]) -> Self {
        Self {
            len: bytes.len(),
            crc32: crc32(&bytes[..bytes.len().saturating_sub(CHECK_LEN)]),
        }
    }
}

/// One golden pair re-recorded under a new version.
#[derive(Debug, PartialEq, Eq)]
pub struct Recorded {
    /// The pair's stem before, `v<old>-<name>`.
    pub from: String,
    /// The pair's stem after, `v<new>-<name>`.
    pub to: String,
    /// The old `.mgdc`.
    pub old: Digest,
    /// The new `.mgdc`, written by `compress_level` from the plaintext.
    pub new: Digest,
}

/// What a bump does with the pair it re-records: the one rule of
/// `tests/golden.rs` that changes at the first release.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Predecessor {
    /// Before the first release: the old pair is removed (ADR-0063).
    Delete,
    /// From the first release: the old pair stays unchanged (ADR-0050).
    Keep,
}

impl Predecessor {
    /// [`Self::Keep`] when [`release_sign`] finds one, [`Self::Delete`]
    /// when it finds none.
    #[must_use]
    pub fn of_signs(changelog: &str, tags: &str) -> Self {
        if release_sign(changelog, tags).is_some() {
            Self::Keep
        } else {
            Self::Delete
        }
    }
}

/// The first sign that a release exists, named for the bump's output: a
/// released version's heading in `changelog` (`## [0.1.0]` or `## [v0.1.0]`,
/// the two forms `release.yml`'s tag check lets a heading take), or a
/// `v<digit>...` line in `tags`, the output of `git tag --list`.
///
/// Two signs because nothing in the tree writes the heading: `release.yml`
/// drafts its notes from `## [Unreleased]` and renames nothing, so the
/// heading is a hand edit and the tag is the one thing publishing does
/// write. A checkout may carry no tag, so neither sign is the whole answer.
/// Keeping a pair is the harmless error, deleting one the unrecoverable
/// one, which is why either sign alone is enough (issue #2221).
#[must_use]
pub fn release_sign(changelog: &str, tags: &str) -> Option<String> {
    let versioned = |rest: &str| {
        rest.strip_prefix('v')
            .unwrap_or(rest)
            .starts_with(|c: char| c.is_ascii_digit())
    };
    let heading = changelog
        .lines()
        .find(|line| line.strip_prefix("## [").is_some_and(versioned));
    if let Some(heading) = heading {
        return Some(format!("CHANGELOG.md holds `{}`", heading.trim_end()));
    }
    tags.lines()
        .map(str::trim)
        .find(|tag| tag.starts_with('v') && versioned(tag))
        .map(|tag| format!("the tag `{tag}` exists"))
}

/// Re-records every pair in `dir` whose name declares a version below `to`
/// as `v<to>-<name>`, from the pair's plaintext at the level its name
/// declares, and disposes of the old pair as `predecessor` says. Pairs at
/// `to` and `dir`'s subdirectories (`superseded/`, [`bump_superseded`]'s) are left alone, and so
/// is a kept pair whose name a later version already carries, so a second
/// run is a no-op under either rule. Returns the pairs in name order.
///
/// # Errors
///
/// Fails on any I/O error, on a plaintext that is missing, when a pair
/// already exists under the new name, and when the new frame does not
/// decode to its plaintext. A failure can leave `dir` half-moved; the
/// working tree's `git checkout` is the undo.
pub fn bump_golden(dir: &Path, to: u8, predecessor: Predecessor) -> io::Result<Vec<Recorded>> {
    let mut stems = Vec::new();
    for path in sorted_files(dir)? {
        if path.extension().and_then(|e| e.to_str()) != Some("mgdc") {
            continue;
        }
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        stems.push(stem.to_owned());
    }
    let due: Vec<&String> = stems
        .iter()
        .filter(|stem| golden_name::declared_version(stem).is_some_and(|v| v < to))
        // Kept pairs pile up, one per version of a name; only the newest of
        // each name is the one a bump re-records.
        .filter(|stem| predecessor == Predecessor::Delete || !has_successor(&stems, stem))
        .collect();
    due.into_iter()
        .map(|stem| record(dir, stem, to, predecessor))
        .collect()
}

/// Deletes the pairs of `dir` (`tests/golden/superseded/`) whose name
/// declares a version below `to`, when `predecessor` is
/// [`Predecessor::Delete`]; under [`Predecessor::Keep`] it deletes nothing.
/// Returns the stems it removed, in name order. A `dir` that does not exist
/// holds none.
///
/// Before the first release a bump retires the old version (ADR-0063), so
/// a superseded pair at it fails `superseded_fixtures_still_decode` with
/// `UnsupportedVersion`. A pair at `to` is a current-version encoder-only
/// regeneration and stays.
///
/// # Errors
///
/// Fails on any I/O error other than a pair's plaintext already missing.
pub fn bump_superseded(dir: &Path, to: u8, predecessor: Predecessor) -> io::Result<Vec<String>> {
    if predecessor == Predecessor::Keep || !dir.exists() {
        return Ok(Vec::new());
    }
    let mut removed = Vec::new();
    for path in sorted_files(dir)? {
        if path.extension().and_then(|e| e.to_str()) != Some("mgdc") {
            continue;
        }
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        if golden_name::declared_version(stem).is_none_or(|v| v >= to) {
            continue;
        }
        let (mgdc, plain) = pair_paths(dir, stem);
        fs::remove_file(mgdc)?;
        match fs::remove_file(plain) {
            Err(err) if err.kind() != io::ErrorKind::NotFound => return Err(err),
            _ => {}
        }
        removed.push(stem.to_owned());
    }
    Ok(removed)
}

/// Whether `stems` holds a pair of `stem`'s name at a higher version.
fn has_successor(stems: &[String], stem: &str) -> bool {
    let (version, name) = (golden_name::declared_version(stem), pair_name(stem));
    name.is_some()
        && stems
            .iter()
            .any(|other| pair_name(other) == name && golden_name::declared_version(other) > version)
}

/// A stem without its `v<version>-` prefix.
fn pair_name(stem: &str) -> Option<&str> {
    stem.split_once('-').map(|(_, name)| name)
}

/// [`bump_golden`] for one pair, `stem` being its old name.
fn record(dir: &Path, stem: &str, to: u8, predecessor: Predecessor) -> io::Result<Recorded> {
    let name = pair_name(stem).ok_or_else(|| {
        invalid(format!(
            "{stem:?} must be named v<FORMAT_VERSION>-<name> to be re-recorded"
        ))
    })?;
    let new_stem = format!("v{to}-{name}");
    let (old_mgdc, old_plain) = pair_paths(dir, stem);
    let (new_mgdc, new_plain) = pair_paths(dir, &new_stem);
    if new_mgdc.exists() || new_plain.exists() {
        return Err(invalid(format!(
            "{new_stem:?} already exists beside {stem:?}: one of the two is stale"
        )));
    }
    let plain = fs::read(&old_plain)?;
    let old = Digest::of(&fs::read(&old_mgdc)?);
    let frame = compress_level(&plain, golden_name::level_of(stem));
    if decompress(&frame).as_deref() != Ok(plain.as_slice()) {
        return Err(invalid(format!(
            "{new_stem:?}: the frame written from the plaintext does not decode back to it"
        )));
    }
    fs::write(&new_mgdc, &frame)?;
    match predecessor {
        Predecessor::Delete => {
            fs::rename(&old_plain, &new_plain)?;
            fs::remove_file(&old_mgdc)?;
        }
        Predecessor::Keep => {
            fs::copy(&old_plain, &new_plain)?;
        }
    }
    Ok(Recorded {
        from: stem.to_owned(),
        to: new_stem,
        old,
        new: Digest::of(&frame),
    })
}

fn pair_paths(dir: &Path, stem: &str) -> (PathBuf, PathBuf) {
    (
        dir.join(format!("{stem}.mgdc")),
        dir.join(format!("{stem}.plaintext")),
    )
}

/// `seed` with every frame whose version byte is `from` re-stamped to `to`
/// and its CRC-32 recomputed, or `None` when no frame of it carries `from`.
///
/// A frame is found from the front: [`MAGIC`] at its start and `from` after
/// it. A seed is built to be invalid, so its CRC-32 is found by content, the
/// first offset past the header where the CRC-32 of the frame's bytes so far
/// equals the next four bytes, and a seed that carries none (a bad checksum
/// on purpose, a frame cut short) keeps whatever it carried, so its pinned
/// error still comes from the same check. The walk ends at the first frame
/// whose CRC-32 is not found, so a seed's trailing partial frame is
/// re-stamped and its trailing garbage is not. Seeds at version `0` (a
/// method no version admits) and above `to` are no frame of `from` and stay.
///
/// The search is quadratic in the seed's length, which seeds keep small by
/// being hand-sized fixtures.
#[must_use]
pub fn restamp_seed(seed: &[u8], from: u8, to: u8) -> Option<Vec<u8>> {
    let mut out = seed.to_vec();
    let mut at = 0;
    let mut changed = false;
    while seed[at..].starts_with(&MAGIC) && seed.get(at + VERSION_OFFSET) == Some(&from) {
        out[at + VERSION_OFFSET] = to;
        changed = true;
        let Some(check) = check_offset(seed, at) else {
            break;
        };
        let crc = crc32(&out[at..check]).to_le_bytes();
        out[check..check + CHECK_LEN].copy_from_slice(&crc);
        at = check + CHECK_LEN;
    }
    changed.then_some(out)
}

/// The offset of the CRC-32 that closes the frame starting at `at` in
/// `seed`, when `seed` carries a valid one.
fn check_offset(seed: &[u8], at: usize) -> Option<usize> {
    let last = seed.len().checked_sub(CHECK_LEN)?;
    (at + HEADER_LEN..=last)
        .find(|&end| crc32(&seed[at..end]).to_le_bytes() == seed[end..end + CHECK_LEN])
}

/// Re-stamps every seed of `dir` that [`restamp_seed`] changes, in place.
/// Returns the names of the seeds it rewrote, in name order.
///
/// # Errors
///
/// Fails on any I/O error.
pub fn bump_seeds(dir: &Path, from: u8, to: u8) -> io::Result<Vec<String>> {
    let mut rewrote = Vec::new();
    for path in sorted_files(dir)? {
        if let Some(seed) = restamp_seed(&fs::read(&path)?, from, to) {
            fs::write(&path, seed)?;
            rewrote.push(file_name(&path));
        }
    }
    Ok(rewrote)
}

/// One line per seed of `dir` that no longer reaches the error variant
/// `tests/adversarial.rs` pins it to, whether it decodes, reaches another
/// variant or has no row. Empty when every seed bites.
///
/// # Errors
///
/// Fails on any I/O error.
pub fn seed_failures(dir: &Path) -> io::Result<Vec<String>> {
    let mut failures = Vec::new();
    for path in sorted_files(dir)? {
        let name = file_name(&path);
        let seed = fs::read(&path)?;
        let Some((_, want)) = adversarial_pins::PINS
            .iter()
            .find(|(pinned, _)| *pinned == name)
        else {
            failures.push(format!("{name}: no row in PINS"));
            continue;
        };
        match decompress(&seed) {
            Ok(_) => failures.push(format!("{name}: decodes, pinned to {want:?}")),
            Err(got) if discriminant(&got) != discriminant(want) => {
                failures.push(format!("{name}: reached {got:?}, pinned to {want:?}"));
            }
            Err(_) => {}
        }
    }
    Ok(failures)
}

/// The files directly in `dir`, by name.
fn sorted_files(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_file() {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned())
}

fn invalid(message: String) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repo_root;
    use mothergod::FORMAT_VERSION;

    /// A frame of `payload` at the current version, built by the crate.
    fn frame(payload: &[u8]) -> Vec<u8> {
        mothergod::compress(payload)
    }

    /// `frame` as an older build wrote it: version `from`, CRC-32 valid.
    fn stale(frame: &[u8], from: u8) -> Vec<u8> {
        let mut old = frame.to_vec();
        old[VERSION_OFFSET] = from;
        let check = old.len() - CHECK_LEN;
        let crc = crc32(&old[..check]).to_le_bytes();
        old[check..].copy_from_slice(&crc);
        old
    }

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("mothergod-fixtures-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_digest_tells_two_frames_apart() {
        let (a, b) = (frame(b"abcd"), frame(b"abce"));
        assert_ne!(Digest::of(&a), Digest::of(&b));
        assert_eq!(
            Digest::of(&a).crc32.to_le_bytes(),
            a[a.len() - CHECK_LEN..],
            "a frame's digest is its own check value"
        );
    }

    #[test]
    fn frame_layout_constants_match_the_crates_frames() {
        let frame = frame(b"abcd");
        assert_eq!(frame[VERSION_OFFSET], FORMAT_VERSION);
        let check = frame.len() - CHECK_LEN;
        assert_eq!(check_offset(&frame, 0), Some(check));
    }

    #[test]
    fn a_stale_frame_restamps_to_the_frame_the_crate_writes() {
        let now = frame(b"abcd");
        let old = stale(&now, FORMAT_VERSION - 1);
        assert_eq!(
            restamp_seed(&old, FORMAT_VERSION - 1, FORMAT_VERSION),
            Some(now)
        );
    }

    #[test]
    fn a_bad_checksum_stays_bad_and_only_the_version_moves() {
        let mut old = stale(&frame(b"abcd"), FORMAT_VERSION - 1);
        *old.last_mut().unwrap() ^= 0xff;
        let new = restamp_seed(&old, FORMAT_VERSION - 1, FORMAT_VERSION).unwrap();
        assert_eq!(new[VERSION_OFFSET], FORMAT_VERSION);
        assert_eq!(new[VERSION_OFFSET + 1..], old[VERSION_OFFSET + 1..]);
        assert_eq!(decompress(&new), Err(mothergod::Error::BadChecksum));
    }

    #[test]
    fn a_trailing_partial_frame_is_restamped_and_trailing_garbage_is_not() {
        let from = FORMAT_VERSION - 1;
        let first = stale(&frame(b"abcd"), from);
        let mut partial = first.clone();
        partial.extend_from_slice(&first[..HEADER_LEN + 3]);
        let new = restamp_seed(&partial, from, FORMAT_VERSION).unwrap();
        let first_len = first.len();
        assert_eq!(new[VERSION_OFFSET], FORMAT_VERSION);
        assert_eq!(new[first_len + VERSION_OFFSET], FORMAT_VERSION);
        assert_eq!(decompress(&new), Err(mothergod::Error::Truncated));

        let mut garbage = first;
        garbage.extend_from_slice(b"xyzxyz");
        let new = restamp_seed(&garbage, from, FORMAT_VERSION).unwrap();
        assert_eq!(new[new.len() - 6..], *b"xyzxyz");
    }

    #[test]
    fn a_seed_with_no_frame_at_the_old_version_is_none() {
        let now = frame(b"abcd");
        let from = FORMAT_VERSION - 1;
        let mut version_zero = now.clone();
        version_zero[VERSION_OFFSET] = 0;
        let mut future = now.clone();
        future[VERSION_OFFSET] = u8::MAX;
        let mut bad_magic = stale(&now, from);
        bad_magic[0] ^= 1;
        for seed in [
            &now,
            &version_zero,
            &future,
            &bad_magic,
            &MAGIC.to_vec(),
            &Vec::new(),
        ] {
            assert_eq!(restamp_seed(seed, from, FORMAT_VERSION), None);
        }
    }

    // Host-only proofs over the committed seeds: `repo_root()` is a host path
    // baked in at compile time, and `.github/scripts/android-runner` pushes
    // the corpus elsewhere and names it in `MOTHERGOD_ADVERSARIAL_DIR`, which
    // `tests/adversarial.rs` reads and this crate does not (issue #208).
    #[test]
    #[cfg_attr(
        target_os = "android",
        ignore = "repo_root() is a host path; tests/adversarial.rs covers the pushed corpus (#208)"
    )]
    fn every_committed_seed_survives_a_bump_round_trip() {
        let dir = repo_root().join("tests/adversarial");
        let mut stamped = 0;
        for path in sorted_files(&dir).unwrap() {
            let seed = fs::read(&path).unwrap();
            let Some(old) = restamp_seed(&seed, FORMAT_VERSION, FORMAT_VERSION - 1) else {
                continue;
            };
            assert_eq!(
                restamp_seed(&old, FORMAT_VERSION - 1, FORMAT_VERSION),
                Some(seed),
                "{}",
                file_name(&path)
            );
            stamped += 1;
        }
        assert!(stamped > 0, "no committed seed carries the current version");
    }

    #[test]
    #[cfg_attr(
        target_os = "android",
        ignore = "repo_root() is a host path; tests/adversarial.rs covers the pushed corpus (#208)"
    )]
    fn the_committed_seeds_all_reach_their_pins() {
        let dir = repo_root().join("tests/adversarial");
        assert_eq!(seed_failures(&dir).unwrap(), Vec::<String>::new());
    }

    #[test]
    fn a_seed_that_decodes_or_has_no_row_is_named() {
        let dir = scratch("failures");
        fs::write(dir.join("empty"), frame(b"abcd")).unwrap();
        fs::write(dir.join("not-a-row"), b"").unwrap();
        let failures = seed_failures(&dir).unwrap();
        assert_eq!(failures.len(), 2, "{failures:?}");
        assert!(failures[0].starts_with("empty: decodes"), "{failures:?}");
        assert_eq!(failures[1], "not-a-row: no row in PINS");
    }

    #[test]
    fn a_stale_pair_is_re_recorded_under_the_current_version() {
        let dir = scratch("golden");
        let plain = b"the same sentence, the same sentence, the same sentence".to_vec();
        let old = format!("v{}-lz-sentence", FORMAT_VERSION - 1);
        let extreme = format!("v{}-extreme-sentence", FORMAT_VERSION - 1);
        let kept = format!("v{FORMAT_VERSION}-kept");
        for stem in [&old, &extreme, &kept] {
            fs::write(dir.join(format!("{stem}.plaintext")), &plain).unwrap();
            fs::write(dir.join(format!("{stem}.mgdc")), b"stale bytes").unwrap();
        }

        let moved = bump_golden(&dir, FORMAT_VERSION, Predecessor::Delete).unwrap();

        let names: Vec<_> = moved.iter().map(|m| m.to.as_str()).collect();
        assert_eq!(
            names,
            [
                format!("v{FORMAT_VERSION}-extreme-sentence"),
                format!("v{FORMAT_VERSION}-lz-sentence")
            ]
        );
        let record = &moved[1];
        let written = fs::read(dir.join(format!("v{FORMAT_VERSION}-lz-sentence.mgdc"))).unwrap();
        assert_eq!(
            written,
            mothergod::compress_level(&plain, mothergod::Level::default())
        );
        assert_eq!(record.new, Digest::of(&written));
        assert_eq!(record.old, Digest::of(b"stale bytes"));
        assert_eq!(
            fs::read(dir.join(format!("v{FORMAT_VERSION}-extreme-sentence.mgdc"))).unwrap(),
            mothergod::compress_level(&plain, mothergod::Level::Extreme),
            "an `extreme` name keeps its level"
        );
        assert!(!dir.join(format!("{old}.mgdc")).exists());
        assert!(!dir.join(format!("{old}.plaintext")).exists());
        assert_eq!(
            fs::read(dir.join(format!("{kept}.mgdc"))).unwrap(),
            b"stale bytes"
        );
        assert_eq!(
            bump_golden(&dir, FORMAT_VERSION, Predecessor::Delete).unwrap(),
            []
        );
    }

    #[test]
    fn a_pair_at_both_versions_is_refused() {
        let dir = scratch("collision");
        for stem in [
            format!("v{}-twice", FORMAT_VERSION - 1),
            format!("v{FORMAT_VERSION}-twice"),
        ] {
            fs::write(dir.join(format!("{stem}.plaintext")), b"abc").unwrap();
            fs::write(dir.join(format!("{stem}.mgdc")), b"x").unwrap();
        }
        let err = bump_golden(&dir, FORMAT_VERSION, Predecessor::Delete).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
        assert!(err.to_string().contains("already exists"), "{err}");
    }

    #[test]
    fn a_released_changelog_keeps_the_predecessor_an_unreleased_one_deletes() {
        let unreleased = "# Changelog\n\n## [Unreleased]\n\n- a line, see [1.0.0 plans]\n";
        let released = "# Changelog\n\n## [Unreleased]\n\n## [0.1.0] - 2027-01-02\n";
        let v_form = "## [Unreleased]\n\n## [v0.1.0]\n";
        assert_eq!(Predecessor::of_signs(unreleased, ""), Predecessor::Delete);
        assert_eq!(Predecessor::of_signs(released, ""), Predecessor::Keep);
        assert_eq!(Predecessor::of_signs(v_form, ""), Predecessor::Keep);
        assert_eq!(Predecessor::of_signs("", ""), Predecessor::Delete);
    }

    #[test]
    fn a_release_tag_keeps_the_predecessor_when_the_changelog_was_never_renamed() {
        let unreleased = "## [Unreleased]\n\n- a line\n";
        let tags = "nightly\nv0.1.0\n";
        assert_eq!(Predecessor::of_signs(unreleased, tags), Predecessor::Keep);
        assert_eq!(
            release_sign(unreleased, tags).as_deref(),
            Some("the tag `v0.1.0` exists")
        );
        // A tag that is no version names no release.
        assert_eq!(
            Predecessor::of_signs(unreleased, "nightly\nvendor\n"),
            Predecessor::Delete
        );
    }

    #[test]
    fn a_kept_pair_stays_byte_for_byte_beside_its_successor() {
        let dir = scratch("keep");
        let plain = b"the same sentence, the same sentence, the same sentence".to_vec();
        let old = format!("v{}-lz-sentence", FORMAT_VERSION - 1);
        fs::write(dir.join(format!("{old}.plaintext")), &plain).unwrap();
        fs::write(dir.join(format!("{old}.mgdc")), b"released bytes").unwrap();

        let moved = bump_golden(&dir, FORMAT_VERSION, Predecessor::Keep).unwrap();

        assert_eq!(moved.len(), 1);
        let new = format!("v{FORMAT_VERSION}-lz-sentence");
        assert_eq!(moved[0].to, new);
        assert_eq!(
            fs::read(dir.join(format!("{old}.mgdc"))).unwrap(),
            b"released bytes"
        );
        assert_eq!(
            fs::read(dir.join(format!("{old}.plaintext"))).unwrap(),
            plain
        );
        assert_eq!(
            fs::read(dir.join(format!("{new}.plaintext"))).unwrap(),
            plain
        );
        assert_eq!(
            fs::read(dir.join(format!("{new}.mgdc"))).unwrap(),
            mothergod::compress_level(&plain, mothergod::Level::default())
        );
        assert_eq!(
            bump_golden(&dir, FORMAT_VERSION, Predecessor::Keep).unwrap(),
            [],
            "a second run finds the name already carried at the current version"
        );
    }

    #[test]
    fn a_bump_re_records_only_the_newest_kept_pair_of_a_name() {
        let dir = scratch("keep-newest");
        let ancient = format!("v{}-lz-sentence", FORMAT_VERSION - 2);
        let previous = format!("v{}-lz-sentence", FORMAT_VERSION - 1);
        for stem in [&ancient, &previous] {
            fs::write(dir.join(format!("{stem}.plaintext")), b"abcabcabc").unwrap();
            fs::write(dir.join(format!("{stem}.mgdc")), b"frame").unwrap();
        }

        let moved = bump_golden(&dir, FORMAT_VERSION, Predecessor::Keep).unwrap();

        let from: Vec<_> = moved.iter().map(|m| m.from.as_str()).collect();
        assert_eq!(from, [previous.as_str()]);
        assert!(dir.join(format!("{ancient}.mgdc")).exists());
    }

    #[test]
    fn a_superseded_pair_at_a_retired_version_goes_before_a_release_only() {
        let dir = scratch("superseded");
        let retired = format!("v{}-lz-sentence", FORMAT_VERSION - 1);
        let current = format!("v{FORMAT_VERSION}-lz-sentence");
        for stem in [&retired, &current] {
            fs::write(dir.join(format!("{stem}.plaintext")), b"abc").unwrap();
            fs::write(dir.join(format!("{stem}.mgdc")), b"frame").unwrap();
        }
        fs::write(dir.join("README"), b"not a pair").unwrap();

        assert_eq!(
            bump_superseded(&dir, FORMAT_VERSION, Predecessor::Keep).unwrap(),
            Vec::<String>::new(),
            "a release keeps what it wrote"
        );
        assert!(dir.join(format!("{retired}.mgdc")).exists());

        assert_eq!(
            bump_superseded(&dir, FORMAT_VERSION, Predecessor::Delete).unwrap(),
            [retired.as_str()]
        );
        assert!(!dir.join(format!("{retired}.mgdc")).exists());
        assert!(!dir.join(format!("{retired}.plaintext")).exists());
        assert!(dir.join(format!("{current}.mgdc")).exists());
        assert!(dir.join(format!("{current}.plaintext")).exists());
        assert!(dir.join("README").exists());
        assert_eq!(
            bump_superseded(&dir, FORMAT_VERSION, Predecessor::Delete).unwrap(),
            Vec::<String>::new(),
            "a second run is a no-op"
        );
    }

    #[test]
    fn a_missing_superseded_dir_holds_nothing() {
        let dir = scratch("no-superseded").join("superseded");
        assert_eq!(
            bump_superseded(&dir, FORMAT_VERSION, Predecessor::Delete).unwrap(),
            Vec::<String>::new()
        );
    }
}
