//! One pairing driver for champion-vs-candidate ideal-cost measurement
//! over the literal sub-stream, so no scratch binary redoes
//! `lz::parse_optimal` plus the champion/candidate replay by hand (issue
//! #828). S2-A104, S2-R27 and S2-A106 each wrote that replay again; the
//! third (`bench/src/bin/scratch_logit_sse.rs`, deleted with its verdict)
//! divided its bit delta by the case's literal-byte count instead of its
//! whole length, overstating the train mean 80x and `base64_wrapped` 19x
//! (PR #823). [`literal_replay`] is the shared single-case primitive;
//! [`train_and_sealed_delta_bpb`] is the standard pairing: the eleven
//! `baseline::cases()` plus `access_log`/`gradient_image` sealed at
//! `sealed_seed(baseline::CASE_SEED)`, same length, denominated by
//! `research/README.md`'s schema (`CASE_LEN`, never the literal count).
//!
//! [`champion`] prices through [`BitMix`], the literal model every frame
//! codes through; it replaced the six-expert model's ideal cost, which no
//! frame coded through any more (issue #2260).

use crate::baseline::{self, CASE_LEN};
use crate::cm_path::cost_bits;
use mothergod::coder::binary::PROBABILITY_BITS;
use mothergod::literal::Context;
use mothergod::literal::bit_mix::BitMix;
use mothergod::lz::{self, Token};

/// The champion's pricer: a fresh [`BitMix`], the walk every frame's
/// literals take. Each node's probability is priced as the walk computes
/// it, in [`PROBABILITY_BITS`] fixed point, exact in `f64`.
pub fn champion() -> impl FnMut(Context, u8) -> f64 {
    let mut model = BitMix::new();
    move |context, byte| {
        let symbol = usize::from(byte);
        let mut bits = 0.0;
        model.walk(context, |mid, p| {
            let bit = symbol >= mid;
            bits += cost_bits(bit, f64::from(p) / f64::from(1u32 << PROBABILITY_BITS));
            bit
        });
        bits
    }
}

/// Walks `data`'s real optimal parse in coding order
/// (`lz::parse_optimal`, `Context::after_literal`/`after_copy`), pricing
/// each literal byte through `price`, and returns the literal bytes in
/// coding order alongside `price`'s summed bits. A pricer with state holds
/// it in the closure, fresh per call. Match/rep spans advance the walked
/// `Context` without pricing: this measures the literal sub-stream alone,
/// same convention every ideal-cost pairing in `research/JOURNAL.md`'s
/// S2-A1xx line has used.
pub fn literal_replay<P>(data: &[u8], mut price: P) -> (Vec<u8>, f64)
where
    P: FnMut(Context, u8) -> f64,
{
    let tokens = lz::parse_optimal(data);
    let mut context = Context::default();
    let mut pos = 0usize;
    let mut literal_bytes = Vec::new();
    let mut bits = 0.0f64;

    for token in &tokens {
        match *token {
            Token::Literal(byte) => {
                bits += price(context, byte);
                literal_bytes.push(byte);
                context = context.after_literal(byte);
                pos += 1;
            }
            Token::Match { len, .. } | Token::Rep { len, .. } => {
                let end = pos + len as usize;
                context = context.after_copy(&data[pos..end]);
                pos = end;
            }
        }
    }
    (literal_bytes, bits)
}

/// One case's ideal-cost delta between a candidate and the champion,
/// `(candidate_bits - champion_bits) / data.len()`: `research/README.md`'s
/// schema denominator, the whole case, never the literal count alone, so a
/// mostly-match buffer is not inflated the way it174 was.
#[allow(
    clippy::cast_precision_loss,
    reason = "a single measurement case stays far below 2^53 bytes (CASE_LEN is 50,000)"
)]
pub fn case_delta_bpb<C, D>(data: &[u8], champion: C, candidate: D) -> f64
where
    C: FnMut(Context, u8) -> f64,
    D: FnMut(Context, u8) -> f64,
{
    let (_, champion_bits) = literal_replay(data, champion);
    let (_, candidate_bits) = literal_replay(data, candidate);
    (candidate_bits - champion_bits) / data.len() as f64
}

/// One named case's [`case_delta_bpb`] result.
#[derive(Debug, Clone, PartialEq)]
pub struct CaseDelta {
    /// Case name (`baseline::Case::name`, or `"access_log (sealed)"`/
    /// `"gradient_image (sealed)"` for the two sealed kinds).
    pub name: &'static str,
    /// `(candidate_bits - champion_bits) / CASE_LEN`.
    pub delta_bpb: f64,
}

/// A full pairing run ([`train_and_sealed_delta_bpb`],
/// [`crate::whole_stream::train_and_sealed_vs_real_bitstream`]): the shape
/// `research/progress.jsonl` and a `research/JOURNAL.md` entry expect.
#[derive(Debug, Clone, PartialEq)]
pub struct PairingReport {
    /// One [`CaseDelta`] per `baseline::cases()` entry, same order.
    pub train: Vec<CaseDelta>,
    /// Mean of `train`'s deltas (`progress.jsonl`'s `train_delta_bpb`).
    pub train_mean: f64,
    /// Sum of `train`'s deltas.
    pub train_sum: f64,
    /// `access_log (sealed)` then `gradient_image (sealed)`
    /// (`progress.jsonl`'s `val_delta_bpb` is the sealed set's own mean or,
    /// as every S2-A1xx entry on this lead has, both named individually).
    pub sealed: Vec<CaseDelta>,
}

/// Builds a [`PairingReport`] from `delta_for_case`, the candidate-minus-
/// champion bits/byte of one case's bytes: the eleven `baseline::cases()`
/// train cases, then the two sealed cases. The one place that fixes which
/// cases a pairing reads, in which order, so a driver over a different
/// sub-stream ([`crate::whole_stream`]) differs from this module's in its
/// pricing alone.
pub(crate) fn pair_cases(mut delta_for_case: impl FnMut(&[u8]) -> f64) -> PairingReport {
    let train: Vec<CaseDelta> = baseline::cases()
        .into_iter()
        .map(|case| CaseDelta {
            name: case.name,
            delta_bpb: delta_for_case(&case.data),
        })
        .collect();
    let train_sum: f64 = train.iter().map(|c| c.delta_bpb).sum();
    #[allow(
        clippy::cast_precision_loss,
        reason = "train case count is baseline::cases().len(), well under 2^53"
    )]
    let train_mean = train_sum / train.len() as f64;

    let sealed: Vec<CaseDelta> = baseline::sealed_cases(CASE_LEN)
        .into_iter()
        .map(|case| CaseDelta {
            name: case.name,
            delta_bpb: delta_for_case(&case.data),
        })
        .collect();

    PairingReport {
        train,
        train_mean,
        train_sum,
        sealed,
    }
}

/// The standard ideal-cost pairing: every `baseline::cases()` train case
/// plus both sealed cases, each priced twice from independent fresh state:
/// `champion_for_case`/`candidate_for_case` build a fresh pricing closure
/// for each case in turn, so neither pricer's model carries over between
/// unrelated corpora. [`champion`] is the champion's.
pub fn train_and_sealed_delta_bpb<CF, C, DF, D>(
    mut champion_for_case: CF,
    mut candidate_for_case: DF,
) -> PairingReport
where
    CF: FnMut() -> C,
    C: FnMut(Context, u8) -> f64,
    DF: FnMut() -> D,
    D: FnMut(Context, u8) -> f64,
{
    pair_cases(|data| case_delta_bpb(data, champion_for_case(), candidate_for_case()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `case_delta_bpb` must divide by `data.len()`, not by the literal
    /// count: the it174 bug (PR #823) divided by literal count instead and
    /// overstated a mostly-match buffer's delta 19x. A buffer that is
    /// almost all one repeated byte parses to a handful of leading
    /// literals and one long match, so its literal count is far below its
    /// length; a champion/candidate pair that charges a fixed extra cost
    /// per literal makes the two denominators give visibly different
    /// answers.
    #[test]
    fn case_delta_bpb_divides_by_case_length_not_literal_count() {
        let data = vec![b'x'; 10_000];
        let extra_bits_per_literal = 3.0;
        let mut priced = champion();
        let delta = case_delta_bpb(&data, champion(), move |context, byte| {
            priced(context, byte) + extra_bits_per_literal
        });

        let (literal_bytes, _) = literal_replay(&data, champion());
        let literal_count = literal_bytes.len();
        assert!(
            literal_count < data.len(),
            "a long run of one byte must parse to far fewer literals than its length"
        );

        #[allow(clippy::cast_precision_loss, reason = "test data stays tiny")]
        let expected_by_length = extra_bits_per_literal * literal_count as f64 / data.len() as f64;
        #[allow(clippy::cast_precision_loss, reason = "test data stays tiny")]
        let wrong_by_literal_count =
            extra_bits_per_literal * literal_count as f64 / literal_count as f64;

        assert!(
            (delta - expected_by_length).abs() < 1e-9,
            "expected {expected_by_length}, got {delta}"
        );
        assert!(
            (delta - wrong_by_literal_count).abs() > 1e-6,
            "delta must not match the literal-count denominator ({wrong_by_literal_count}): \
             that is the it174 bug this function exists to prevent"
        );
    }

    #[test]
    #[allow(
        clippy::float_cmp,
        reason = "champion and candidate are the identical closure over the identical replay, \
                  so the delta is the literal 0.0 (bits - itself), not a computed float \
                  tolerance comparison would be the wrong check for"
    )]
    fn case_delta_bpb_is_zero_when_candidate_equals_champion() {
        let data = baseline::cases().into_iter().next().unwrap().data;
        let delta = case_delta_bpb(&data, champion(), champion());
        assert_eq!(delta, 0.0);
    }

    #[test]
    #[allow(
        clippy::float_cmp,
        reason = "champion and candidate are the identical closure over the identical replay, \
                  so every delta, and the mean/sum of all-zero deltas, is the literal 0.0"
    )]
    fn train_and_sealed_delta_bpb_covers_every_baseline_case_plus_both_sealed_kinds() {
        let report = train_and_sealed_delta_bpb(champion, champion);
        assert_eq!(report.train.len(), baseline::cases().len());
        assert_eq!(report.sealed.len(), 2);
        assert_eq!(report.sealed[0].name, "access_log (sealed)");
        assert_eq!(report.sealed[1].name, "gradient_image (sealed)");
        // Candidate equals champion everywhere, so every delta and the
        // train mean/sum collapse to zero.
        assert!(report.train.iter().all(|c| c.delta_bpb == 0.0));
        assert_eq!(report.train_mean, 0.0);
        assert_eq!(report.train_sum, 0.0);
        assert!(report.sealed.iter().all(|c| c.delta_bpb == 0.0));
    }

    /// A text whose parse leaves literals: words recombined, so the parse
    /// copies some and codes the rest.
    fn text() -> Vec<u8> {
        let words = ["mother", "god", "literal", "coder", "class", "bit", "mix"];
        (0..2_000)
            .flat_map(|i: usize| {
                let word = words[(i * 7 + i / 3) % words.len()];
                word.bytes().chain(std::iter::once(b' '))
            })
            .collect()
    }

    /// The walk clamps every coded probability to `2^-12`, so a node
    /// costs under 12 bits and a literal under 96.
    #[test]
    fn the_champion_charges_every_literal_a_positive_cost_under_twelve_bits_a_node() {
        let (literals, total) = literal_replay(&text(), champion());
        assert!(!literals.is_empty(), "the parse left no literal");
        #[allow(clippy::cast_precision_loss, reason = "a test buffer's literal count")]
        let ceiling = 8.0 * 12.0 * literals.len() as f64;
        assert!(
            total > 0.0 && total < ceiling,
            "{total} bits for {} literals",
            literals.len()
        );
    }
}
