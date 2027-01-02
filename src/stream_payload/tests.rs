//! The layout's round trip, cuts and refusals are tested through its two
//! methods, in `cm_path`'s and `static_tables`' tests. Here: what [`encode`]
//! hands its `code`.

use super::*;
use crate::test_support::nz;
use std::sync::Mutex;

/// A candidate alone may use every worker inside its own coding; beside
/// others each has one, so threads never pass `workers`.
#[test]
fn a_candidate_alone_codes_on_every_worker_and_one_among_others_on_one() {
    for (candidates, expected) in [
        (&[Candidate::Identity][..], nz(3)),
        (&[Candidate::Identity, Candidate::Reverse], nz(1)),
    ] {
        let seen = Mutex::new(Vec::new());
        let payload = encode(b"abc", candidates, nz(3), |filtered, workers| {
            seen.lock().unwrap().push(workers);
            filtered.to_vec()
        });
        assert_eq!(*seen.lock().unwrap(), vec![expected; candidates.len()]);
        assert_eq!(payload[EXTENT_PREFIX_LEN..], *b"abc", "a tie to the first");
    }
}
