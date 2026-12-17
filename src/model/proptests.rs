use proptest::prelude::*;

use super::tests::{roundtrip_tree, roundtrip_unary};

/// A unary max of 1 to 5 and a stream of symbols up to it, 0 to 300 long.
fn unary_stream() -> impl Strategy<Value = (usize, Vec<usize>)> {
    (1usize..6).prop_flat_map(|max| {
        proptest::collection::vec(0..=max, 0..300).prop_map(move |symbols| (max, symbols))
    })
}

proptest! {
    /// Every unary symbol decodes back, swept over maxima and streams
    /// instead of one example per shape.
    #[test]
    fn unary_roundtrip_holds_for_arbitrary_streams((max, symbols) in unary_stream()) {
        roundtrip_unary(&symbols, max);
    }

    /// Every tree symbol decodes back, over every leaf.
    #[test]
    fn tree_roundtrip_holds_for_arbitrary_streams(
        symbols in proptest::collection::vec(0..super::TREE_NODES, 0..300)
    ) {
        roundtrip_tree(&symbols);
    }
}
