//! Layer 2 of `docs/TESTING.md`: the decoder's contract is never panic, on
//! any input. The seed corpus in `tests/adversarial/` holds tiny fixtures
//! deliberately built to be invalid (truncations at every header boundary,
//! bit-flipped magic, a future format version, an unknown method): every
//! fixture here must decode to a graceful `Err`, never a panic and never a
//! false `Ok`. Fuzz-found crashers (`docs/TESTING.md` layer 3) get promoted
//! into this directory as regression seeds.
//!
//! A bare `is_err()` passes a seed that an earlier check rejects, so a
//! seed named for the bound check can die to the version gate and nothing
//! shows it. Each seed is therefore pinned to the [`mothergod::Error`] variant it
//! must reach, in [`PINS`]. A seed on disk without a row fails, and so does
//! a row without a seed, so a retired seed takes its row with it. Only the
//! variant is pinned, never its payload.

use std::collections::BTreeSet;
use std::fs;
use std::mem::discriminant;

// Shared with the other fixture suites; this one reads adversarial_dir alone.
#[allow(dead_code)]
#[path = "support/fixture_dirs.rs"]
mod fixture_dirs;
use fixture_dirs::adversarial_dir;

// The pins live in a shared file so `bench`'s `bump_fixtures` reads the
// same rows; this suite stays the check that a rewritten seed still bites.
#[path = "support/adversarial_pins.rs"]
mod adversarial_pins;
use adversarial_pins::PINS;

#[test]
fn seed_corpus_decodes_to_pinned_errors() {
    let dir = adversarial_dir();
    let mut seen = BTreeSet::new();
    for entry in fs::read_dir(&dir).expect("tests/adversarial must exist") {
        let path = entry.expect("readable dir entry").path();
        if !path.is_file() {
            continue;
        }
        let data = fs::read(&path).unwrap_or_else(|e| panic!("read {path:?}: {e}"));
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("?");
        let (_, want) = PINS
            .iter()
            .find(|(pinned, _)| *pinned == name)
            .unwrap_or_else(|| {
                panic!("seed {name:?} has no row in PINS: pin the error it reaches")
            });
        match mothergod::decompress(&data) {
            Ok(_) => panic!("seed {name:?} was expected to be rejected, but decoded successfully"),
            Err(got) => assert!(
                discriminant(&got) == discriminant(want),
                "seed {name:?} reached {got:?}, pinned to the {want:?} variant"
            ),
        }
        seen.insert(name.to_owned());
    }
    assert!(
        !seen.is_empty(),
        "seed corpus in tests/adversarial/ must not be empty"
    );
    let orphans: Vec<_> = PINS
        .iter()
        .map(|(pinned, _)| *pinned)
        .filter(|pinned| !seen.contains(*pinned))
        .collect();
    assert!(
        orphans.is_empty(),
        "PINS rows with no seed in {dir:?}: {orphans:?}; delete the row with its seed"
    );
}
