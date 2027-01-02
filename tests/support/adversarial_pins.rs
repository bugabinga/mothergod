//! The pinned error variant of every seed in `tests/adversarial/`.
//!
//! `tests/adversarial.rs` checks each seed against its row, and `bench`'s
//! `bump_fixtures` checks the seeds it re-stamps against the same rows, so
//! the table has one home (issue #1914).

use mothergod::Error;

/// Seed file name to the error variant `decompress` must return for it.
/// A variant's payload is a placeholder: [`std::mem::discriminant`] ignores it.
pub const PINS: &[(&str, Error)] = &[
    ("all-0x00", Error::BadMagic),
    ("all-0xff", Error::BadMagic),
    ("bad-magic", Error::BadMagic),
    ("bad-magic-bitflip", Error::BadMagic),
    ("cm-declared-size-bomb", Error::TooLarge { len: 0, max: 0 }),
    ("cm-expansion-bomb", Error::Truncated),
    ("cm-over-output-ceiling", Error::TooLarge { len: 0, max: 0 }),
    ("cm-over-stored-floor", Error::Corrupt),
    ("cm-selector-with-reach", Error::Corrupt),
    ("empty", Error::Truncated),
    ("frame-trailing-garbage", Error::BadMagic),
    ("frame-trailing-partial-frame", Error::Truncated),
    ("future-version", Error::UnsupportedVersion(0)),
    ("lz-bad-checksum", Error::BadChecksum),
    ("lz-coded-length-max", Error::Truncated),
    ("lz-declared-length-mismatch", Error::Corrupt),
    ("lz-literal-length-past-coded-length", Error::Corrupt),
    ("lz-over-stored-floor", Error::Corrupt),
    ("lz-raw-length-past-coded-length", Error::Corrupt),
    (
        "lz-declared-size-amplification-bomb",
        Error::TooLarge { len: 0, max: 0 },
    ),
    ("lz-declared-size-bomb", Error::TooLarge { len: 0, max: 0 }),
    ("lz-truncated-header", Error::Truncated),
    ("lz-truncated-literal-stream", Error::Corrupt),
    ("lz-truncated-stream", Error::Truncated),
    ("lz-unknown-filter-selector", Error::Corrupt),
    ("random-garbage", Error::BadMagic),
    ("static-block-past-declared-length", Error::Corrupt),
    ("static-empty-block", Error::Corrupt),
    ("static-literal-from-no-table", Error::Corrupt),
    (
        "static-over-output-ceiling",
        Error::TooLarge { len: 0, max: 0 },
    ),
    ("static-over-stored-floor", Error::Corrupt),
    ("static-selector-with-reach", Error::Corrupt),
    ("static-truncated-block", Error::Truncated),
    ("static-unknown-block-kind", Error::Corrupt),
    ("stored-bad-checksum", Error::BadChecksum),
    ("stored-declared-length-max", Error::Truncated),
    ("stored-trailing-bytes", Error::Truncated),
    ("stored-truncated-check", Error::Truncated),
    ("stored-truncated-body", Error::Truncated),
    ("stored-truncated-length", Error::Truncated),
    ("truncated-1-byte", Error::Truncated),
    ("truncated-after-magic", Error::Truncated),
    ("truncated-after-version", Error::Truncated),
    ("truncated-magic-partial", Error::Truncated),
    ("unknown-method", Error::UnknownMethod(0)),
    ("unknown-method-with-payload", Error::UnknownMethod(0)),
];
