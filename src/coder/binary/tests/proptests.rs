use proptest::prelude::*;

use super::assert_round_trips;

proptest! {
    /// Every bit decoded back matches what was encoded, at arbitrary
    /// probabilities in [`super::PROBABILITY_BITS`] fixed point, the clamped
    /// edges `0`, certainty and past it among them, over
    /// streams up to a few thousand bits, long enough for runs of held
    /// `0xFF` bytes and their carries.
    #[test]
    fn arbitrary_bits_at_arbitrary_probabilities_round_trip(
        bits in proptest::collection::vec(
            (any::<bool>(), prop_oneof![Just(0), Just(1 << 24), any::<u32>(), 0..=1_u32 << 24]),
            0..4_000,
        )
    ) {
        assert_round_trips(&bits);
    }
}
