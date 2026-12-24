# Research journal

Falsification record and institutional memory. Append-only in spirit: never
delete an entry; a revived idea gets a NEW entry referencing the old one.
Code an entry names existed when the entry was written, in a commit or, for
scratch code, only in the experiment's working tree. An entry may carry
`left main in #PR` for committed code deleted since; scratch code never
reached a commit and carries none. Absence proves nothing, so a name is a
grep, not a promise.
Audience: agents. Terse. Mechanisms over scores.

Format per entry: `id | verdict | claim | mechanism/evidence | conditions`.
Verdicts: LAW (holds until falsified), ACCEPTED, REJECTED, LEAD (untested),
DEBT (known gap with named fix).
A slice of a lead is its own entry under Accepted or Rejected; the lead's
bullet carries one pointer sentence (slice number, verdict, "full record in
S2-Rnn's own entry"), never the record itself (#746 and #748 each lost a
review round to that).
A DEBT entry that blocks a ROADMAP milestone links a tracking issue,
because this journal is memory, not a queue: only issues get picked up
(#165, S2-D3 stalled M1 for two days). DEBT that blocks nothing stays
issue-less.

Entries S1-* were established in the founding session (2026-08-19, Python
prototype through Rust codec v0.6, ~41 loop iterations on Silesia/Canterbury +
custom corpus). The original `research_state.json` / `progress.jsonl` with full
numbers are pending import (ROADMAP M1); scores below are from that session's
record.

## Laws

- S1-L1 | LAW | No free lunch from re-labeling: every code that shrinks some
  inputs expands others (pigeonhole/Kraft). Consequence: stored-block floor
  (`min(compressed, raw + flag)`) is mandatory armor, caps worst case ~8.001
  bits/byte. | Counting argument + measured (random data 9.74 b/B without it).
- S1-L2 | LAW | Compression ratio is a property of the model↔data match, never
  of the algorithm alone. Every benchmark claim must name its corpus. |
  Same scheme scored 9.74 vs 1.25 b/B on different data.
- S1-L3 | LAW | H₀ (byte histogram entropy) is not compressibility; it is
  compressibility under a memoryless model. The markov-H8/2 trap (uniform
  histogram, conditional entropy 2.0) separates context modelers from
  histogram coders: ours 2.66, zstd -19 left ~2 b/B on the table. Keep this
  dataset in the corpus forever.
- S1-L4 | LAW | Richer models need more data to pay for themselves
  (bias/variance). Rich literal contexts were rejected 5× at 10 KB slices and
  accepted at real file sizes — the law had a scale term. Record slice sizes
  with every experiment.
- S1-L5 | LAW | Fitness functions are attack surfaces (Goodhart). The
  invertibility guard once killed a "sort all bytes" filter that would have
  topped the benchmark. Guards are independent of the proposer; the proposer
  never grades itself.
- S1-L6 | LAW | Word models and LZ are substitutes, not complements: matches
  consume lexical repetition before literals see it. Mixer weighted a PAQ-style
  word model to zero inside the LZ hybrid. Don't re-add without removing LZ
  from the path.
- S1-L7 | LAW | Corpus composition crowns the winner. Anti-overfit machinery:
  rotating train slices, sealed validation set (different seed AND datasets),
  adversarial corpus additions scored by REGRET vs a reference compressor
  (pure noise has zero regret → auto-rejected). Validation curve stayed
  monotone over ~10h of experiments under these guards.
- S2-L1 | LAW | A new literal expert's ideal-cost, pre-SSE measurement does
  not predict its real-bitstream value: `encode_sse`'s bittree calibration
  (`FORMAT_VERSION` ≥3) is worth far more than any one additive expert, and
  its own calibration context is too coarse to isolate a sparse expert's
  signal from the six real experts' own. Direct isolation on an
  interleaved-audio-like fixture (S2-R19): production `encode_sse` cost
  27,377 bytes; the same six experts through plain bittree with no SSE cost
  36,943 bytes (+34.9%); six experts plus the additive PPM expert (S1-P3,
  S2-A100) through that same plain bittree cost 36,825 bytes, a small
  genuine PPM gain dwarfed by the SSE gap. Whether an expert's own signal
  survives real SSE calibration depends on how dense it is: the column
  expert's dense, always-present signal (S1-P5) survived partially (S2-A76:
  pre-SSE −0.032494 b/B shrank to −0.012452 post-SSE on
  `sqlite_like_records`; fully washed on `interleaved_audio16`, −0.021819 to
  +0.000604) and shipped (ADR-0046). The PPM expert's sparse, intermittent
  signal (reports 0.0 whenever its bank has never seen the context) did
  not: a dedicated SSE table for it (S2-R18) flipped its train net from
  S2-A100's pre-SSE −0.005530 b/B to +0.002604 b/B, because a calibration
  key that cannot distinguish "expert silent" from "expert active" blends
  both into one trajectory per node. Consequence: judge a new mixer expert
  on a real bittree+SSE bitstream, never a pre-SSE ideal-cost number alone,
  and expect an intermittent signal (S1-P8 and beyond) to need a coding
  mechanism that gives SSE the missing "is this expert active" axis, not
  another calibration variant on the ones S1-P3 already exhausted (S2-R16
  through S2-R19).

## Accepted (architecture as of Rust v0.6)

- S1-A1 | ACCEPTED | Pipeline: filter bank → LZ → adaptive entropy coder.
  Filters tried per input, kept only if they win (PNG-style trial selection —
  histogram and order-1 proxies for filter selection were both falsified;
  trial everything, trust nothing).
- S1-A2 | ACCEPTED | Filter bank: delta stride-k (k=1,2,4; auto-stride via
  empirical record-length detection — kennedy.xls 0.34 vs xz 0.64), transpose
  (x-ray −0.47), BCJ x86, base64-unwrap (single biggest drop of its session),
  reverse (right-anchored structure is real).
- S1-A3 | ACCEPTED | LZ: optimal-parse two-pass priced DP, 3-slot repeat-offset
  cache carried IN the DP state (post-pass rep bolting was measurably worse),
  bucket-boundary length candidates, long-match carry, rep-aware price
  iteration, lazy fallback for fast path. 1 MB window.
- S1-A4 | ACCEPTED | Entropy stage: context-mixing binary-ish AC. Six experts
  (nibble-context, order-0, hashed order-2, alignment, two-rate fast/slow
  counters), gradient-derived mixing weights (Mahoney 2005 — replaced ad-hoc
  EG mixer, −0.190 train), context-sensitive MIX weight selection (ZPAQ),
  split literal/length models (it30: length codes polluting literal models was
  a silent tax on EVERY dataset — the most valuable find was a dumb bug).
- S1-A5 | ACCEPTED | Integer-only probability path (DOD arena, fused
  blend+quantize loop). Retired the cross-platform f64 determinism hazard;
  also 1.5–4× speed. Autovectorizes.
- S1-A6 | ACCEPTED | Block-parallel encode/decode (2 MB blocks) costs ~2.3%
  ratio (model-reset tax) — same trade zstd -T makes. Correct, unmeasured
  scaling (1-core container).

## Rejected (do not re-run without changed conditions)

- S1-R1 | REJECTED | Delta filter on text: numeric differences of letters are
  MORE scattered than the letters. Filters must match the structure kind.
- S1-R2 | REJECTED | Parity context for audio: the d2 filter already
  de-interleaves; phase information was spent. Filters and contexts can be
  substitutes too.
- S1-R3 | REJECTED | Offset-by-length conditioning: flat, no effect.
- S1-R4 | REJECTED ×4, then ACCEPTED | Rich literal contexts: died by iid-tax,
  data starvation, global-mixing inadequacy, and count-backoff dilution — all
  at 10 KB slices; accepted at real file sizes (see S1-L4). The near-miss
  diagnosis named the right fix: PPM-style escape (back off only for symbols
  unseen in context), still a LEAD below.
- S1-R5 | REJECTED | Count-backoff toward order-0 for literals: damages exactly
  the contexts that predict best (val objectors: json, log).
- S2-R1 | REJECTED | S1-P1's third slice: wired `Sse` + `encode_bit`/
  `decode_bit` (S2-A40/S2-A41) behind the flag model's literal/copy
  sub-decision, decomposing the old three-ary flag `Model` into an
  SSE-calibrated `is_copy` bit plus a `copy_kind` bit (`FORMAT_VERSION` 3
  candidate; kept `codec::decode` able to read `FORMAT_VERSION` 2 frames
  too, since `tests/golden/v2-lz-repeated-text` commits this crate to
  that forever). Measured on `bench::baseline`'s 11 train-tier cases and
  the two sealed-only kinds (`access_log`, `gradient_image`): train net
  effect ~+0.011 b/B worse (7 of 11 cases regressed, all individually
  under `TOLERANCE_BITS`; `entropy_ladder_h6` alone +0.007), sealed split
  one improvement (`access_log` −0.0014) and one regression
  (`gradient_image` +0.0072). No train improvement and one validation
  regression fails corpus policy's accept rule outright. Mechanism: an
  order-0 adaptive frequency count over a single binary outcome (what
  `is_copy` already was before this change) has little systematic
  calibration bias for SSE to correct — SSE earns its keep calibrating a
  *compound* estimate (several signals blended, e.g. a context-mixing
  predictor's output), not a lone frequency counter already tracking its
  own rate — consistent with the small but real ladder-case tax
  `research/corpus/POLICY.md`'s entropy ladder exists to catch. Separately,
  none of the train/sealed generators are natural-language text, so this
  slice never actually tested S1-P1's named target (the five zstd text
  holdouts); that is a real corpus gap, not a workaround (finals are
  never inside the experiment loop, so Canterbury could not have been the
  accept signal here regardless). Candidate code (the `codec.rs`/`lib.rs`
  wiring and dual-version decode) reverted in full, per the
  `compression-experiment` skill's "delete rejected candidate code" —
  `Sse` and `Encoder::encode_bit`/`Decoder::decode_bit` themselves
  (S2-A40/S2-A41) are unaffected, since this rejection is about their
  combination with `is_copy`, not their own correctness.
- S2-R2 | REJECTED | S1-P2's wiring slice: swapped `dp_round`'s hash-chain
  `MatchFinder` for `BinaryTreeMatchFinder` (S2-A42), matching each
  position's `finder.insert(i)` + `finder.find_best(i, ...)` pair with one
  `finder.insert_and_find(i, MAX_TREE_DEPTH_OPTIMAL)` call (same 640 depth
  as the retired `MAX_CHAIN_TRIES_OPTIMAL`, held equal on purpose so the
  measurement isolated the finder swap). Ratio-wise this won outright: net
  train effect ~−0.054 b/B across `bench::baseline`'s 11 cases (no case
  regressed; `entropy_ladder_h1` −0.029, `entropy_ladder_h2` −0.012,
  `markov_h8_2_trap` −0.012 carried most of it), sealed split both flat or
  improved (`access_log` −0.00016, `gradient_image` unchanged). Rejected
  anyway: `cargo test --all-targets` failed on
  `lz::tests::optimal_roundtrip_long_run_of_one_repeated_byte_stays_linear`,
  a committed regression guard (issue #179) that requires a 200,000-byte
  single-byte-run to parse in under 15s — this wiring took 71s. Mechanism:
  `BinaryTreeMatchFinder::insert_and_find` fuses insertion with search in
  one mutating call (S2-A42's own docs), so `dp_round`'s `carry` reuse can
  no longer skip the walk on a long run the way it skipped
  `MatchFinder::find_best` — it can only skip *using* a fresher result,
  not computing one. Compounding that, S2-A42 also deliberately deferred
  the length-prefix-reuse optimization (`len0`/`len1`) real bt4 finders use
  to keep each comparison near the tree height; without it, highly
  repetitive data (near-identical suffixes everywhere) makes
  `suffix_common_len` return close to `MAX_MATCH_LEN` (65535) on most of
  the up to `max_depth` (640) candidates `insert_and_find` visits per
  position, an unbounded-by-carry O(max_depth × MAX_MATCH_LEN) per-position
  cost the hash-chain path never had. A ratio-only measurement (this
  journal's usual accept gate) would have missed this: the failure surfaced
  from the existing test suite, not from `bench::baseline`. Next attempt
  needs the length-prefix-reuse optimization, a cheap insert-only fast path
  so `carry` can skip the walk again, or both, before this finder can
  safely replace `MatchFinder` in `dp_round`. Candidate code (the
  `dp_round`/`next_match_candidate` wiring and `MAX_TREE_DEPTH_OPTIMAL`)
  reverted in full; `BinaryTreeMatchFinder` itself (S2-A42) is unaffected.
- S2-R3 | REJECTED | S1-P2's other wiring slice: fed `dp_round`'s own
  forward pass into `PriceCounts::observe` (S2-A50; left main in #1747)
  as it advanced, rebuilding `PriceTable` from the running counts every
  `PRICE_REBUILD_INTERVAL` (4,096) finalized moves instead of leaving
  prices frozen at the round's seed table for its whole pass. Every
  position's `dp[i]`/`parent[i]` is finalized in strictly increasing order
  (proved in S2-A50), so observing `parent[i]`'s move the instant the loop
  reaches `i` is sound regardless of whether `i` ends up on the final
  backtrace. Measured on `bench::baseline`'s 11 train-tier cases and the
  two sealed-only kinds: train net effect ~−0.050 b/B
  (`entropy_ladder_h4` −0.027, `entropy_ladder_h6` −0.016,
  `markov_h8_2_trap` −0.011 carried most of it; two cases regressed within
  tolerance, `base64_wrapped` +0.0096 and `json_records` +0.0077), sealed
  split one regression (`access_log` +0.0178) and one improvement
  (`gradient_image` −0.0053). One validation regression fails corpus
  policy's accept rule outright, independent of the net train number.
  Mechanism: observing *every* position's finalizing move, not just the
  tokens the final backtrace actually uses, feeds the running price table
  with locally-competitive-but-discarded candidates alongside real ones:
  for literal-context-heavy, text-like data (`json_records`, `access_log`)
  that noise measurably hurts the literal price table's fit to the
  sequence actually emitted; for near-memoryless sources (the entropy
  ladder, the markov trap) more samples of any kind help pure frequency
  convergence regardless of which candidate produced them, which is why
  the net aggregate looks like a win while the named target
  (sqlite/json/jsonl) does not move favorably, the same shape of false
  signal S2-A47 flagged once already. Swept `PRICE_REBUILD_INTERVAL` at
  256/512/1024/2048/4096 on train only (`research/corpus/POLICY.md`
  permits tuning against train): the per-case sign pattern was identical
  at every value, so this is not an undertuned cadence, it is the sampling
  rule itself. Next attempt, if any, wants to observe only tokens that
  survive to the final backtrace (a backward pass after the forward DP
  completes, or restructuring the loop to discover the backtrace
  incrementally), not every position's locally-finalized move. Candidate
  code (the `dp_round`/`parse_optimal` wiring, `move_to_token`,
  `PRICE_REBUILD_INTERVAL`) reverted in full; `PriceCounts::tally`
  (S2-A50) is unaffected, and `observe` left main in #1747.
- S2-R4 | REJECTED | S2-A56's own closing line named the next candidate
  slice: whether a fourth `dp_round` keeps paying. It does on train but not
  on sealed, so it is rejected on the same rule that sank S2-R3, at a much
  smaller magnitude. Wiring: identical pattern to S2-A56's own addition,
  reseeding a fourth round's price table from the third round's own token
  sequence; no new DP machinery. Measured on `bench::baseline`'s 11 train
  cases and the two sealed-only kinds (`access_log`, `gradient_image`),
  `CASE_LEN` 50,000, fixed seeds: train net effect ~−0.0197 b/B, nine of
  eleven cases improved (`entropy_ladder_h6` −0.00736, `entropy_ladder_h2`
  −0.00432, `markov_h8_2_trap` −0.00416 carried most of it), two flat
  (`entropy_ladder_h8`, `interleaved_audio16`), one regression within
  `TOLERANCE_BITS` (`base64_wrapped` +0.00208, its second round in a row
  moving the wrong way, now S2-A56 and S2-R4 both). Sealed split: one
  regression, `access_log` +0.00032; one improvement, `gradient_image`
  −0.00288. The `access_log` regression is two orders of magnitude smaller
  than S2-R3's (+0.0178) but the corpus policy's accept rule draws no
  tolerance line for the sealed set the way `TOLERANCE_BITS` does for the
  CI gate: "no validation regression" is binary, and S2-R3's own text
  already ruled a validation regression fails the accept rule "independent
  of the net train number." Applying a magnitude carve-out here that S2-R3
  did not get would be tuning the accept rule against the outcome, not
  applying it. Mechanism not diagnosed further (unlike S2-R3, this is not a
  new sampling rule, just one more reseed of an already-converging table;
  a plausible read is the DP approaching a fixed point where each
  subsequent round's price table overfits the previous round's specific
  token sequence rather than the source, with `access_log`'s literal-heavy
  structure the first to show it). `dp_round`/`parse_optimal` unchanged
  from S2-A56's three-round shape; candidate code (the fourth `dp_round`
  call and its reseed) never committed, only exercised via a local
  scratch example, deleted after measurement. Remaining S1-P2 scope
  unchanged: an observation rule limited to backtrace survivors, still
  unbuilt (S2-A51/S2-R3's stopping point). A fifth-plus round is not a
  standing lead on this evidence; the DP round count stays at three until
  something changes the mechanism, not just the parameter.
- S2-R5 | REJECTED | S1-P2's own named remaining scope after S2-R3 (and
  still open after S2-R4, an unrelated fourth-round variant): an
  observation rule limited to tokens that survive to the final backtrace,
  not every position's locally-finalized move. Implemented as a backward
  walk over `state.parent` every `OBSERVE_INTERVAL` (4,096) positions,
  from the current (already-finalized, per S2-A50) position back to the
  previous checkpoint, feeding only the moves actually on that walk into
  `PriceCounts::observe` (left main in #1747); unlike S2-R3, a discarded
  `relax` candidate is never counted, only a move the DP kept. Not the round's *true* final
  backtrace either (that only exists once position `n` is reached, and an
  intermediate checkpoint's chain to reach position `i` can differ from
  the chain the eventual full backtrace uses to cross the same span), but
  strictly closer to it than S2-R3's every-candidate sweep. Measured on
  `bench::baseline`'s 11 train-tier cases and the two sealed-only kinds,
  `CASE_LEN` 50,000, fixed seeds: net train effect ~0.000 b/B (five cases
  improved, one flat, five regressed, no net direction —
  `entropy_ladder_h4` −0.09184 the largest single mover, offset almost
  exactly by `x86_dense_code` +0.032, `base64_wrapped` +0.01584,
  `markov_h8_2_trap`/`entropy_ladder_h2` +0.0248 each,
  `entropy_ladder_h1` +0.01152). Sealed split: `access_log` +0.00256
  (regression), `gradient_image` −0.01264 (improvement). One validation
  regression fails corpus policy's accept rule outright, independent of
  the net train number (S2-R3's own ruling). S1-P2's named
  sqlite/json/jsonl target was a wash, not a win: `sqlite_like_records`
  −0.00208, `json_records` +0.00208, exactly offsetting. Mechanism: this
  slice specifically removed S2-R3's diagnosed noise source (discarded
  candidates), and the sealed regression persisted anyway — evidence
  S2-R3's "candidate noise" diagnosis was not the complete explanation.
  A better-supported read: each checkpoint's running counts are built
  from only the file's own prefix consumed so far, a partial and
  potentially unrepresentative sample once a source's structure varies
  over its length the way literal-heavy log/record formats
  (`access_log`, `json_records` — the two cases both this slice and
  S2-R3 regressed) do; repricing mid-round pulls the table toward the
  prefix's specific shape at the cost of the remainder, a recency bias
  rather than a candidate-selection one. Candidate code (the `dp_round`
  checkpoint walk, `OBSERVE_INTERVAL`, the `move_len`/`move_to_token`
  extraction from `reconstruct`, and the added test) reverted in full,
  matching every prior S1-P2 rejection; `PriceCounts::tally`
  (S2-A50) is unaffected, and `observe` left main in #1747.
- S2-R6 | REJECTED | S1-P3's own remaining scope (S2-A57's module doc):
  pick where the PPM escape's lower-order fallback lands. Tried "order-0"
  — [`crate::literal::Literal`] already has one non-context-keyed bank
  (`ORDER0_BASE`) with strictly more evidence than any of its five
  context-specific experts, and every one of those five is exactly as
  likely to be sparse as whichever one is escaping, so order-0 was the
  best-reasoned of the doc's three named candidates. Measured before
  committing to a wiring: a new pairing method,
  `Literal::ideal_cost_bits_escape_fallback_experiment`, computed each
  literal byte's ideal cost twice from the same pre-update model state —
  once under the shipped mix, once with a substitution rule (an expert
  whose own bank has never observed this exact symbol beyond its initial
  Laplace floor, `freq == 1`, contributes order-0's own frequency/total
  for that symbol instead) — updating the model only once, from the real
  frequencies, so the pair shares one adaptation trajectory and differs
  only in what it's priced at. `Literal::mix`'s own weighted-average
  identity guarantees the baseline side sums to `1.0` across all 256
  symbols; the substituted side generally does not (a bank's 256 entries
  become a mix of its own normalized mass and order-0's, two
  differently-normalized sources), so the pairing method builds the full
  256-symbol distribution both ways and divides by each one's own true
  sum rather than assuming one — caught by a test that initially asserted
  the wrong invariant (see the accepted code, `mixed_distribution`'s own
  doc). Not wired into `Method`/`FORMAT_VERSION`; a matching whole-file
  pairing, `codec::ideal_cost_bits_escape_fallback_experiment`, priced
  every non-literal symbol identically into both totals (the hypothesis
  names literal contexts only) and let a scratch bin
  (`bench/src/bin/scratch_ppm_fallback.rs`, deleted after this
  measurement per `research/README.md`'s convention) run it over
  `bench::baseline`'s 11 train cases and the two sealed-only kinds, fixed
  seeds, `CASE_LEN` 50,000, matching S2-A56's methodology. Net regression:
  +0.0458 b/B average across the 11 train cases (5 improved, 6
  regressed), dominated by `interleaved_audio16` (+0.243097),
  `markov_h8_2_trap` (+0.128494), `x86_dense_code` (+0.078521), and
  S1-P3's own named target `sqlite_like_records` (+0.039703, the wrong
  direction). Sealed split: `access_log` −0.001425 (mild improvement),
  `gradient_image` +0.541159 (severe regression) — one validation
  regression fails corpus policy's accept rule outright, independent of
  the net train number. Only the entropy ladder's lower-order points and
  `json_records` improved (`entropy_ladder_h1` −0.002357 through `_h6`
  −0.007524, `json_records` −0.002649), `entropy_ladder_h8` flipped
  positive (+0.019302). Mechanism: order-0's fallback helps exactly when
  a byte's likelihood does not depend on context — true by construction
  for the entropy ladder (IID sources), where the global marginal and any
  local one coincide — and actively hurts whenever it does, which is
  every other case tested, including two purpose-built or real-world
  classes: `markov_h8_2_trap` is specifically constructed so the global
  histogram is uniform and uninformative while conditional structure
  carries all the signal, so substituting the global marginal into a
  sparse context destroys exactly the information the mixer needs; the
  four structured generators (`interleaved_audio16`, `gradient_image`,
  `sqlite_like_records`, `x86_dense_code`) each have systematically
  different local distributions across positions/contexts by
  construction (interleaved channels, image rows, fixed-width records,
  opcode patterns), so a fresh context's "never seen here" usually means
  "hasn't recurred yet," not "globally rare," and order-0's confidently-
  skewed global answer is worse than the neutral floor it replaced. This
  doc's own distinction from `JOURNAL` S1-R5 ("this primitive escapes
  only a genuinely never-seen symbol; a well-trained context essentially
  never pays the escape cost") holds in principle but does not save the
  result: a context-specific bank stays sparse for a long time in exactly
  the structured formats this project targets, so the fallback fires
  often enough to matter — a milder version of S1-R5's own failure mode
  (leaning on order-0 damages the contexts that most need to stay
  confident), reached by a different, more conditional route. Candidate
  code (`Literal::mixed_distribution`,
  `Literal::ideal_cost_bits_escape_fallback_experiment`, their five unit
  tests, and `codec::EscapeFallbackExperimentSink`/
  `ideal_cost_bits_escape_fallback_experiment`) reverted in full; `Ppm`
  itself (S2-A57) is unaffected — this slice never routed through it (see
  its own module doc for why: `Literal`'s "unseen" signal is `freq == 1`,
  one level up from `Ppm`'s `freq == 0`, so a second copy of `Ppm`'s
  bookkeeping would have duplicated state `Literal` already carries).
  `research/progress.jsonl` it106. Remaining S1-P3 scope: unclear, the
  same shape S1-P2 reached after its own repeated rejections — a fallback
  target other than "the global marginal," not a third variant of "which
  existing bank," is owed before spending another slice here.
- S2-R7 | REJECTED | S1-P4's own remaining scope (S2-A63's closing note):
  decide whether the wired `WINDOW` (`lz::WINDOW`, 1 MiB) should itself
  grow toward the `2^21 - 1` offset-bucket ceiling S2-A63 proved free of
  format cost, given both a real bpb effect and the encode-time cost of a
  larger tree named as still open. Measured with a throwaway (uncommitted)
  scratch binary, `bench/src/bin/window_experiment.rs` (deleted after this
  measurement, per S2-R6's own convention), `codec::
  ideal_cost_bits_with_window` (left main in #1584) at `old_window = lz::WINDOW` (1,048,576)
  vs `new_window = 2,097,151` (`2^21 - 1`), release build, at 4,000,000
  bytes per case (`bench::baseline`'s own `CASE_LEN`, 50,000, cannot show
  any window effect at all — every distance in a case that small sits
  far under `WINDOW` itself regardless of which window is wired, so this
  needed its own, much larger, ad hoc length): train seed
  `0xC0FFEE123456789A` (S2-A63's own key) across `bench::baseline`'s four
  train-eligible non-ladder kinds, mean **-0.007797 b/B**
  (`sqlite_like_records` -0.006542, `markov_h8_2_trap` -0.025424,
  `x86_dense_code` +0.000505, `json_records` +0.000273 — the two
  improvements come from incidental multi-megabyte-scale recurrence
  `long_range_repeat` engineers on purpose, `markov_h8_2_trap`'s bounded
  low-conditional-entropy state space revisiting old states, `sqlite_like_
  records`'s synthetic record structure repeating widely by chance at this
  length; neither is the kind of structure the two-generator regression
  represents). Sealed check at `sealed_seed(0xC0FFEE123456789A)`, the same
  pairing S2-A63/S2-R4 use, on both actual sealed-only kinds
  (`bench::baseline` excludes `access_log`/`gradient_image` from the train
  gate for exactly this reason): both regressed — `access_log` +0.000189
  b/B, `gradient_image` +0.000092 b/B. Small in absolute terms — roughly
  0.6x and 0.3x of S2-R4's own deciding regression (`access_log`
  +0.00032), not an order of magnitude below it as an earlier draft of
  this entry miscalculated (a stray byte-to-bit conversion inflated every
  delta in this paragraph 8x; corrected 2026-08-29, PR #353 review) — but
  real and consistent in direction across both sealed kinds, not a coin
  flip.
  Encode time (the same `ideal_cost_bits_with_window` calls, wall clock)
  grew 1.05x-1.41x at `new_window` across every case measured, consistent
  with `insert_and_find`'s own docs: a smaller window lets the
  distance-eviction check (`distance > self.window`) cut a tree walk short
  before `max_depth` every time it hits an out-of-window node, so growing
  the window mostly removes that early exit rather than adding new work —
  bounded by `MAX_TREE_DEPTH_OPTIMAL`/`NICE_LEN_OPTIMAL` regardless (no
  case here reached 1.5x), but real, and paid on every position, not just
  ones near a genuine repeat. Also measured, unchanged from an earlier
  pass of this same slice: a `bench::long_range_repeat` case with its
  planted repeat moved out to `new_window - 4,096` (near the candidate
  ceiling itself, rather than S2-A63's 150,000-byte-past-`WINDOW` case),
  **-0.012543 b/B**, confirming the win still holds at the far edge of the
  candidate window. **Rejected**, applying the same rule S2-R3/S2-R4
  named explicitly: a validation regression fails corpus policy's accept
  rule independent of the net train number, and both sealed-only kinds
  regressed, consistently, not as noise — despite a net-improving train
  mean, itself driven by incidental recurrence rather than the structure
  the lead's own named targets (Silesia's `mozilla`/`nci`/`samba`/`sao`/
  `webster`) actually have. A blanket bump of the wired `WINDOW` costs
  the sealed set real bpb and every measured case real encode time to win
  only on content with recurrence the current window already can't see,
  which is exactly the trade a global constant cannot make conditionally.
  `research/progress.jsonl` it112. Remaining S1-P4 scope: growing
  `WINDOW` unconditionally is closed off by this result; what is left is
  either a content-adaptive trigger (grow the window only when a cheap
  pre-pass suggests recurrence past it exists, paying the encode-time
  cost only where the bpb win is real) or accepting the bpb/speed cost as
  a deliberate large-file mode distinct from the default (ROADMAP M5
  SPEED territory, not this lead's own scope) — neither designed nor
  measured here.

## Standing leads (ordered; the heartbeat picks from the top)

- S1-D1 | RESOLVED 2026-08-20 | Founding artifacts fully imported to
  `research/imports/session-1/` (codec, complete harness, state, progress
  log). Codec import-verified lossless; harness verified end-to-end — it
  reproduces the it31 champion's sealed-validation scores exactly (VAL
  20.697) and is resumable at it31. Sole residue: it32–it41 artifacts
  postdate the archive (transcript-only). Porting the codec into `src/` is
  ROADMAP M1.
- S1-D2 | DEBT | Benchmark harness in-repo: Silesia + Canterbury fetch,
  entropy-ladder + markov-trap generators, sealed validation split, regret
  scoring, baseline gate in CI, progress graphs from progress.jsonl.
- S2-A1 | ACCEPTED | First slice of S1-D2: the two mandatory corpus
  generators (POLICY.md) ported to Rust as a new `bench/` workspace crate —
  `entropy_ladder` (iid bytes at a chosen order-0 entropy) and
  `markov_h8_2_trap` (uniform histogram, low conditional entropy). Behavior
  ported from the founding session's `corpus.py` (`_skewed_weights` bisection
  + additive random walk), not the code (ADR-0006). | Measured on 200,000-byte
  samples, seed 0xC0FFEE123456789A: entropy ladder targets {1,2,4,6,8} bits
  landed at {0.998, 1.998, 3.997, 5.996, 7.999} (all within 0.004 bits);
  markov-H8/2 trap landed at h0=7.998, h1=1.987 (targets 8.0/2.0). | No
  round-trip, ratio, or sealed-validation measurement in this change — there
  is no real codec yet (M1) and no champion to diff against, so this is
  infra, not an experiment; `progress.jsonl` records it as `kind: "patch"`
  with null bpb deltas per the prerequisite-check rule. Root `Cargo.toml`
  gained `[workspace]`; core crate (`mothergod`) still zero-deps (ADR-0002),
  `bench/` depends on it by path. Remaining S1-D2 scope untouched: see S2-D1.
- S2-A2 | ACCEPTED | First slice of M1: the fixed-stride delta filter
  (JOURNAL S1-A2) ported to `src/filters.rs` as a standalone reversible
  transform (`encode`/`decode`, wrapping arithmetic, `stride: NonZeroUsize`
  so a zero stride — which would destroy data instead of transforming it —
  is unrepresentable rather than runtime-checked). Behavior ported from the
  archive's `sdelta`/`usdelta` (`research/imports/session-1/mothergod.rs`),
  not the code (ADR-0006): forward accumulation reads the mutable output on
  decode, the immutable input on encode, so short-data and zero-length
  inputs are a no-op in both directions with no bounds panic. | 6 unit
  tests (round-trip across 10 strides between 1 and 1001 on 1000-byte
  cyclic data, empty input, single byte, stride longer than data, u8-wrap
  construction); `cargo
  fmt`/`clippy --all-targets -- --deny warnings`/`test --all-targets`/`test
  --doc`/`doc --no-deps` all clean. | No bpb measurement: this filter is not
  yet wired to a `Method` variant (needs parse+models+coder to be worth
  measuring, and a `FORMAT_VERSION` bump per CLAUDE.md hard rule 5 once it
  is), so there is still no champion to diff against — `progress.jsonl`
  records this as `kind: "patch"` with null bpb deltas, same as S2-A1.
  Exposed as `pub mod filters` (not `pub(crate)`): keeps the module reachable
  without tripping `dead_code` under `--deny warnings` while unwired, and
  filters are a defensible standalone library surface on their own merits.
  Remaining M1 scope: see S2-D2.
- S2-A3 | ACCEPTED | Second slice of M1: the row-major-to-column-major
  transpose filter (`JOURNAL` S1-A2) ported to `src/filters.rs` as a
  standalone reversible transform (`transpose::encode`/`decode`), mirroring
  S2-A2's structure. Behavior ported from the archive's `tpose`/`untpose`
  (`research/imports/session-1/mothergod.rs`), not the code (ADR-0006):
  rewrites `data`, interpreted as rows of `columns` bytes, column by
  column; `columns` is `NonZeroUsize` so a zero column count (no rows to
  transpose) is unrepresentable. `filters.rs` split its flat `encode`/
  `decode` into `delta` and `transpose` submodules so the two filters'
  functions of the same name don't collide — no external code referenced
  the old flat names (grepped clean), so the rename is not a breaking
  change to anything real. | 6 unit tests per filter kind (12 total, up
  from 6): round-trip across 10 column counts between 1 and 1001 on
  1000-byte cyclic data, empty input, single byte, columns wider than the
  data, an explicit grouping check on a short example, single-column
  identity; `cargo fmt`/`clippy --all-targets -- --deny
  warnings`/`test --all-targets`/`test --doc`/`doc --no-deps` all clean. |
  No bpb measurement, same reason as S2-A2: not yet wired to a `Method`
  variant, so there is still no champion to diff against —
  `progress.jsonl` records this as `kind: "patch"` with null bpb deltas.
  Remaining M1 scope: see S2-D2.
- S2-A4 | ACCEPTED | Third slice of M1: the x86 call/jmp (BCJ) filter
  (`JOURNAL` S1-A2) ported to `src/filters.rs` as a standalone reversible
  transform (`bcj::encode`/`decode`), mirroring S2-A2/S2-A3's structure.
  Behavior ported from the archive's `bcj(d, enc)` (`research/imports/
  session-1/mothergod.rs`), not the code (ADR-0006): the single
  boolean-flag function became two functions, one per direction, matching
  this module's established encode/decode-pair shape. Rewrites the 4-byte
  little-endian operand following every `0xE8`/`0xE9` opcode between a
  position-relative offset and an absolute one; only the opcode byte gates
  which positions are touched, and the scan jumps past the whole
  instruction on a match, so the operand bytes it just wrote are never
  re-examined as a new opcode — decode rediscovers exactly the same
  positions encode found. | 8 unit tests: round-trip on empty input, an
  opcode with too few trailing bytes to hold an operand (identity), an
  explicit E8 and E9 operand rewrite check, identity when no opcode byte
  is present, round-trip over 2000 bytes of cyclic data (which contains
  0xE8/0xE9), 20 adjacent instructions back to back, and an operand large
  enough that the relative-to-absolute add wraps u32; `cargo
  fmt`/`clippy --all-targets -- --deny warnings`/`test --all-targets`/`test
  --doc` all clean (`doc --no-deps` under `RUSTDOCFLAGS=--deny warnings`
  blocked locally by an unrelated sandbox permission gate on env-prefixed
  commands; plain `cargo doc --no-deps` built with zero warnings and CI's
  `doc` gate re-verifies with the flag before merge). | No bpb measurement,
  same reason as S2-A2/S2-A3: not yet wired to a `Method` variant, so
  there is still no champion to diff against — `progress.jsonl` records
  this as `kind: "patch"` with null bpb deltas. Remaining M1 scope: see
  S2-D2 (now base64-unwrap, reverse, `pick_filters`, LZ, models, coder,
  and `Method` wiring only).
- S2-A5 | ACCEPTED | Fourth slice of M1: the base64-unwrap filter
  (`JOURNAL` S1-A2, "single biggest drop of its session") ported to
  `src/filters.rs` as a standalone reversible transform
  (`base64_unwrap::encode`/`decode`). Behavior ported from the archive's
  `filt`/`unfilt` pair (`research/imports/session-1/research_state.json`
  `.filters.b64`; absent from `mothergod.rs`, confirmed by S2-A4's
  cross-check), not the code (ADR-0006): unlike delta/transpose/bcj, this
  filter's decision (unwrap or not) is data-dependent rather than a
  caller-supplied parameter, so `encode` always prepends a one-byte flag
  (`1` = unwrapped, `0` = passed through) and `decode` reads it back
  instead of taking a filter parameter — the shape a self-describing
  filter needs, distinct from the other three's pure `data -> data`
  pairs. A standard base64 codec (encode/strict decode, zero
  dependencies) was written to support it, since the crate has no base64
  crate to call (ADR-0002); "canonical" is checked by re-encoding the
  decoded bytes and comparing to the input, which catches non-canonical
  padding bits the same way the archive's `b64encode(dec)==d` check did.
  | 10 unit tests: round-trip on empty input and input too short to try
  (`MIN_LEN`), unwrap of valid base64, pass-through of non-base64 data,
  pass-through of invalid padding placement, pass-through of valid-looking
  but non-canonical padding bits (an explicit guard-exercise assertion),
  round-trip across all three padding-length classes, decode of empty
  input, and round-trip of a 300-byte binary payload; `cargo
  fmt`/`clippy --all-targets -- --deny warnings`/`test --all-targets`/`test
  --doc`/`doc --no-deps` (plain, `RUSTDOCFLAGS=--deny warnings` blocked
  locally by the same sandbox permission gate noted in S2-A4; zero
  warnings either way) all clean. | No bpb measurement, same reason as
  S2-A2 through S2-A4: not yet wired to a `Method` variant, so there is
  still no champion to diff against — `progress.jsonl` records this as
  `kind: "patch"` with null bpb deltas. Remaining M1 scope: see S2-D2
  (now `reverse`, `pick_filters`, LZ, models, coder, and `Method` wiring
  only).
- S2-A6 | ACCEPTED | Fifth and final filter slice of M1: byte-order
  reversal (`JOURNAL` S1-A2, "right-anchored structure is real") ported
  to `src/filters.rs` as a standalone reversible transform
  (`reverse::encode`/`decode`). Behavior ported from the archive's
  `filt`/`unfilt` pair (`research/imports/session-1/research_state.json`
  `.filters.rev`; absent from `mothergod.rs`, same basis as S2-A5's
  `.filters.b64` port), not the code (ADR-0006): `filt`/`unfilt` are both
  `d[::-1]`, so this filter is its own inverse — `decode` is `encode`
  under a different name, kept as two functions to match the other four
  filters' encode/decode-pair shape rather than exposing a single
  `reverse` function callers would have to know is symmetric. | 6 unit
  tests: round-trip on empty input and a single byte, an explicit
  byte-order check, an explicit "encoding twice is the identity" check,
  round-trip across 8 lengths between 0 and 1000 on 1000-byte cyclic
  data, and a palindrome as a fixed point of `encode`; `cargo
  fmt`/`clippy --all-targets -- --deny warnings`/`test --all-targets`/
  `test --doc`/`doc --no-deps` all clean. | No bpb measurement, same
  reason as S2-A2 through S2-A5: not yet wired to a `Method` variant, so
  there is still no champion to diff against — `progress.jsonl` records
  this as `kind: "patch"` with null bpb deltas. Completes M1's filter-bank
  checklist (all five kinds from S1-A2 now in `src/filters.rs`); remaining
  M1 scope: see S2-D2 (now `pick_filters`, LZ, models, coder, and `Method`
  wiring only).
- S2-A7 | ACCEPTED | Sixth slice of M1: the `pick_filters` trial-selection
  heuristic ported to `src/filters.rs` as a `select` submodule
  (`select::pick`, `select::Candidate`), mirroring the other filter
  submodules' structure. Behavior ported from the archive's
  `pick_filters` (`research/imports/session-1/mothergod.rs`), not the
  code (ADR-0006): only the filters `pick_filters` itself covers —
  delta, BCJ, transpose — are shortlisted; `base64_unwrap` and `reverse`
  are absent from that function in the archive too (same basis as
  S2-A5/S2-A6). One behavior-preserving deviation from the archive's raw
  `u8` candidate ids (0=identity, 1..=96=delta stride, 97=BCJ,
  100+i=transpose): a `Candidate` enum, so a caller can't mix up a delta
  stride with a transpose column count — both are plain integers in the
  archive's id space. `NonZeroUsize` for stride/column count, matching
  `delta`/`transpose`'s existing parameter types. | 6 unit tests:
  identity always present (including on empty input), a synthetic
  small-random-walk fixture where the winning candidate is the delta
  stride matching the walk's column count, an opcode-dense fixture that
  shortlists BCJ and a sparse one that doesn't, a transpose-structured
  fixture that shortlists a transpose candidate, and a length check that
  transpose is never shortlisted below `MIN_TRANSPOSE_LEN`; `cargo
  fmt`/`clippy --all-targets -- --deny warnings`/`test --all-targets`/
  `test --doc`/`doc --no-deps` all clean. | No bpb measurement, same
  reason as S2-A2 through S2-A6: `pick` is not yet called by anything —
  wiring it into an actual trial-encode loop needs the LZ/model/coder
  stages this shortlist is meant to gate, still to come. `progress.jsonl`
  records this as `kind: "patch"` with null bpb deltas. Remaining M1
  scope: see S2-D2 (now LZ, models, coder, and `Method` wiring only).
- S2-A8 | ACCEPTED | Seventh slice of M1, and the first LZ slice: the
  greedy/lazy parser ported to a new `src/lz.rs` module (`Token`,
  `parse_greedy`), plus `replay`, its inverse. Behavior ported from the
  archive's `lz` (`research/imports/session-1/mothergod.rs`), not
  `lz_opt`, not the code (ADR-0006): `lz_opt`'s DP prices candidates
  against the entropy models' own frequency tables, which don't exist
  in this crate yet, and `lz_opt` runs `lz` internally as its
  price-seeding first pass — this parser is a real prerequisite, not a
  detour. One behavior-preserving deviation: the archive's single
  `find` closure (shared by the rep-cache scan and the hash-chain
  search) becomes two named functions (`match_len`,
  `MatchFinder::find_best`), and its raw `(usize, usize)` `(0, 0)`
  "no match" sentinel pair becomes `Option<(usize, Distance)>` —
  `Distance` a `NonZeroU32` newtype, so a match can no longer be
  represented with a zero distance, closing the exact confusion class
  the session-1 port bug came from (`rust-craft` skill,
  type-precision: a rep-symbol/offset-bucket collision that existed
  because an invariant lived only in one implementation's window
  size). `RepSlot` is an enum (`First`/`Second`/`Third`), not a raw
  index, for the same reason. | 11 unit tests: empty input, a single
  byte, an all-literals fixture with no repeats, a simple 5x repeat
  (exercises `Token::Match`), a 1000-byte run-length fixture (distance
  1, shorter than the eventual match length — proves `copy_match`
  handles overlapping source and destination), a 200,000-byte run
  (spans multiple tokens past `MAX_MATCH_LEN` = 65535), an alternating
  two-pattern fixture (exercises `Token::Rep` and cache reuse), 5000
  bytes of cyclic 0..=255 data, a structured fixture with near-duplicate
  26-byte blocks at non-initial distances (exercises the one-step
  lazy-matching check), and a 1000-byte fixture with zero bytes present;
  every test asserts `replay(parse_greedy(data)) == data` plus (where
  matches are expected) that at least one `Match`/`Rep` token was
  emitted, and that no token's length exceeds `MAX_MATCH_LEN`. `cargo
  fmt`/`clippy --all-targets -- --deny warnings`/`test
  --all-targets`/`test --doc`/`doc --no-deps` all clean (two
  intra-doc-link warnings against private items, `match_len`,
  `MatchFinder::find_best`, `REP_SLOTS`, fixed by dropping the doc
  links, not by suppressing the lint). | No bpb measurement, same
  reason as S2-A2 through S2-A7: no `Method` variant to wire this
  behind yet, and no entropy coder to measure a real bitstream through
  — `progress.jsonl` records this as `kind: "patch"` with null bpb
  deltas. `WINDOW` (1 MiB, `JOURNAL` S1-A3) is exposed as `pub`; a
  future streaming/block API and the entropy models' offset-bucket
  encoding will both need to agree on it. Remaining M1 scope: see
  S2-D2 (now `lz_opt`'s DP price tables, the context-mixing entropy
  models, the range coder, and `Method` wiring).
- S2-A9 | ACCEPTED | Eighth slice of M1, and the second LZ slice: the
  DP-priced optimal parse ported to `src/lz.rs` as `parse_optimal`,
  backed by a new `dp_round` (one DP pass) and `PriceCounts`/`PriceTable`
  (the archive's frequency-table price model). Behavior ported from the
  archive's `lz_opt` (`research/imports/session-1/mothergod.rs`), not the
  code (ADR-0006): a first pass with `parse_greedy` seeds a price table
  (16-context nibble literal histogram, length/offset bucket histograms,
  a scalar rep price), two DP rounds each find the min-price path under
  the current table, and round 0's resulting tokens reseed a sharper
  table for round 1 — the archive's own 2-round structure, not iterated
  to convergence. Below `OPTIMAL_MIN_LEN` (64 bytes) falls back straight
  to `parse_greedy`, matching the archive's `n<64` short-circuit; the
  archive's `carry` reuse (a long match found at one position is one byte
  shorter at the next, same distance, so a match ≥64 bytes doesn't repeat
  a fresh 640-try hash-chain search at every position it spans) is
  ported unchanged. | One deliberate correctness fix over the archive's
  own DP, not a port of its behavior: on a fresh (non-repeat) match, the
  archive's `lz_opt` updates its internal price-simulation rep cache by
  deduplicating the new distance against the existing three slots
  (dropping whichever slot already held it), but the archive's actual
  decoder (`decode`, not `lz_opt`) always shifts blindly — the same rule
  this crate's `replay` already implements via `RepCache::push_front`.
  Porting the dedup rule would let the DP choose a later `Token::Rep`
  slot based on a cache state `replay` never reaches, corrupting
  round-trip exactly when a fresh match's distance happens to coincide
  with an already-cached one (`rust-craft` skill, invariant-mismatch:
  the DP's internal bookkeeping and the actual replay/decode bookkeeping
  must be the same function, or a later token silently references the
  wrong state). Hard rule 1 makes that not a judgment call: `dp_round`'s
  cache updates always match `replay`'s (`RepCache::push_front` on
  `Token::Match`, `RepCache::promote` on `Token::Rep`), so this class of
  bug cannot occur here regardless of input. | 11 new unit tests mirroring
  `parse_greedy`'s suite (empty, single byte, below-`OPTIMAL_MIN_LEN`
  falls back to `parse_greedy` exactly, all-literals, a simple repeat, an
  overlapping run-length fixture, a 200,000-byte run exercising the carry
  path, an alternating rep-cache fixture, cyclic data, a structured
  near-duplicate fixture, zero-byte binary data, dense 3-byte-distance
  repeats exercising the length-3 short-match candidate, and a
  xorshift-based pseudo-random fixture), every one asserting
  `replay(parse_optimal(data)) == data` plus the `MAX_MATCH_LEN` bound;
  `cargo fmt`/`clippy --all-targets -- --deny warnings`/`test
  --all-targets`/`test --doc`/`doc --no-deps` all clean. | No bpb
  measurement, same reason as S2-A2 through S2-A8: not yet wired to a
  `Method` variant, no entropy coder to measure a real bitstream through
  — `progress.jsonl` records this as `kind: "patch"` with null bpb
  deltas. Remaining M1 scope: see S2-D2 (now the context-mixing entropy
  models, the range coder, and `Method` wiring only).
- S2-A10 | ACCEPTED | Ninth slice of M1, and the first coder slice: the
  adaptive range coder ported to a new `src/coder.rs` module
  (`Encoder`/`Decoder`). Behavior ported from the archive's `Enc`/`Dec`
  (`research/imports/session-1/mothergod.rs`), not the code (ADR-0006):
  same 32-bit `[low, high]` interval in `u64` arithmetic, the same
  three renormalization cases (top-half fixed, bottom-half fixed,
  straddling the middle with a carry deferred via a pending-bit
  counter), the same byte-oriented bit packer. Holds no model of its
  own: `Encoder::encode`/`Decoder::decode` take a caller-supplied
  `[cum_low, cum_high)` out of `total` on every call, so the coder is
  usable by any frequency table, adaptive or fixed, once one exists.
  One behavior-preserving deviation: the archive's decoder narrowing
  loop has an empty first branch (`if hi<HALF{}`, meaning "no value
  adjustment needed, just renormalize") — restructured here as a
  `shift: bool` computed once per iteration instead of an
  if/else-if/if/else chain with an empty arm, avoiding the empty-block
  shape while keeping the exact same three cases and the exact same
  bit-for-bit renormalization. | 9 unit tests: empty and single-symbol
  streams, a skewed-frequency fixture that exercises the near-degenerate
  intervals hardest, a full 256-symbol alphabet cycled 2000 times, a
  5000-symbol xorshift32 pseudo-random fixture, raw-bit round-trip
  across six widths from 0 to 32, an interleaved
  adaptively-coded-symbol/fixed-probability-bits fixture (the exact
  shape a length/offset model will need), and a truncated-stream decode
  that asserts no panic rather than a specific output. Every symbol test
  drives the coder through a small order-0 `FreqTable` test fixture (not
  exported; the real adaptive model is S2-D2's remaining scope) so the
  round-trip exercises actual cumulative-frequency updates, not just
  fixed ranges. `cargo fmt`/`clippy --all-targets -- --deny warnings`/
  `test --all-targets`/`test --doc`/`doc --no-deps` all clean (one
  intra-doc-link warning against a private method, `Decoder::next_bit`,
  fixed by dropping the doc link, not by suppressing the lint — same
  class as S2-A8). | No bpb measurement, same reason as S2-A2 through
  S2-A9: nothing yet drives this coder with real cumulative frequencies
  from actual data, so there is still no champion to diff against —
  `progress.jsonl` records this as `kind: "patch"` with null bpb deltas.
  Remaining M1 scope: see S2-D2 (now the context-mixing entropy models
  and `Method` wiring only).
- S2-A11 | ACCEPTED | Tenth slice of M1, and the first entropy-model
  slice: the order-0 adaptive frequency table ported to a new
  `src/model.rs` (`Model`), the type the flag/length/offset stages of
  S2-D2 will each instantiate directly. Behavior ported from the
  archive's `Model` (`research/imports/session-1/mothergod.rs`), not the
  code (ADR-0006): same increment-then-halve update rule (`INC` = 12,
  `LIM` = 65536), same linear cumulative-frequency scan, now driving
  `coder::Encoder`/`Decoder` (S2-A10) with real data-derived ranges
  instead of that module's own test-only `FreqTable` stand-in. `decode`
  never panics on adversarial `Decoder` state: `Decoder::target` is
  mathematically bounded to `[0, total)`, and `total` always equals the
  sum of `freq` by construction, so the cumulative scan always finds a
  symbol before running past the table regardless of what bytes
  produced the decoder's value (`rust-craft` skill,
  panic-discipline). | 8 unit tests: empty and single-symbol streams, a
  skewed-frequency fixture, a full 256-symbol alphabet, a 5000-symbol
  pseudo-random fixture, an explicit rescale-triggering fixture (10,000
  codes over a 2-symbol alphabet crosses `LIM` several times), two
  independent `Model` instances interleaving on one coder stream (the
  flag+length shape S2-D2 still needs), and a truncated-stream decode
  asserting no panic; `cargo fmt`/`clippy --all-targets -- --deny
  warnings`/`test --all-targets`/`test --doc`/`doc --no-deps` all clean
  (one private-intra-doc-link warning against the module's own private
  constants, fixed by dropping the doc links, not by suppressing the
  lint — same class as S2-A8/S2-A10). | No bpb measurement, same reason
  as S2-A2 through S2-A10: not yet wired to a `Method` variant, no
  champion to diff against — `progress.jsonl` records this as `kind:
  "patch"` with null bpb deltas. Remaining M1 scope: see S2-D2 (now the
  six-expert `Lit` literal mixer, wiring the flag/length/offset models
  as `Model` instances, and `Method` wiring only).
- S2-A12 | ACCEPTED | Eleventh slice of M1, and the second entropy-model
  slice: the six-expert context-mixing literal model ported to a new
  `src/literal.rs` (`Literal`, `Context`), the entropy stage for every
  byte an LZ parse (`lz`) leaves as a literal. Behavior ported from the
  archive's `Lit` (`research/imports/session-1/mothergod.rs`), not the
  code (ADR-0006): the same six context banks (two-rate fast/slow order-1
  keyed on the previous byte plus an after-copy bit, order-0, a 12-bit
  order-2 hash, a position/nibble "alignment" hash, and a 12-bit
  alnum-only rolling word hash), the same `(prev-byte nibble, after-copy)`
  key selecting one of 32 mixing-weight vectors, the same fixed-point
  blend (`>>16` after a `u64` per-expert scale factor) feeding the coder,
  and the same exponentiated-gradient weight update (Mahoney 2005) with
  the archive's exact learning rate and clamp. One behavior-preserving
  deviation: the archive recomputes `(b1, b2)` on every token by indexing
  `fd[pos-1]`/`fd[pos-2]` into the shared output buffer; this port
  instead carries a `Context` value forward explicitly
  (`Context::after_literal`/`after_copy`), so an encode pass and a decode
  pass reuse one update rule instead of two independent re-derivations
  that could drift apart (`rust-craft` skill, single-source-of-truth for
  state transitions the two coding directions must agree on bit-for-bit).
  | 13 unit tests: empty input, a single byte, a skewed repeat, the full
  256-value alphabet cycled, ASCII text, a 5000-byte xorshift32
  pseudo-random fixture (crosses every bank's rescale threshold,
  including the fast expert's 6144 ceiling, repeatedly), a fixture
  interleaving literal runs with simulated copy tokens (the shape
  Method-wiring will actually drive this with), four `Context`
  transition unit tests (`after_literal`, `after_copy` at 0/1/2+ bytes),
  a word-hash extend/reset check, and a truncated-stream decode asserting
  no panic; `cargo fmt`/`clippy --all-targets -- --deny warnings`/`test
  --all-targets`/`test --doc`/`doc --no-deps` all clean (one
  private-intra-doc-link warning against `Self::mix`, fixed by dropping
  the doc link, not by suppressing the lint, same class as
  S2-A8/S2-A10/S2-A11). | No bpb measurement, same reason as S2-A2
  through S2-A11: not yet wired to a `Method` variant, no champion to
  diff against; `progress.jsonl` records this as `kind: "patch"` with
  null bpb deltas. **Open question, not resolved here, see S2-D3**: this
  port keeps the archive's `f64` weight-update arithmetic verbatim, which
  `JOURNAL` S1-A5 records as superseded by an integer-only path for
  cross-platform determinism; that refactor postdates the archive (no
  artifact to port from). Carries no live risk yet: nothing in `src/`
  calls this module. Remaining M1 scope: see S2-D2 (now wiring the
  flag/length/offset stages and `Literal` against real LZ tokens, plus
  `Method` wiring). S2-D3 was resolved on 2026-08-23 by ADR-0024; read
  it there, not here.
- S2-D2 | RESOLVED by S2-A17/ADR-0026 and S2-A19/ADR-0028 | Remainder of
  M1 after the S2-A2 through S2-A12 filter, trial-selection, LZ, coder,
  order-0 model, and literal-mixer slices. S2-A17 wired the flag/length/
  offset/rep-slot `model::Model` instances, `literal::Literal`, and
  `coder` against real `lz::parse_optimal` tokens behind a new
  `Method::Lz` variant, `FORMAT_VERSION` bump, and ADR (CLAUDE.md hard
  rule 5; ADR-0026). S2-A19 closed the last remaining piece: wiring
  `filters::select::pick` and trial-encoding against candidate filters.
  Source: `research/imports/session-1/mothergod.rs` (526 lines, golfed,
  port behavior, not code, per ADR-0006).
- S2-D3 | RESOLVED by ADR-0024 | `literal::Literal` (S2-A12) ports the
  archive's exponentiated-gradient mixing-weight update verbatim,
  including `f64::exp()`. `JOURNAL` S1-A5 records "integer-only
  probability path ... retired the cross-platform f64 determinism
  hazard" as accepted architecture, but that refactor is
  transcript-only (postdates `research/imports/session-1/mothergod.rs`,
  per that directory's README "Provenance" note): no artifact exists to
  port the integer version from. `f64::exp()` is not guaranteed
  bit-identical across libm implementations, so an encoder and decoder
  built with different platforms/toolchains could compute different
  mixing weights at the same step and desync, corrupting output: a
  lossless violation (hard rule 1) if this ever backs a real frame.
  Mechanism recorded here per `research/imports/session-1/README.md`'s
  "where archive and journal disagree, say so" instruction, rather than
  silently picking a side. **Resolution (ADR-0024, 2026-08-23):** the
  hazard is the libm call, not the float type. IEEE-754 `+ - * /` are
  correctly rounded and reproducible; transcendentals are not. So the
  decode path may use basic float operations and may not call a
  transcendental, `exp()` at `literal.rs:293` is the only decode-path
  violation in the crate, and the fix is a vendored `exp` built from
  basic operations, enforced crate-wide by
  `clippy.toml`'s `disallowed-methods`. Encoder-only `log2` at
  `filters.rs:773`/`807` and `lz.rs:520` stays, under `#[allow]` with a
  written reason. The full integer mixer is no longer a prerequisite for
  S2-D2; it is an M5 speed lead, because S1-A5's other claim (1.5-4x,
  autovectorizing) is unmeasured here. Acceptance for the replacement is
  exact round-trip plus bits/byte within 1% of the `f64` mixer on a
  named corpus, not bit-identity with the archive: quantizing the update
  changes predictions by construction. Implementation is issue #161, and
  it carries its own experiment record.
- S2-D1 | DEBT | Remainder of S1-D2 after the S2-A1 generators slice:
  Silesia + Canterbury fetch-and-cache (`bench/corpus.toml`, pinned
  URL+SHA-256), the structured generator classes (jsonl/log, json,
  base64-wrapped, audio, image, sqlite-like, x86 binary — specs in
  `corpus.py`), the three-tier train/sealed/finals split plumbing, regret
  scoring, the CI baseline gate, and progress-graph rendering. Ideal-cost
  accounting mode (M2) additionally needs real model code (M1) to hang off
  of. Structured generator classes done as of S2-A24 (all seven ported,
  S2-A14 through S2-A24); fetch-and-cache done as of S2-A26; decompression
  done as of S2-A28; split plumbing's rotating-window piece done as of
  S2-A29; the sealed-validation split's seed derivation done as of
  S2-A32; its dataset-kind separation done as of S2-A33; regret scoring
  done as of S2-A34; progress-graph rendering (of `bench/baseline.json`,
  the only real numbers available) done as of S2-A36; the gzip/zstd/xz
  reference column and real numbers on one held-out final (Canterbury)
  done as of S2-A37; the scheduled `--features corpus-fetch` workflow
  done as of S2-A45; the CI baseline gate wired as the required `ratio`
  check in `ci.yml` (issue #284, ROADMAP M2's gate box checked).
  Nothing remains: real Silesia numbers shipped as S2-A54 (throughput
  answered by parallelizing the per-file measurements), the scheduling
  S2-A54 called unwired runs as `bench-report.yml`'s weekly cron and on a
  pin merge (c68111f), and ideal-cost accounting is in ROADMAP M2's done
  paragraph.
- S2-A13 | ACCEPTED | ROADMAP M2's adversarial decode seed corpus + suite
  (`docs/TESTING.md` layer 2), independent of S2-D1's remaining
  fetch/generator scope: a new `tests/adversarial/` directory of 13 tiny
  fixtures built to be invalid by construction (empty input, truncation
  at every header-boundary byte offset from 0 to 5, wrong magic, a
  single-byte-flipped magic, a future `FORMAT_VERSION`, an unknown
  method with and without a trailing payload, and two all-`0x00`/all-
  `0xFF` blocks plus a fixed non-matching-magic blob standing in for
  arbitrary noise) and `tests/adversarial.rs`, which reads every file in
  that directory and asserts `decompress` returns `Err`, never a panic
  (CLAUDE.md hard rule 2). Runs on every PR via `cargo test
  --all-targets`, not scheduled: this is layer 2, distinct from the
  scheduled cargo-fuzz layer 3 (M4, issue #53) it will eventually feed —
  a fuzz-found crasher promotes into this same directory as a regression
  seed once fuzzing exists. | 13/13 fixtures assert `Err` (verified each
  by hand against `decompress`'s header-parsing order: length check,
  then magic, then version, then method); `cargo
  fmt`/`clippy --all-targets -- --deny warnings`/`test --all-targets`/
  `test --doc`/`doc --no-deps` all clean. | No bpb measurement: this is
  a decoder-safety suite, not a ratio experiment; `progress.jsonl`
  records this as `kind: "patch"` with null bpb deltas. Remaining M2
  scope: S2-D1 (corpus fetch/generators), ideal-cost accounting mode,
  the CI benchmark regression gate, and progress-graph rendering.
- S2-A14 | ACCEPTED | First structured-generator slice of M2's remaining
  benchmark-harness debt (S2-D1): synthetic web-server access log lines
  (`research/corpus/POLICY.md`'s "jsonl/log records" class) ported to
  `bench/src/lib.rs` as `access_log`, mirroring `entropy_ladder`/
  `markov_h8_2_trap`'s structure. Behavior ported from the founding
  session's `corpus.py` (`c['log']`, `git show
  1a3b1c8:research/imports/session-1/corpus.py`), not the code
  (ADR-0006): an 80-address IP pool, a fixed six-path request set, and a
  status code skewed toward 200 (three of five draws) via the same
  `Rng` (`SplitMix64`) already in this module, plus a new `next_index`
  helper for uniform slice indexing. One behavior-preserving deviation:
  the archive emits a fixed 1400-line log then truncates to `N` bytes;
  this port generates lines until `len` bytes are reached then truncates,
  so it produces exactly `len` bytes for any requested length instead of
  only for the one size the archive's fixed line count happened to cover.
  | 6 unit tests: exact-length output across five requested lengths
  (including a length shorter than one line), determinism, seed
  independence, a structural check that most output lines contain `GET`
  and `HTTP/1.1`, a check that a large sample's distinct leading IP
  octets stay within the 80-address pool (unlike iid random data), and
  empty input; wired into the existing frame-format round-trip test.
  `cargo fmt`/`clippy --all-targets -- --deny warnings`/`test
  --all-targets`/`test --doc`/`doc --no-deps` (`RUSTDOCFLAGS=--deny
  warnings`) all clean. | No bpb measurement: this is corpus-generation
  infra, not an experiment against a champion — `progress.jsonl` records
  this as `kind: "patch"` with null bpb deltas, same as S2-A1 through
  S2-A13. Remaining S2-D1 scope: Silesia + Canterbury fetch-and-cache,
  the six remaining structured generator classes (json, base64-wrapped,
  audio, image, sqlite-like, x86 binary), the three-tier train/sealed/
  finals split plumbing, regret scoring, the CI baseline gate, and
  progress-graph rendering.
- S2-A15 | ACCEPTED | Second structured-generator slice of M2's remaining
  benchmark-harness debt (S2-D1): a synthetic JSON API response
  (`research/corpus/POLICY.md`'s "json" class) ported to `bench/src/lib.rs`
  as `json_records`, mirroring `access_log`'s structure. Behavior ported
  from the founding session's `corpus.py` (`c['json']`, `git show
  1a3b1c8:research/imports/session-1/corpus.py`), not the code
  (ADR-0006): a `{"status": "ok", "results": [...]}` envelope around
  `user_id`/`name`/`email`/`active`/`score` records, `active` true 80% of
  the time, `score` gaussian (mean 50, stddev 15). The archive draws its
  gaussian from Python's `random.gauss`; this port adds a `standard_normal`
  helper (Box-Muller transform over the existing `Rng`'s `next_unit`) since
  the crate has no gaussian sampler yet and takes no new dependency
  (ADR-0002). One behavior-preserving deviation, the same shape as
  S2-A14's: the archive fixes the response at 500 records then truncates
  to `N` bytes; this port generates records until `len` bytes are reached
  then truncates, so it produces exactly `len` bytes for any requested
  length instead of only for the one size the archive's fixed record count
  happened to cover — truncation is not repaired to valid JSON, matching
  the archive's own raw-truncation behavior. | 5 unit tests: exact-length
  output across five requested lengths, determinism, seed independence, a
  structural check that the output starts with the response envelope and
  contains many `"user_id"` records, and an `active`-field true-fraction
  check (70-90% band, integer arithmetic to avoid a precision-loss cast)
  confirming the 80% skew; wired into the existing frame-format round-trip
  test. `cargo fmt`/`clippy --all-targets -- --deny warnings`/`test
  --all-targets`/`test --doc`/`doc --no-deps` (`RUSTDOCFLAGS=--deny
  warnings`) all clean. | No bpb measurement: this is corpus-generation
  infra, not an experiment against a champion — `progress.jsonl` records
  this as `kind: "patch"` with null bpb deltas, same as S2-A1 through
  S2-A14. Remaining S2-D1 scope: Silesia + Canterbury fetch-and-cache, the
  five remaining structured generator classes (base64-wrapped, audio,
  image, sqlite-like, x86 binary), the three-tier train/sealed/finals
  split plumbing, regret scoring, the CI baseline gate, and progress-graph
  rendering.
- S2-A16 | ACCEPTED | ADR-0024's implementable task (issue #161), and the
  resolution of S2-D3: `literal::Literal`'s exponentiated-gradient
  mixing-weight update called `gradient.exp()` (libm, not guaranteed
  bit-identical across platforms) on both the encode and decode path.
  Replaced with a crate-local `exp` (`src/literal.rs`), built from
  IEEE-754 basic operations only: classic range reduction (`x = k*ln2 +
  r`, `|r| <= ln2/2`) into a degree-7 Taylor polynomial for `e^r`
  (accurate to `~2.5e-8` there), times `2^k` computed by exact repeated
  doubling (a local `pow2`, never a `powi` call). The argument is
  clamped to `[-30, 30]` first: `update`'s caller always clamps the
  *result* (`weight * exp(gradient)`) into `[MIN_WEIGHT, MAX_WEIGHT]`, a
  span of `1e8`, and `exp(20)` already exceeds that ratio, so the clamp
  changes no caller-visible outcome, only bounds `exp`'s own domain to
  where the polynomial needs to be accurate. `update` now takes the
  `exp` function as a parameter (`fn(f64) -> f64`) instead of calling
  `f64::exp` inline, so the test suite can pass `f64::exp` back in as an
  independent reference without duplicating the rest of the method
  (`rust-craft` skill: one function computes the mixer, encode/decode/
  test all drive the same code path, only the transcendental call
  varies). `clippy.toml` (new, workspace root) enforces the ADR crate-
  wide via `disallowed-methods` on the full `f32`/`f64` transcendental
  family; the three pre-existing encoder-only `log2` sites
  (`filters.rs` x2, `lz.rs` x1 — DP pricing and filter-selection
  entropy, ADR-0024 decision 3) carry a justified
  `#[allow(clippy::disallowed_methods)]` each. `bench/` gets its own
  `clippy.toml` overriding the list back to empty: its corpus generators
  (Box-Muller gaussian, entropy-proxy scoring) never touch a bitstream,
  so the decode-path rule does not apply and forcing `#[allow]` onto
  them would misattribute it. | Acceptance per ADR-0024: exact round-
  trip (existing suite, unchanged, still green — `update`'s signature
  changed but not its behavior on the production path) plus bits/byte
  within 1% of the kept `f64::exp` reference on a named corpus. Measured
  on `research/imports/session-1/mothergod.rs` (25,524 bytes, real
  structured Rust source, the founding archive): 10,381 bytes encoded
  through `Literal` either way — bit-identical output, 0% relative
  difference, far inside the 1% budget. `cargo fmt`/`clippy --all-
  targets -- --deny warnings`/`test --all-targets`/`test --doc`/`doc
  --no-deps` (`RUSTDOCFLAGS=--deny warnings`) all clean (intra-doc
  links to the new private `exp`/`pow2` dropped to plain code spans,
  same class as S2-A8/S2-A10/S2-A11/S2-A12, not suppressed). | No
  champion to diff against yet (same as every S2-A* slice since S2-A2):
  `progress.jsonl` records this with `kind: "patch"` and null bpb
  deltas despite the real accuracy measurement above, because that
  measurement is against a reference *within this change*, not a
  before/after ratio delta on a wired codec. S2-D2's remaining scope
  (wiring `select::pick`, `lz::parse_optimal`, `model::Model`,
  `literal::Literal`, and `coder` behind a new `Method` variant,
  `FORMAT_VERSION` bump + ADR) is no longer blocked by anything in
  S2-D3/ADR-0024; it is the next M1 slice and the first one that can
  produce a real bpb number.
- S2-A17 | ACCEPTED | ADR-0026, and S2-D2's entropy-coding wiring (filter
  selection stays remaining scope, see below): a new `src/codec.rs` wires
  `lz::parse_optimal`, the flag/length/offset/rep-slot `model::Model`
  instances, `literal::Literal`, and `coder` together as `Method::Lz`
  (`FORMAT_VERSION` 0 → 1). Ported from the archive's `encode_body`/
  `decode`, not the code (ADR-0006). `compress` now tries `Method::Lz`
  and falls back to `Method::Stored` per the Stored-floor invariant
  (`docs/format/SPEC.md`). Decode bounds allocation and loop iterations to
  the payload's own declared output length (never preallocated from it),
  and rejects a corrupt match/rep distance or a declared-length mismatch
  as `Error::Corrupt` rather than panicking (`rust-craft` skill,
  allocation- and panic-discipline) — the first code in this crate to
  face an attacker-controlled length or distance field, since `decompress`
  had only ever handled `Method::Stored` before this. | 12 new `codec`
  unit tests (round-trip across empty/single-byte/cyclic/pseudo-random/
  binary-with-zeros/a real 25,524-byte source file, plus three
  adversarial-decode cases: truncated header, a declared-length lie with
  zero tokens, and a match distance reaching before output start), 3 new
  `tests/adversarial/` seed fixtures, 3 new `lib.rs`-level tests
  (Method::Lz selection, Stored fallback for tiny and incompressible
  input); `cargo fmt`/`clippy --all-targets -- --deny
  warnings`/`test --all-targets`/`test --doc`/`doc --no-deps` all clean.
  Measured on `research/imports/session-1/mothergod.rs` (25,524 bytes,
  the same named corpus ADR-0024's accuracy test uses — not the pinned
  Silesia/Canterbury sealed set, which doesn't exist yet, S2-D1):
  **2.318 bits/byte** (7,395-byte frame), against `gzip -9`'s 2.392
  bits/byte (7,629 bytes) on the same file — a real bitstream beating a
  real baseline on one file, not yet the aggregate RATIO claim the
  scorecard wants. | Two things explicitly deferred, not forgotten:
  (1) filter selection (`filters::select::pick`, trial-encoding against
  candidate filters) stays unwired; `Method::Lz` always runs on raw
  input; S2-D2 keeps this as its remaining scope. (2) `lz::parse_optimal`
  had no non-test caller before this change (ADR-0024 verified this
  explicitly), and wiring it live surfaced a real cost hazard the module's
  own tests already warned about: `dp_round`'s rep-candidate pricing scans
  `match_len` at every position, and on a single-byte run past
  `MAX_MATCH_LEN` (65535) that scan cost compounds across positions. A
  4000-byte same-byte run encodes in milliseconds; a 200,000-byte one hung
  past 60 seconds during this PR's own development and was cut from the
  test suite rather than shipped as a slow test. This is a real encode-side
  performance concern on an unremarkable input shape (a long run of one
  repeated byte — sparse files, zero-padding), now reachable from
  `compress`'s public API for the first time. Filed as issue #179 rather
  than fixed here: the fix belongs in `lz.rs`'s DP, is
  independent of this PR's wiring concern, and risks the correctness of
  already-tested code under time pressure if bolted on. SPEED is "tracked,
  not yet optimized" until M5 per the ROADMAP scorecard, and this doesn't
  touch decode or correctness, so it does not block this slice — it does
  block shipping `compress()` as trustworthy on arbitrary real-world input
  without a fix, which is why it is a `bug`, not a `LEAD`.
  (3) Review caught a decode-side amplification bomb the fixed-token-count
  argument above didn't cover: a 14-byte payload with `declared_len ==
  token_count` (both large, no real coded bytes behind them) decodes
  successfully, since `ensure_room` never fires when the two fields agree
  with each other regardless of what the actual payload bytes support —
  2,000,000 bytes in 2.35s measured, `u32::MAX` extrapolated to roughly 84
  minutes and ~4 GiB, from the same 14 bytes. A ratio check against the
  payload's own byte count can't fix this: measured directly, this
  format's adaptive models saturate fast enough that a legitimate 60,000-
  byte same-byte input already reaches a ~3,158:1 ratio at a 19-byte
  frame, so a real maximal-ratio frame and a forged header are
  indistinguishable by size alone. Fixed with `codec::MAX_DECODED_LEN`
  (256 MiB), an explicit ceiling on the declared length checked before any
  decode work — `rust-craft`'s allocation-discipline reference's "against
  a configured ceiling" bound, chosen over "against remaining input"
  because the latter doesn't hold here. Provisional pending `ROADMAP.md`
  M4's streaming/block API.
- S2-A18 | ACCEPTED | Issue #179: `lz::parse_optimal` hung on long runs of
  a single repeated byte (200,000 bytes, over 60 seconds, killed).
  Mechanism: `dp_round::relax_rep_candidates` calls `match_len` — a
  linear scan capped at `MAX_MATCH_LEN` (65535) — once per rep-cache
  slot at *every* position, with no carry-reuse equivalent to
  `next_match_candidate`'s (which already skips a fresh hash-chain walk
  when a long match found at the previous position is still valid one
  byte shorter here). `parse_greedy` never hits this because it jumps
  ahead by a whole token's length; `dp_round` must visit every position
  to consider every possible token start, so on a run past
  `MAX_MATCH_LEN` the per-position scan cost stayed near the cap at
  every position: `O(run_length × MAX_MATCH_LEN)`. Fix: `rep_match_len`
  (`src/lz.rs`), a per-distance carry mirroring `next_match_candidate`'s
  — `match_len(data, i, d) == len` implies `match_len(data, i + 1, d) >=
  len - 1` (the same run of matched byte-equalities, shifted by one
  index), so once a scan finds a run at or past `CARRY_MIN_LEN` a later
  position on the same distance decrements instead of re-scanning. Two
  bugs surfaced and were fixed while building this: (1) a first version
  keyed the carry by rep-cache *slot index*; `RepCache::promote`/
  `push_front` reorder slots on ties, which are common once a run
  passes `MAX_MATCH_LEN` and every slot's scan caps at the same length,
  so a slot-index-keyed carry went stale on every reorder and
  reproduced the same quadratic cost one level up (confirmed by
  instrumenting `match_len` call/step counts: fresh full-length scans
  jumped from ~3 to ~10,600 out of ~117,000 total calls between
  100,000- and 50,000-byte runs). Fixed by searching every carry entry
  for a matching *distance* instead of a matching array position. (2)
  that distance-keyed version then let a carry entry go stale in a
  different way: a distance can drop out of every rep slot for a
  stretch of positions and later reappear (e.g. a match's distance
  cycling back into the cache), and reusing its old length without
  accounting for the elapsed positions overestimates the true match
  length — caught by a debug-mode `attempt to subtract with overflow`
  panic during manual timing verification, then by an index-out-of-
  bounds panic in `dp_round` once the panic itself was fixed blind.
  Fixed by storing the position each entry was last measured at and
  computing `len.saturating_sub(i - measured_at)` at lookup time, a
  lower bound valid for any elapsed gap by induction, not just a
  single step. | Verified by execution, not just the round-trip suite:
  a 200,000-byte single-repeated-byte input (matching the issue's own
  repro) now completes in under 1s in an unoptimized debug build,
  versus over 60s before: `lz::tests::
  optimal_roundtrip_long_run_of_one_repeated_byte_stays_linear` pins
  this with a 15s wall-clock regression bound (generous margin over a
  slower CI runner) alongside the existing round-trip assertion.
  Scaling checked directly, not assumed: 50k/100k/200k/400k/800k-byte
  same-byte runs measured at ~0.14s/0.36s/0.93s/2.0s/4.3s, consistent
  with linear, not quadratic, growth (the unfixed code could not
  complete even the smaller sizes in this suite within a 30s timeout).
  Also checked non-uniform inputs (a period-137 byte pattern, a cyclic
  0..=255 sequence) for the same class of hang; both complete, though
  the period-137 case is still slow (~5.8s for 300,000 bytes) from a
  separate, pre-existing mechanism (`next_match_candidate`'s own
  hash-chain search, `MAX_CHAIN_TRIES_OPTIMAL` candidates each costing
  a full `match_len` scan on a refresh) that this fix does not touch —
  out of scope for issue #179, which named the rep-candidate scan
  specifically; worth its own lead if it matters in practice. `cargo
  fmt --check`, `clippy --all-targets -- --deny warnings`, `test
  --all-targets`, `test --doc`, `RUSTDOCFLAGS=--deny warnings cargo doc
  --no-deps` all clean. | S2-A17 landed on `main` while this fix was in
  progress: `lz::parse_optimal` is no longer test-only, `Method::Lz`
  (`compress`'s public path) calls it on every input, so the hang this
  entry fixes was reachable from the crate's real API, not a dormant
  cost in unwired code. Still no bpb delta here: this changes encode-
  side cost and robustness, not the bits a fixed input encodes to.
- S2-A19 | ACCEPTED | ADR-0028, S2-D2's remaining scope, in full: wires
  `filters::select::pick`'s trial selection into `Method::Lz`.
  `codec::encode` now trials every candidate `pick` shortlists (identity,
  delta, BCJ, transpose), running each through the same LZ +
  context-mixing pipeline S2-A17 wired, and keeps whichever candidate's
  encoded body is smallest. The winner is a 2-byte selector
  (`[kind, param]`, `filters::select::Candidate::to_header_bytes`)
  prefixed onto the payload, an explicit tag rather than the archive's
  packed single-byte scheme (`0..=96`=delta stride, `97`=BCJ,
  `100..=113`=transpose column index): the archive's packing needs a
  private lookup table (`TRANSPOSE_COLUMNS`) shared between the module
  that picks candidates and the module that (de)serializes them, and this
  port keeps that mapping in exactly one place instead. `FORMAT_VERSION`
  1 → 2 (CLAUDE.md hard rule 5): a version-1 `Method::Lz` payload used the
  layout without the filter prefix, so `codec::LZ_MIN_VERSION` makes
  `decompress` reject that version/method combination as
  `Error::UnsupportedVersion` explicitly, rather than relying on
  `codec::decode`'s adversarial-input defenses to fail safely on the
  misread by coincidence. All four filters preserve length, so the
  existing declared-output-length field needs no format change — it
  already means "length of the filtered bytes," and the filter is
  reversed only after that length is confirmed. | 4 new `filters.rs`
  tests (`Candidate` header-byte round trip across every kind, reject
  unknown kind, reject zero param on a parameterized kind, reject nonzero
  param on a parameterless kind), 3 new `codec.rs` tests (a synthetic
  columnar-drift round trip that asserts a non-identity filter was
  actually selected and correctly reversed — not just plumbed through
  unused; an unknown-filter-selector decode rejection; a version-gating
  regression at the `lib.rs` public-API level), 3 existing `codec.rs`
  hand-crafted-payload tests updated for the 2-byte prefix, 4 existing
  `tests/adversarial/lz-*` seed fixtures regenerated under the new
  layout (kept exercising `codec::decode`'s own bomb/mismatch/truncation
  handling — without regenerating them they would have started passing
  for the wrong reason, short-circuited by the new version gate instead
  of the hazard checks they were built to test) plus one new fixture for
  the unrecognized-filter-selector case; `cargo fmt`/`clippy --all-targets
  -- --deny warnings`/`test --all-targets`/`test --doc`/`doc --no-deps`
  all clean. | Measured on `research/imports/session-1/mothergod.rs`
  (25,524 bytes, same named corpus as S2-A17): **2.3184 bits/byte**
  (7,397-byte frame), `Candidate::Identity` selected — unchanged from
  S2-A17's 2.318 within rounding. Expected, not a bug: this file is
  structured Rust source text, and S1-R1 already found delta loses on
  text (numeric differences of letters are more scattered than the
  letters themselves); transpose needs fixed-width records this file
  doesn't have. A real ratio win from this slice needs a corpus with
  that shape — `bench/`'s structured generators or the eventual
  Silesia/Canterbury fetch (S2-D1), not this file. The wiring itself is
  proven correct independent of this corpus's null result, by the
  synthetic columnar-drift round-trip test above.
- S2-A20 | ACCEPTED | Third structured-generator slice of M2's remaining
  benchmark-harness debt (S2-D1): a base64-wrapped text payload
  (`research/corpus/POLICY.md`'s "base64-wrapped payloads" class) ported
  to `bench/src/lib.rs` as `base64_wrapped`, mirroring `access_log`/
  `json_records`'s structure. Behavior ported from the founding session's
  `corpus.py` (`c['b64-text']`, `git show
  1a3b1c8:research/imports/session-1/corpus.py`), not the code
  (ADR-0006): base64-encode a text-like payload and truncate to length.
  The archive draws its text from `/usr/share/doc/*/copyright` on the
  host filesystem, neither deterministic nor available in every
  environment; this port substitutes `json_records`, this module's own
  synthetic text source, keeping the same "compressible source pushed
  through base64's 6-bit encoding" shape. The archive's second variant,
  `b64-random` (base64 of `os.urandom`), is not ported: `entropy_ladder`
  already covers a maximum-entropy source, and wrapping it in base64
  changes only the alphabet, not the coverage. New standalone
  `base64_encode` helper (standard RFC 4648 alphabet, `=` padding): a
  second, from-scratch copy of the table `src/filters.rs`'s
  `base64_unwrap` filter also carries, kept separate rather than reused
  because `bench` never reaches into `src/` internals for corpus
  generation (every generator here is self-contained) and the alphabet
  is a fixed public standard, not project logic, so the duplication
  carries no drift risk. | 5 new unit tests: an RFC 4648 test-vector
  check on `base64_encode` itself, exact-length output across five
  requested lengths, determinism, seed independence, and an
  alphabet-membership check (every output byte is base64-alphabet or
  `=`); wired into the existing frame-format round-trip test. `cargo
  fmt`/`clippy --all-targets -- --deny warnings`/`test --all-targets`/
  `test --doc`/`doc --no-deps` (`RUSTDOCFLAGS=--deny warnings`) all
  clean. | No bpb measurement: this is corpus-generation infra, not an
  experiment against a champion — `progress.jsonl` records this as
  `kind: "patch"` with null bpb deltas, same as S2-A1 through S2-A15.
  Remaining S2-D1 scope: Silesia + Canterbury fetch-and-cache, the four
  remaining structured generator classes (audio, image, sqlite-like, x86
  binary), the three-tier train/sealed/finals split plumbing, regret
  scoring, the CI baseline gate, and progress-graph rendering. This
  entry's S2 number was renumbered from S2-A19 to S2-A20 (and
  `progress.jsonl`'s from it60 to it61) after PR #194 landed S2-A19/it60
  first, the same collision-and-renumber this journal already records for
  S2-A17/S2-A18.
- S2-A21 | ACCEPTED | Fourth structured-generator slice of M2's remaining
  benchmark-harness debt (S2-D1): interleaved 16-bit audio samples
  (`research/corpus/POLICY.md`'s "audio" class) ported to `bench/src/lib.rs`
  as `interleaved_audio16`, mirroring `access_log`/`json_records`/
  `base64_wrapped`'s structure. Behavior ported from the founding session's
  `corpus.py` (`c['audio16']`, `git show
  1a3b1c8:research/imports/session-1/corpus.py`), not the code (ADR-0006):
  each sample sums a slow sine (amplitude 2500, period 37 samples), a fast
  sine (amplitude 1500, period 11 samples), and gaussian noise (stddev
  200), truncated toward zero and kept to the low 16 bits. Python's
  `int(...)` truncates a float toward zero exactly like `as i64` does, and
  its `& 0xffff` on a (possibly negative) arbitrary-precision int keeps the
  low 16 bits in two's complement, exactly what `as u16` produces from that
  `i64` — both cast steps carry a `#[allow]` with that reasoning rather
  than a `try_from`, since the wraparound is intentional, not an error
  case. One behavior-preserving deviation, the same shape as `access_log`'s:
  the archive fixes the sample count at `N / 2` then emits exactly that
  many bytes (so an odd `N` silently loses its last requested byte); this
  port generates samples until `len` bytes are reached then truncates, so
  it produces exactly `len` bytes for any requested length. `sin`/`cos` are
  disallowed crate-wide by ADR-0024's `clippy.toml` (decode-path
  cross-platform determinism), but `bench/`'s own `clippy.toml` already
  overrides that back to empty (S2-A16) since corpus generation never
  touches a bitstream. | 4 new unit tests: exact-length output across six
  requested lengths including odd ones, determinism, seed independence, and
  a structural check that consecutive 16-bit samples (little-endian) mostly
  differ by far less than the full range, unlike iid data; wired into the
  existing frame-format round-trip test. `cargo fmt`/`clippy --all-targets
  -- --deny warnings`/`test --all-targets`/`test --doc`/`doc --no-deps`
  (`RUSTDOCFLAGS=--deny warnings`) all clean. | No bpb measurement: this is
  corpus-generation infra, not an experiment against a champion —
  `progress.jsonl` records this as `kind: "patch"` with null bpb deltas,
  same as S2-A1 through S2-A20. Remaining S2-D1 scope: Silesia + Canterbury
  fetch-and-cache, the three remaining structured generator classes (image,
  sqlite-like, x86 binary), the three-tier train/sealed/finals split
  plumbing, regret scoring, the CI baseline gate, and progress-graph
  rendering.
- S2-A22 | ACCEPTED | Fifth structured-generator slice of M2's remaining
  benchmark-harness debt (S2-D1): a synthetic grayscale gradient image
  (`research/corpus/POLICY.md`'s "gradient image" class) ported to
  `bench/src/lib.rs` as `gradient_image`, mirroring `interleaved_audio16`'s
  structure. Behavior ported from the founding session's `corpus.py`
  (`c['image']`, `git show 1a3b1c8:research/imports/session-1/corpus.py`),
  not the code (ADR-0006): row-major pixels over 200-pixel-wide rows, each
  the sum of a baseline (90), a horizontal sine (amplitude 70, period 31
  pixels), a vertical sine (amplitude 50, period 23 rows), and gaussian
  noise (stddev 8), truncated toward zero and kept to the low byte.
  Python's `int(...)` truncates a float toward zero exactly like `as i32`
  does, and its `& 0xff` on a (possibly negative) arbitrary-precision int
  keeps the low byte in two's complement, exactly what `as u8` produces
  from that `i32`. One behavior-preserving deviation, the same shape as
  `interleaved_audio16`'s: the archive fixes the row count at `N / 200 + 1`
  then truncates the flattened result to `N` bytes; this port generates
  pixels until `len` bytes are reached then stops, so it produces exactly
  `len` bytes for any requested length. | 4 new unit tests: exact-length
  output across six requested lengths, determinism, seed independence, and
  a structural check that consecutive pixels within a row mostly differ by
  far less than the full byte range, unlike iid data; wired into the
  existing frame-format round-trip test. `cargo fmt`/`clippy --all-targets
  -- --deny warnings`/`test --all-targets`/`test --doc`/`doc --no-deps`
  (`RUSTDOCFLAGS=--deny warnings`) all clean. | No bpb measurement: this is
  corpus-generation infra, not an experiment against a champion —
  `progress.jsonl` records this as `kind: "patch"` with null bpb deltas,
  same as S2-A1 through S2-A21. Remaining S2-D1 scope: Silesia + Canterbury
  fetch-and-cache, the two remaining structured generator classes
  (sqlite-like, x86 binary), the three-tier train/sealed/finals split
  plumbing, regret scoring, the CI baseline gate, and progress-graph
  rendering.
- S2-A23 | ACCEPTED | Sixth structured-generator slice of M2's remaining
  benchmark-harness debt (S2-D1): fixed-width binary rows over a
  timestamp/category/measurement schema (`research/corpus/POLICY.md`'s
  "sqlite-like records" class) ported to `bench/src/lib.rs` as
  `sqlite_like_records`. Behavior ported from the founding session's
  `corpus.py` (`c['sqlite']`, `git show
  1a3b1c8:research/imports/session-1/corpus.py`), not the code (ADR-0006):
  the archive opened a real `sqlite3` connection, created `table
  m(ts int, s text, v real)`, and inserted rows of a linearly increasing
  timestamp (`1700000000 + i*60`), a category drawn from `{temp, hum,
  pres}`, and a gaussian measurement (mean 20, stddev 3), then read the
  resulting file's raw bytes. Unlike the audio/image classes, there is no
  formula to port for the byte layout itself: the archive's on-disk bytes
  were whatever the installed `sqlite3` library's page format, freelist
  state, and per-value varint serial-type encoding happened to produce, not
  a design choice recorded anywhere, and reproducing them exactly would
  mean re-implementing SQLite's storage engine — out of scope for a
  zero-dependency corpus generator (ADR-0002) and not what "sqlite-like"
  asks for. This port instead captures the schema's shape directly: each
  row is a fixed 20-byte little-endian record (8-byte timestamp, 4-byte
  null-padded category, 8-byte measurement), which exercises the same
  repeated-structure/mixed-type compression opportunity the class exists
  to probe. | 5 new unit tests: exact-length output across six requested
  lengths including odd ones, determinism, seed independence, a check that
  every full row's category field is one of the three fixed values, and a
  check that timestamps strictly increase row over row; wired into the
  existing frame-format round-trip test. `cargo fmt`/`clippy --all-targets
  -- --deny warnings`/`test --all-targets`/`test --doc`/`doc --no-deps`
  (`RUSTDOCFLAGS=--deny warnings`) all clean. | No bpb measurement: this is
  corpus-generation infra, not an experiment against a champion —
  `progress.jsonl` records this as `kind: "patch"` with null bpb deltas,
  same as S2-A1 through S2-A22. Remaining S2-D1 scope: Silesia + Canterbury
  fetch-and-cache, the one remaining structured generator class (x86
  binary), the three-tier train/sealed/finals split plumbing, regret
  scoring, the CI baseline gate, and progress-graph rendering.
- S2-A24 | ACCEPTED | Seventh and final structured-generator slice of M2's
  remaining benchmark-harness debt (S2-D1): a synthetic x86-64 instruction
  stream dense with `call`/`jmp rel32` opcodes
  (`research/corpus/POLICY.md`'s "x86-dense binaries" class) ported to
  `bench/src/lib.rs` as `x86_dense_code`. Behavior ported from the founding
  session's `corpus.py` (`c['elf']`, `git show
  1a3b1c8:research/imports/session-1/corpus.py`), not the code (ADR-0006):
  the archive read 40,000 bytes from an offset into the host's installed
  `libc.so.6`, which is neither deterministic (varies by libc build) nor
  available in every environment (nothing to read on a host without one).
  Same deviation shape as S2-A23's `sqlite_like_records`: rather than real
  machine code, the port captures the structural property the class exists
  to probe — `src/filters.rs`'s `bcj` doc comment notes call targets
  cluster on a small set of functions, which as relative offsets encode
  differently per occurrence but as absolute addresses collide, which is
  what a downstream model actually matches. `x86_dense_code` emits a stream
  of short filler instructions (prologue/epilogue, register moves,
  arithmetic, short conditional jumps, 15-entry pool) with a 25% per-step
  chance of a `call`/`jmp rel32` targeting one of 48 synthetic function
  starts spaced 64 bytes apart instead — deliberately denser in call/jmp
  opcodes than real compiled code, since the class exists to stress the
  `bcj` filter (S2-A4) rather than to resemble a realistic binary. | 5 new
  unit tests: exact-length output across seven requested lengths including
  ones shorter than one instruction, determinism, seed independence, a
  floor check that call/jmp opcodes are >5% of bytes (real code is far
  sparser; this is a "dense" corpus by design), and a direct round trip
  through `filters::bcj::encode`/`decode` (independent of the frame-format
  round trip every generator gets); wired into the existing frame-format
  round-trip test. `cargo fmt`/`clippy --all-targets -- --deny
  warnings`/`test --all-targets`/`test --doc`/`doc --no-deps`
  (`RUSTDOCFLAGS=--deny warnings`) all clean. | No bpb measurement, same
  reason as S2-A1 through S2-A23: corpus-generation infra, not an
  experiment against a champion — `progress.jsonl` records this as `kind:
  "patch"` with null bpb deltas. S2-D1's structured-generator list is now
  complete (jsonl/log, json, base64-wrapped, audio, image, sqlite-like,
  x86-dense — all seven classes ported); remaining S2-D1 scope: Silesia +
  Canterbury fetch-and-cache, the three-tier train/sealed/finals split
  plumbing, regret scoring, the CI baseline gate, and progress-graph
  rendering.
- S2-A25 | ACCEPTED | ROADMAP M4's first slice (issue #53, journal lead
  S1-P7): a `fuzz/` crate (`cargo-fuzz`, dev-only tooling, ADR-0006
  compliant) with two targets against the real codec, not the archive.
  `decode_arbitrary` feeds arbitrary bytes to `mothergod::decompress` —
  hard rule 2 ("the decoder never panics, never overallocates unbounded,
  on ANY input") as an executable, exercising both `Method::Stored` and
  `Method::Lz` now that S2-D2 wired the latter. `roundtrip` asserts
  `decompress(compress(x)) == x` for arbitrary `x` — hard rule 1 as an
  executable. `cargo-fuzz`'s libFuzzer engine needs sanitizer-coverage
  compiler passes (`-Zsanitizer`, `-Cpasses=sancov-module`) that are
  nightly-only, so `fuzz/` carries its own `rust-toolchain.toml` pinning
  nightly and its own `[workspace]` (an empty table breaking it out of
  the root workspace, matching upstream `cargo-fuzz` convention) so the
  root's pinned-stable required checks (`fmt`/`clippy`/`test`/`doc`,
  bare `cargo <cmd>`, default-members only) never touch it and never
  need nightly. Smoke-verified locally, not in CI yet: 15s each,
  `decode_arbitrary` (24k executions, no panic) and `roundtrip` (635
  executions, no panic, no round-trip failure). `decode_arbitrary`'s run
  flagged one "slow unit" (12s on a 113-byte input) via libFuzzer's own
  outlier detection, not a crash: the input decodes toward
  `codec::MAX_DECODED_LEN` (256 MiB), the known, already-bounded
  compression-bomb amplification every LZ-family decoder has — bounded
  is not zero-cost, and hard rule 2 asks for bounded, not fast. |
  `cargo fmt --check`/`clippy --all-targets -- --deny warnings` clean on
  the `fuzz/` crate itself (nightly toolchain, not a required check);
  the five root CLAUDE.md gates (`fmt`, `clippy --all-targets`, `test
  --all-targets`, `test --doc`, `doc --no-deps` under
  `RUSTDOCFLAGS=--deny warnings`) all clean, confirming `fuzz/`'s
  separate-workspace isolation holds. | No bpb measurement: this is
  test infrastructure, not an experiment against a champion —
  `progress.jsonl` records this as `kind: "patch"` with null bpb
  deltas. Remaining issue #53 scope: a scheduled smoke run wired into
  `monster.yml`'s cross-OS matrix (#42) rather than the fast PR gate,
  then the OSS-Fuzz application (`blocked-on-human`: needs a contact
  email linked to a Google account).
- S2-A26 | ACCEPTED | Next slice of the remaining S1-D2/S2-D1 scope after
  the seven structured generators (S2-A18..A24): `bench/corpus.toml`
  pins Silesia's 12 files and the Canterbury tarball by URL + SHA-256
  (`research/corpus/POLICY.md`, "Borrowed corpora are never committed
  ... pins each file by URL + SHA-256"), and a new `bench::corpus`
  module fetches, verifies, and disk-caches them by name, refusing a
  checksum mismatch rather than returning wrong bytes. Pins are the
  SHA-256 of the compressed download as served today (bz2 per Silesia
  file, one tar.gz for Canterbury); decompression is not wired — a
  consumer needing raw corpus bytes decompresses at the point of use
  until that slice lands. Gated behind an opt-in `corpus-fetch` Cargo
  feature (`ureq` for HTTPS, `sha2` for the digest — both optional):
  `bench` is a root workspace default-member, so an unconditional
  dependency here would tax every PR's required `cargo test
  --all-targets` with `ureq`'s transitive tree (rustls, `url`/`idna`/ICU
  for URL parsing) though only this one module needs it; CLAUDE.md's
  required checks build default features only, so the gate keeps their
  cost unchanged, same shape as `fuzz/`'s isolation in S2-A25. | The
  manifest parser and the cache/checksum logic are unit-tested without
  network (a fake fetch closure standing in for the real one): cache
  miss fetches and verifies, a checksum mismatch is rejected and never
  cached, a cache hit never calls fetch again, an unknown name errors.
  Real pins verified against the live URLs in a `#[ignore]`d test, run
  manually (`cargo test -p mothergod-bench --features corpus-fetch --
  --ignored`): `xml` (Silesia, smallest file) and `cantrbry` (the whole
  Canterbury tarball) both fetched and matched their pinned SHA-256. All
  five root CLAUDE.md gates clean with default features (the new
  dependencies never enter that build); `clippy --all-targets --features
  corpus-fetch -- --deny warnings` and `cargo doc --features
  corpus-fetch` also clean, confirming the gated module itself is not
  secretly broken just because the fast gate can't see it. | No bpb
  measurement: this is fetch infrastructure, not an experiment against a
  champion — `progress.jsonl` records this as `kind: "patch"` with null
  bpb deltas. Remaining S1-D2/S2-D1 scope: decompression wiring for both
  formats, the three-tier train/sealed/finals split plumbing, regret
  scoring, the CI baseline gate, progress-graph rendering, and a
  scheduled workflow exercising `--features corpus-fetch` so the gated
  module gets real CI coverage instead of only local verification (same
  gap S2-A25 left for `fuzz/`).
- S2-A27 | ACCEPTED | Issue #219: characterized the decode-time vs.
  declared-length relationship the reviewer's S2-A25 fuzz run first
  surfaced as a 12s slow-unit, later found by the same fuzzer at 151.8s
  on a 16-byte input — "an order of magnitude past reported, amplification
  factor under-sampled" was the concern. Mechanism confirmed, not new:
  `codec::MAX_DECODED_LEN`'s worst case is an all-literal decode, since
  every literal byte pays `literal::Literal::decode`'s full six-expert
  mix over the 256-symbol alphabet (rebuilds all 256 cumulative entries
  from scratch every call), while a match/rep byte is a single unmodeled
  array copy — literal decode is the expensive branch, not (as the
  pre-existing `MAX_DECODED_LEN` doc comment mislabeled it) the cheap
  one. | Measured directly (release build, hand-crafted payload:
  `Candidate::Identity` header, an empty coded stream so every flag/byte
  decodes to its zero symbol, `token_count` far past `declared_len` so
  `ensure_room` is what stops the loop): 1/4/16/64/256 MiB declared
  lengths decoded in 1.23s/4.91s/19.63s/78.53s/313.95s, a steady ~1170
  ns/byte at every size (no growth in the per-byte constant) — linear,
  not polynomial or worse. This matches S2-A17's own extrapolation
  (2.35s at 2,000,000 bytes ≈ 1175 ns/byte) almost exactly, so nothing
  changed between then and now except sample size: 12s and 151.8s are
  both ordinary points on the same line (≈10 MiB and ≈130 MiB
  respectively), not evidence of unbounded blowup. | No time/work budget
  added: the existing size ceiling already bounds this linearly, and a
  separate time budget would need to be at least as generous as the
  legitimate-decode case it must not reject, which collapses to the same
  bound. Two things this changed: (1) `MAX_DECODED_LEN`'s doc comment
  now states the measured ~314s/256 MiB ceiling and ~1170 ns/byte
  constant instead of a guessed "low single-digit minutes", and
  correctly labels the literal branch as the expensive one, not the
  cheap one (`rust-craft`/Truth value — verify a claim against a run,
  fix the sentence once checked). (2) the ~1170 ns/byte constant is now
  a concrete number against S1-P6 (speed-tier lead): decoding an
  all-literal 256 MiB stream at that rate is ~854 KB/s, under the
  ROADMAP SPEED floor (≥1 MB/s decode) on a realistic literal-heavy
  input, not just an adversarial one — `Literal::mix`'s O(256×6)
  from-scratch rebuild per byte is the mechanism, real fix (incremental
  cumulative frequencies) is M5 scope, not this issue's.
- S2-A28 | ACCEPTED | Next slice of the remaining S1-D2/S2-D1 scope after
  S2-A26's fetch-and-cache: decompression. `bench::corpus::decompress_silesia`
  unwraps one Silesia file's bzip2 stream (`bzip2-rs`, decode-only, pure
  Rust, no system libbzip2 to discover in CI); `bench::corpus::extract_canterbury`
  lists every file inside Canterbury's gzip-compressed tarball as
  `(path, bytes)` pairs (`flate2`, default `rust_backend`/`miniz_oxide`
  so no system zlib either, plus `tar` with its default `xattr` feature
  turned off since nothing here extracts to disk). All three are new
  optional dependencies folded into the existing `corpus-fetch` feature
  gate (S2-A26's Cargo-doc-comment reasoning: `bench` is a root
  workspace default-member, so the tree stays out of every PR's required
  `cargo test --all-targets` unless the feature is on). | `bzip2-rs` has
  no encoder, so its round-trip fixture is generated externally
  (`bz2.compress` in Python, embedded as a byte literal) rather than
  self-produced; `flate2`/`tar` write as well as read, so the Canterbury
  tests build their own gzip+tar fixtures in-crate, including a
  30-file/20,000-byte-each archive to exercise multi-block gzip/tar
  streams, not just a single small one. Both functions also get a
  malformed-input test (non-bzip2 bytes, non-gzip bytes) returning
  `Err`, never a panic. All five root CLAUDE.md gates clean with default
  features (the new dependencies never enter that build, same as
  S2-A26); `clippy --all-targets --features corpus-fetch -- --deny
  warnings` and `cargo doc --features corpus-fetch` also clean. | No bpb
  measurement: decompression infrastructure, not an experiment against a
  champion — `progress.jsonl` records this as `kind: "patch"` with null
  bpb deltas. Remaining S1-D2/S2-D1 scope: the train/sealed/finals split
  plumbing, regret scoring, the CI baseline gate, progress-graph
  rendering, and a scheduled workflow exercising `--features
  corpus-fetch` for real CI coverage (same gap S2-A25 and S2-A26 left).
- S2-A29 | ACCEPTED | First slice of S1-D2/S2-D1's train/sealed/finals
  split plumbing: `bench::train_window(data, window_len, iteration)`
  (`research/corpus/POLICY.md`, "Train slices — rotating windows over
  each dataset; a different window every iteration so offsets can't be
  memorized"). Applies only to the in-repo generators (entropy ladder,
  markov trap, structured classes) — Silesia/Canterbury are held-out
  finals, run whole-file at milestones, never inside the experiment loop
  (POLICY.md "Held-out finals"), so they don't participate in this split.
  The window wraps circularly around `data`: `start = iteration mod
  data.len()`, and the return value is `data[start..]` followed by
  `data[..window_len - (data.len() - start)]` when the window would run
  past the end. Circular wraparound, not clamping, so a window as long as
  `data` itself still differs every iteration (a one-byte left rotation
  per iteration) instead of freezing at iteration 0 — the policy's
  "a different window every iteration" holds even in that degenerate
  case. | 9 unit tests: exact-length output across a matrix of window
  lengths (including the full buffer) and iteration counts up to
  `u64::MAX`, iteration 0 starts at the front, a non-wrapping slide,
  wraparound at the exact boundary, one full `data.len()`-cycle repeats
  the same window, consecutive iterations differ, the whole-buffer case
  rotates rather than staying fixed, and the two invalid-input panics
  (zero-length window, window longer than `data`); all five root
  CLAUDE.md gates clean. | No bpb measurement: split plumbing, not an
  experiment against a champion — `progress.jsonl` records this as
  `kind: "patch"` with null bpb deltas. Remaining S1-D2/S2-D1 scope: the
  sealed validation set's held-out seed and dataset-kind separation
  (this slice only rotates train windows; nothing yet designates which
  seeds/generators are sealed-only), regret scoring, the CI baseline
  gate, progress-graph rendering, and the scheduled `corpus-fetch`
  workflow.
- S2-A30 | ACCEPTED | ROADMAP M2's ideal-cost accounting mode (ADR-0006),
  first slice: `Model::ideal_cost_bits` (left `src/model.rs` for a
  test-only helper in #1759) sums `-log2(freq[symbol] /
  total)` against the same adaptive state `Model::encode` drives, then
  applies the same `update` call, without touching an `Encoder` at all —
  the Rust-native replacement ADR-0006 calls for the archive's Python
  model-cost proxy, so an experiment loop can price a distribution
  without paying for real arithmetic coding. Unlike `Literal::update`'s
  `exp` (ADR-0024, S2-D3), this never sits on the coding path — no
  bitstream depends on it, encoder or decoder — so it uses `f64::log2`
  directly behind a justified `clippy::disallowed_methods` allow instead
  of a vendored implementation; ADR-0024's cross-platform-determinism
  requirement binds what an encoder and decoder must agree on, and this
  method is neither. | 4 unit tests: a fresh table's uniform-distribution
  cost is exactly 2 bits over a 4-symbol alphabet; cost strictly
  decreases as a symbol gets coded repeatedly; a model driven through
  `ideal_cost_bits` alone ends in the same state as one driven through
  `encode` alone (checked by coding one more symbol on each and
  comparing cost); summed ideal cost over 5,000 pseudo-random symbols
  (32-wide alphabet) tracks the real `Encoder`'s bit-exact output within
  1% (Xorshift32, seed `0x12345678`), the same tolerance shape as
  `literal.rs`'s vendored-`exp` accuracy check. All five root CLAUDE.md
  gates clean. | No bpb measurement: this is the accounting tool an
  experiment would use, not itself an experiment against a champion —
  `progress.jsonl` records this as `kind: "patch"` with null bpb deltas.
  Remaining scope: `Literal`'s six-expert mixer needs the same
  accounting method (larger slice, mirrors S2-A12's relationship to
  S2-A11), and nothing yet sums a whole-codec ideal-cost pass across
  `lz`'s flag/length/offset streams and `literal`'s bytes together.
- S2-A31 | ACCEPTED | ROADMAP M2's ideal-cost accounting mode (ADR-0006),
  second slice: `Literal::ideal_cost_bits` (left main in #1759),
  S2-A30's flagged
  counterpart for the six-expert mixer. Reuses `Literal::mix` to build
  the same mixed cumulative-frequency table `encode` codes against,
  prices the requested byte as `-log2((cum[symbol+1] - cum[symbol]) /
  cum[ALPHABET])`, then calls the same `update` (with the vendored
  `exp`, ADR-0024) `encode` does, so the model ends in the state a real
  encode pass would have left it in. No `Encoder` touched, same
  determinism argument as S2-A30: this never sits on the coding path,
  so the `f64::log2` call needs only a justified
  `clippy::disallowed_methods` allow, not a vendored implementation. |
  3 unit tests: cost strictly decreases as a byte gets coded repeatedly
  under a stabilized context; a model driven through `ideal_cost_bits`
  alone ends in the same state as one driven through `encode` alone
  (checked by coding one more byte on each and comparing cost, and by
  comparing the two paths' `Context` values directly); summed ideal
  cost over the archived codec source (`research/imports/session-1/
  mothergod.rs`, 25,524 bytes, the same fixture `literal.rs`'s
  vendored-`exp` accuracy test uses) tracks the real `Encoder`'s
  bit-exact output within 1%. All five root CLAUDE.md gates clean. |
  No bpb measurement, same reason as S2-A30: this is the accounting
  tool an experiment would use, not itself an experiment against a
  champion — `progress.jsonl` records this as `kind: "patch"` with
  null bpb deltas. Remaining S2-D1 scope: nothing yet sums a
  whole-codec ideal-cost pass across `lz`'s flag/length/offset streams
  and `literal`'s bytes together.
- S2-A32 | ACCEPTED | Seed half of S2-D1's remaining sealed-validation
  split (`research/corpus/POLICY.md`, "Sealed validation set — different
  seed AND different datasets from train"): `bench::sealed_seed(train_seed)`
  derives a sealed-validation seed from a train seed by feeding it (XORed
  with a fixed key) through the same `SplitMix64` step `bench::Rng` uses.
  That step is a bijection on `u64`, so distinct train seeds always derive
  distinct sealed seeds — but it does not prove a sealed seed can never
  coincide with some unrelated seed picked directly for train; a provable
  split would need a structural reservation (e.g. a fixed high bit), which
  conflicts with seeds already in use elsewhere in this crate that set
  every bit pattern (S2-A1's `0xC0FF_EE12_3456_789A`). Same caveat as `Rng`
  itself: reproducible and distinct from its own input, not
  cryptographically unpredictable — the property this needs. | 4 unit
  tests: determinism, `sealed_seed(seed) != seed` across a spot-checked
  set including `u64::MAX`, injectivity swept over 10,000 consecutive
  seeds, and no collision between that same sealed range and the plain
  train seeds `0..10_000`. All five root CLAUDE.md gates clean. | No bpb
  measurement: split-plumbing infra, not an experiment against a champion
  — `progress.jsonl` records this as `kind: "patch"` with null bpb
  deltas. Remaining S2-D1 scope: which dataset kinds are sealed-only
  (never appearing in train) is still undesignated, plus regret scoring,
  the CI baseline gate, progress-graph rendering, and the scheduled
  `corpus-fetch` workflow (issue #231).
- S2-A33 | ACCEPTED | Dataset-kind half of S2-D1's remaining
  sealed-validation split (`research/corpus/POLICY.md`, "held-out seeds
  AND held-out dataset kinds"): `bench::DatasetKind` enumerates the nine
  generator kinds and `DatasetKind::sealed_only` designates two of the
  seven structured classes, `AccessLog` and `GradientImage`, as
  sealed-only, train-slice code must never request them. Rationale for
  the split: `EntropyLadder` and `MarkovH82Trap` are POLICY's mandatory
  datasets, checking the coder against the theoretical floor and the
  histogram-coder trap on every train iteration rather than
  generalization, so both stay in train regardless. Of the remaining
  five, `InterleavedAudio16`, `X86DenseCode`, `Base64Wrapped`, and
  `SqliteLikeRecords` each have a filter in `src/filters.rs` whose
  documented purpose matches their shape (delta, BCJ, base64-unwrap,
  transpose respectively) that train slices actively exercise; an
  earlier draft of this entry held `SqliteLikeRecords` sealed-only on
  the claim that no filter targets fixed-width binary records, which
  review (PR #238) disproved by running `transpose::encode` against the
  generator's actual 20-byte rows: -0.94 bits/byte order-1 entropy,
  matching the win `transpose`'s own doc comment cites as its
  justification (S1-A2). `AccessLog` and `GradientImage` have no filter
  whose documented purpose matches their shape; scanning every delta
  stride (1..=96) and transpose column count (2..=96) against each
  finds nothing past 0.15 bits/byte, noise next to the sqlite case — so
  holding these two sealed-only measures whether the parse/model/coder
  stages generalize on their own instead of re-testing a filter tuned
  for exactly this data. No structural mechanism enforces the split yet —
  the enum exists for the CI baseline gate and regret scoring (both
  still S2-D1 debt) to consult once they exist; nothing calls
  `DatasetKind` today. | 3 unit tests: `DatasetKind::ALL` has no
  duplicates, the two mandatory kinds are never sealed-only, and the
  sealed-only set is a nonempty proper subset of `ALL` (catches both "no
  kind is held out" and "every kind is held out, leaving nothing to
  train against"). All five root CLAUDE.md gates clean. | No bpb
  measurement, same reason as S2-A32: split-plumbing infra, not an
  experiment against a champion — `progress.jsonl` records this as
  `kind: "patch"` with null bpb deltas. Remaining S2-D1 scope: regret
  scoring, the CI baseline gate, progress-graph rendering, and the
  scheduled `corpus-fetch` workflow (issue #231).
- S2-A34 | ACCEPTED | Regret scoring, next slice of the remaining S2-D1
  debt after S2-A33's `DatasetKind` (`research/corpus/POLICY.md`,
  "Growing the corpus"): `bench::regret(ours_bpb, zstd_bpb, xz_bpb)`
  scores a candidate corpus addition as our bits/byte minus the
  stronger (lower) of the two pinned reference compressors' bits/byte on
  the same data — POLICY.md names `zstd -19` and `xz -9e` as the two
  references, and scoring against whichever does better keeps a data
  class from counting as "we're relatively bad at this" when we only
  lose to the weaker one. Positive regret is the accept criterion.
  POLICY.md also auto-rejects pure noise as a named special case ("has
  zero regret, and is auto-rejected"); this needed no separate branch,
  because noise is equally incompressible for every compressor, so all
  three inputs sit near 8 bits/byte and the subtraction already lands
  near zero, failing the positive-regret test on its own. | 5 unit
  tests: zero regret when ours matches the stronger reference, positive
  when ours loses to both, negative when ours beats both, symmetric
  under swapping which reference argument is stronger, and near-zero on
  a synthetic pure-noise triple (all three inputs ~8 bits/byte). All
  five root CLAUDE.md gates clean. | No bpb measurement, same reason as
  S2-A33: scoring infra, not an experiment against a champion —
  `progress.jsonl` records this as `kind: "patch"` with null bpb deltas.
  Not yet called by anything — it exists for the CI baseline gate (still
  S2-D1 debt) to consult once it exists. Remaining S2-D1 scope: the CI
  baseline gate, progress-graph rendering, and the scheduled
  `corpus-fetch` workflow (issue #231).
- S2-A35 | ACCEPTED | The CI baseline gate's measurement half, next slice
  of the remaining S2-D1 debt after S2-A34's `regret`: a new
  `bench::baseline` module measures mothergod's real bits/byte (via
  `mothergod::compress`, not the ideal-cost accounting mode) on eleven
  fixed-seed (`CASE_SEED`), fixed-length (`CASE_LEN` = 50,000 bytes)
  cases — one per entropy-ladder target (`research/corpus/POLICY.md`'s
  five mandatory points) plus one per non-ladder `DatasetKind::ALL`
  entry — and compares against a committed `bench/baseline.json`,
  flagging any case whose bits/byte grew past `TOLERANCE_BITS` (0.02)
  since the last commit. `DatasetKind::sealed_only` kinds (`AccessLog`,
  `GradientImage`, S2-A33) are excluded by construction: a PR-time gate
  an agent reacts to and fixes is a tuning loop, and running it against
  the sealed set would smuggle sealed data into that loop through the
  back door (`research/corpus/POLICY.md`, "no agent ever tunes against
  it"). `bench/baseline.json` and `parse_baseline` are a hand-rolled
  flat JSON object, not a general reader — same deliberate scope limit
  `bench/corpus.toml`'s manual TOML reader takes, since this format only
  ever needs to round-trip what `format_baseline` itself writes. A new
  `baseline_gate` binary (`cargo run -p mothergod-bench --release --bin
  baseline_gate -- check`, or `-- write` to update the committed numbers
  after an accepted ratio change) is ready to wire into CI as a new
  non-required job (same shape as the existing `worker`/`adr-numbers`
  jobs, so the ruleset's four required check names stay untouched), but
  the wiring itself is left for whoever holds `GH_ADMIN_TOKEN`: it is a
  `.github/workflows/` push, and `agents/GOVERNANCE.md`'s "Push identity"
  reserves that credential for what the app token cannot write, not
  available to the session that measured this. That may be the reason
  this bullet sat as "remaining S2-D1 scope" across S2-A32 through
  S2-A34 despite everything it depends on being ready since S2-A33. |
  15 unit tests: case coverage (every train-eligible kind and the full
  ladder present, sealed-only kinds absent), determinism, exact case
  length, `bits_per_byte` on a known ratio and on empty input,
  format/parse round-trip including sort order and optional trailing
  comma, a malformed-line parse error naming its line number, and
  `regressions` on matching/within-tolerance/past-tolerance/improved/
  missing-on-either-side inputs. All five root CLAUDE.md gates clean;
  measured once on today's codec to seed `bench/baseline.json` (e.g.
  `entropy_ladder_h1` 1.298080 bits/byte against a 1.0-bit target,
  `markov_h8_2_trap` 2.447040 against a 2.0-bit floor — the real coder's
  gap above each dataset's theoretical floor, not itself a claim this
  entry investigates). Remaining S2-D1 scope: the CI wiring itself (needs
  `GH_ADMIN_TOKEN`), progress-graph rendering, and the scheduled
  `corpus-fetch` workflow (issue #231).
- S2-A36 | ACCEPTED | Progress-graph rendering, next slice of the
  remaining S2-D1 debt after S2-A35's `baseline` module (ROADMAP M2:
  "per-dataset graphs rendered ... into `docs/benchmarks/`"): a new
  `bench::graph` module renders `bench/baseline.json` as a hand-rolled
  static SVG bar chart plus a markdown table, no charting dependency (11
  bars, well inside hand-rolled SVG). 11 cases is past the dataviz
  convention's ~7-class chart-alone ceiling, so both forms ship together
  (`docs/benchmarks/baseline.svg` + `baseline.md`), generated in one pass
  so they can't drift apart. A new `render_baseline_graph` binary
  (`cargo run -p mothergod-bench --release --bin render_baseline_graph`)
  writes both from the committed baseline; not yet on a schedule for the
  same reason `baseline_gate` isn't wired into CI (S2-A35): a
  `.github/workflows/` push needs `GH_ADMIN_TOKEN`
  (`agents/GOVERNANCE.md`, "Push identity"), not available to this
  session. `docs/benchmarks/README.md` states plainly what's still
  missing (no gzip/zstd/xz column, no Silesia/Canterbury numbers) rather
  than letting the chart imply more than `bench/baseline.json` measures.
  | 9 unit tests on `bench::graph`: SVG well-formedness (one `<path>` per
  bar), ascending sort order, HTML-entity escaping of title/subtitle
  (guards against a case name or the "as of" stamp breaking the markup),
  empty-input rendering, corner-radius clamping for a bar narrower than
  the radius (an early draft's radius/width-halving guard, caught before
  commit by manual geometry review, not by a failing test — the fix
  landed with a regression test alongside it), a regression test pinning
  bar width and the top gridline to the same rounded axis ceiling (an
  early draft scaled bars by the raw data max but gridlines by its
  ceiling, so the top gridline overshot the plot's right edge into the
  value-label column — caught by rendering the SVG and checking
  coordinate bounds with a script before committing, not by CI), and the
  markdown table's header/row/pipe-escaping shape. All five root
  CLAUDE.md gates clean. | No bpb measurement: this renders an existing
  measurement, it doesn't take one — `progress.jsonl` records this as
  `kind: "patch"` with null bpb deltas, same as S2-A29 through S2-A35.
  Remaining S2-D1 scope: the CI baseline gate and the scheduled
  `corpus-fetch` workflow (issue #231), both `.github/workflows/` pushes
  reserved for `GH_ADMIN_TOKEN`; a gzip/zstd/xz reference column and real
  Silesia/Canterbury numbers, both new scope this entry surfaced rather
  than closed.
- S2-A37 | ACCEPTED | The gzip/zstd/xz reference column and real
  held-out-final numbers S2-A36 surfaced as new scope, one corpus at a
  time (ROADMAP M2, ROADMAP Scorecard's RATIO metric): a new
  `bench::reference` module (behind `corpus-fetch`, same gate as
  `bench::corpus`) shells `gzip -9`/`zstd -19`/`xz -9e` on a temp-file
  argument rather than piping stdin, sidestepping the pipe deadlock a
  multi-megabyte write risks under `Command::output()`'s stdin-less
  capture. A new `bench::finals` module (deliberately *not*
  `corpus-fetch`-gated, so it builds under the default features CLAUDE.md's
  required checks run) formats a report: per-file bits/byte for
  `mothergod::compress` and all three references plus one aggregate row,
  computed as total-compressed-over-total-original bytes rather than an
  average of per-file ratios (the latter over-weights small files against
  their real share of the corpus). Reuses `baseline::bits_per_byte` and
  `regret` rather than a second copy of either, and `graph`'s markdown
  pipe-escaping (promoted to `pub(crate)` for the reuse) rather than a
  third. A new `finals_report` binary (`cargo run -p mothergod-bench
  --release --features corpus-fetch --bin finals_report`) fetches
  Canterbury (the `cantrbry` manifest entry), extracts its 11 files,
  measures all four compressors, and writes
  `docs/benchmarks/canterbury.md`. Silesia is not run: measured
  throughput on this codec's optimal-parse LZ is ~0.14 MB/s (`xml`, the
  smallest Silesia file, 5.3 MB in 39s), so the full ~200 MB corpus would
  cost on the order of half an hour of `mothergod::compress` time alone —
  the binary's own module doc names this as the reason, not a missing
  feature; Silesia numbers most naturally land behind the scheduled
  `corpus-fetch` workflow (issue #231) once it exists, not a slow
  by-hand run. **First real result**: on Canterbury, mothergod's
  aggregate is 1.380218 bits/byte against zstd -19's 1.469771 and
  xz -9e's 1.403395 (gzip -9: 2.080544) — mothergod beats the stronger
  reference by regret −0.023176 on this corpus, ROADMAP's RATIO ladder
  rung (2) ("win or tie every file vs zstd -19") not yet true per-file
  (`lcet10.txt` +0.054, `plrabn12.txt` +0.082, `sum` +0.323 against zstd,
  full table in `docs/benchmarks/canterbury.md`) but true in aggregate on
  this one corpus. `docs/benchmarks/baseline.md`'s own generated header
  corrected to point at `canterbury.md` instead of claiming no
  gzip/zstd/xz comparison exists anywhere in the crate. | 15 new unit
  tests across `reference` (gzip/zstd/xz each shrink a repetitive
  fixture, an unknown command errors, empty input doesn't error,
  `--version` returns a nonempty line for all three, an unknown command's
  version errors) and `finals` (files sort by name in the rendered
  report, corpus name/versions are named, the aggregate row is the
  byte-weighted number and not the naive average of per-file ratios, the
  aggregate row names the file count, zero measurements render a `0/0`
  aggregate without dividing by zero, a `|` in a file name is escaped).
  All five root CLAUDE.md gates clean on default features;
  `cargo clippy -p mothergod-bench --all-targets --features corpus-fetch
  -- --deny warnings` and `cargo test -p mothergod-bench --features
  corpus-fetch` (110 passed, 1 ignored network smoke test) both clean,
  run by hand since CI's required checks build default features only
  (same S1-D2 gap issue #231 will close). | Real bpb: this is the first
  entry with an actual held-out-final measurement rather than a null
  patch delta, but it isn't a `train_delta_bpb`/`val_delta_bpb` in the
  schema's sense either — there is no champion-vs-candidate comparison,
  only a new measurement capability's first output — so `progress.jsonl`
  still records `kind: "patch"` with null deltas, same as every S2-D1
  infra entry, and puts the real numbers in its `mechanism` field
  instead. Remaining S2-D1 scope: the CI baseline gate's
  `.github/workflows/` wiring and the scheduled `corpus-fetch` workflow
  (issue #231), both needing `GH_ADMIN_TOKEN`; real Silesia numbers,
  blocked on throughput (S1-P6's speed-tier lead) rather than on missing
  code.
- S2-A38 | ACCEPTED | ROADMAP M2's ideal-cost accounting mode (ADR-0006),
  closing slice: `codec::ideal_cost_bits` (left main in #1752, with
  `CostSink` and `TokenSink`), the whole-codec pass S2-A30 and
  S2-A31 each flagged as remaining scope after building
  `Model::ideal_cost_bits` and `Literal::ideal_cost_bits`. Runs
  `lz::parse_optimal` over already-filtered data, then walks the same
  flag/length/offset/slot/literal sequence `codec::encode_tokens` would
  encode, pricing each through the two per-model methods instead of
  driving an `Encoder`. A new private `ideal_cost_bucketed` mirrors
  `encode_bucketed`'s split: `Model::ideal_cost_bits` prices the bucket
  symbol, and the residual low bits (raw, unmodeled — `Encoder::encode_bits`
  emits them literally) cost exactly their own count, added as a plain
  `f64`. Operates at `encode_tokens`'s layer (one already-chosen filter's
  output), not `encode`'s filter-trial loop above it — an experiment
  pricing a candidate doesn't need to pay for trialing every filter
  candidate too. | 3 unit tests: empty input costs zero; summed ideal cost
  over the archived codec source (`research/imports/session-1/
  mothergod.rs`, 25,524 bytes, the same fixture every other ideal-cost
  accuracy test in this crate uses) tracks `encode_tokens`'s real
  `Encoder` output (past its 8-byte header, which no `ideal_cost_bits`
  call ever prices) within 1%; a 50x repeat of an 8-byte pattern costs
  under half the bits/byte of same-length pseudo-random data, confirming
  the pass actually reflects the LZ/model pipeline's own sense of
  compressibility rather than merely tracking one fixture's real length.
  All five root CLAUDE.md gates clean. | No bpb measurement: this is the
  accounting tool ROADMAP M2 calls for, not itself an experiment against a
  champion — `progress.jsonl` records this as `kind: "patch"` with null
  bpb deltas, closing the pattern S2-A30 through S2-A37 share. Remaining
  S2-D1 scope: the CI baseline gate's `.github/workflows/` wiring and the
  scheduled `corpus-fetch` workflow (issue #231), both needing
  `GH_ADMIN_TOKEN`; real Silesia numbers, blocked on throughput
  (S1-P6) rather than on missing code.
- S2-A39 | ACCEPTED | ROADMAP M4's "golden frames per `FORMAT_VERSION`"
  and `docs/TESTING.md` layer 5, first slice: `tests/golden/` pins one
  real `FORMAT_VERSION` 2 `Method::Lz` frame (`v2-lz-repeated-text.mgdc`,
  62 bytes, the archive of `compress()` on a 2,250-byte repeated-text
  fixture) plus its plaintext, and `tests/golden.rs` asserts
  `decompress(golden) == plaintext` for every pair and, for the current
  `FORMAT_VERSION` only, `compress(plaintext) == golden`. Two claims of
  different strength, not one: the decode half is a real cross-platform
  guarantee (decode is integer-only end to end, S1-A5), the re-encode
  half only pins this runner's toolchain, because `lz.rs` pricing and
  `filters.rs` filter scoring keep `f64::log2` as encoder-only floats
  (ADR-0024 decision 3) that libm does not promise bit-identical across
  targets. `docs/TESTING.md` layer 5 previously asserted "byte-identical
  bitstream on every platform" as a blanket claim with no test behind
  it; corrected to name which half is proven and which remains a plan,
  per the Truth value (a stale sentence read confidently is how this
  project produces wrong statements). Every future `FORMAT_VERSION`
  bump adds a new pair and keeps every old one, so hard rule 5's
  "decode support for all previous versions" is a running test rather
  than a doc-comment claim, same shape as `old_version_lz_frame_is_
  rejected_not_misparsed` already gave the version/method combination
  that has no golden payload of its own. | 1 test, iterating every
  `<name>.mgdc`/`<name>.plaintext` pair in `tests/golden/` (mirrors
  `tests/adversarial.rs`'s seed-corpus-iteration shape): the fixture's
  file name and its frame's version byte must agree, decode must match
  the pinned plaintext, and (current version only) re-encoding the
  plaintext must reproduce the pinned frame byte-for-byte. All five
  root CLAUDE.md gates clean; the new test runs inside the existing
  `test` required check, no `.github/workflows/` change needed. | No
  bpb measurement: this is `docs/TESTING.md` layer 5 infrastructure,
  not a ratio experiment against a champion — `progress.jsonl` records
  this as `kind: "patch"` with null bpb deltas. Remaining layer-5 scope:
  the multi-platform CI matrix that would prove the encoder claim too,
  a `.github/workflows/` push reserved for whoever holds
  `GH_ADMIN_TOKEN`, same constraint as S2-D1's remaining CI wiring
  (issue #231).
- S2-A40 | ACCEPTED | First slice of ROADMAP M3's top standing lead
  (S1-P1, SSE): a standalone secondary symbol estimation (SSE/APM)
  primitive, `src/sse.rs` (`Sse`). Not a port — S1-P1 is a literature lead
  the founding session never implemented (`research/imports/session-1/`
  greps clean of any SSE/APM code), so there is no archive behavior to
  carry forward, unlike every other module in this crate (ADR-0006).
  Classic PAQ/APM design (Mahoney 2005): a small side context plus a
  primary model's probability estimate index into an adaptive table that
  has learned to correct that context's systematic bias, read by linear
  interpolation between two neighboring bins, written by nudging both
  toward the observed outcome. One deliberate design deviation: PAQ warps
  its bin spacing through a logit transform (`stretch`/`squash`,
  `ln`/`exp`) to concentrate resolution near 0 and 1; this crate's
  `clippy.toml` forbids every libm transcendental crate-wide (ADR-0024),
  since a probability the encoder computes and the decoder must reproduce
  bit-for-bit cannot depend on a function libm implementations disagree
  on in the last ulp — the exact problem `literal.rs`'s vendored `exp`
  (S2-A16) already solved for the mixing-weight update. Rather than
  vendor a second transcendental pair, this module uses linear-domain
  bins instead: coarser resolution near the extremes than a production
  APM would want, but built from `+ - * /` and `f64::clamp` only, so no
  new transcendental surface is needed. Output is clamped to
  `[1/4096, 1 - 1/4096]`: an adaptive table fed by finite, noisy evidence
  should never claim an outcome is impossible, the same reasoning
  `model::Model` already applies by starting every frequency at 1. |
  10 unit tests: a fresh table is near-identity (untrained bins return
  approximately their input probability); output stays strictly inside
  `(0.0, 1.0)` even after 10,000 updates all pushing one direction;
  calibration converges within 0.03 of a synthetic context's true 90%
  observed rate when the primary estimate is a constant, uninformative
  0.5 (the systematic-bias correction S1-P1 is for); two contexts adapt
  independently; `refine` is monotonic in its input probability on a
  fresh table; out-of-range input probabilities clamp rather than panic;
  out-of-range context indices panic (mirrors `model::Model::encode`'s
  documented bound); `contexts()` reports the constructed count (the accessor left main in #1603). All five
  root CLAUDE.md gates clean (two intra-doc-link warnings against private
  items, `BINS` and `Self::position`, fixed by dropping the doc links,
  same class as S2-A8/S2-A10/S2-A11/S2-A12/S2-A16). | No bpb measurement:
  nothing in this crate has a binary probability stream to calibrate yet
  — the flag stream `codec.rs` codes is three-ary (literal/match/rep),
  and `literal::Literal` codes a 256-ary symbol directly rather than a
  sequence of binary decisions, so wiring `Sse` against either needs a
  decomposition this slice does not build. `progress.jsonl` records this
  as `kind: "patch"` with null bpb deltas, per `research/README.md`'s
  capability-patch rule, same reason as every unwired M1 filter/LZ slice
  (S2-A2 through S2-A12). Remaining S1-P1 scope: decompose one binary
  sub-decision to calibrate — the flag model's "is this a copy, not a
  literal" split is the smallest candidate, since it is already the
  coarsest three-way choice in the pipeline — wire `Sse` behind it, bump
  `FORMAT_VERSION`, and measure a real bpb delta on the corpus policy's
  train/sealed split against the five zstd text holdouts S1-P1 names.
- S2-A41 | ACCEPTED | Second slice of ROADMAP M3's top standing lead
  (S1-P1, SSE): the other prerequisite S2-A40 left outstanding — a
  probability-driven bit-coding primitive, since `coder.rs` previously only
  drove the range coder from a [`Model`] frequency table
  (`Encoder::encode`/`Decoder::decode`) or a fixed, unmodeled 50/50 split
  (`encode_bits`/`decode_bits`), neither of which an `Sse`-calibrated
  probability can feed. Added `Encoder::encode_bit`/`Decoder::decode_bit`:
  code one bit at an arbitrary caller-supplied `probability_of_one`,
  quantized into a `BIT_SCALE`-wide (2^16) integer threshold by a shared
  `quantize_probability` (`+ - * /`, `f64::clamp`, and rounding only, no
  libm transcendental, so encoder and decoder compute the identical
  threshold bit-for-bit — ADR-0024's determinism rule, the same reasoning
  that led `Sse` to linear-domain bins). Threshold clamped to
  `1..=BIT_SCALE - 1` so neither outcome is ever assigned zero width,
  mirroring `Model::new`'s (left main in #1762) "nothing is ever impossible to code" guarantee.
  Proved the two primitives compose: a new `sse.rs` integration test drives
  `Encoder::encode_bit`/`Decoder::decode_bit` from `Sse::refine`'s output
  (constant, uninformative 0.5 "primary" estimate, same shape as
  S2-A40's `converges_toward_the_true_observed_rate` test) over a
  2,000-outcome, 90%-skewed synthetic sequence: round-trips exactly and
  costs well under two-thirds the bytes of the same sequence coded at a
  fixed 50/50 split. Caught and fixed one bug before landing: the first
  cut assigned `probability_of_one`'s interval to the *wrong* bit (the
  likely outcome got the narrow range), which a skewed-input cost test in
  `coder.rs` caught immediately — it demanded fewer bits than a fixed
  split and instead measured 6.5x more. | 5 new `coder.rs` unit tests
  (round trip across a probability range including near-0/near-1; the
  unlikely outcome specifically, not just the likely one; out-of-range
  `probability_of_one` clamps rather than panics; a 99%-skewed sequence
  costs under a quarter of the fixed-50/50 byte count) plus the `sse.rs`
  integration test above. All five root CLAUDE.md gates clean (one
  private-intra-doc-link warning, `encode_bit`'s doc linking to the
  private `quantize_probability`, fixed by dropping the link, same class
  as S2-A8/S2-A10/S2-A11/S2-A12/S2-A16/S2-A40). | No bpb measurement:
  still not wired into `codec.rs`'s bitstream — this closes the
  primitive-availability gap, not the wiring decision. `progress.jsonl`
  records this as `kind: "patch"` with null bpb deltas, same reason as
  S2-A40. Remaining S1-P1 scope unchanged from S2-A40's text: decompose
  the flag model's literal/copy split, wire `Sse` and `encode_bit`/
  `decode_bit` behind it, bump `FORMAT_VERSION`, and measure a real bpb
  delta on the corpus policy's train/sealed split against the five zstd
  text holdouts.
- S2-A42 | ACCEPTED | First slice of ROADMAP M3's second standing lead
  (S1-P2, btultra2-class parse): a binary-tree match finder,
  `lz::BinaryTreeMatchFinder`, standalone and not yet wired into
  `parse_greedy` or `parse_optimal` — the same standalone-primitive-first
  order S1-P1 used (S2-A40/S2-A41). Unlike `MatchFinder`'s hash chain,
  which walks candidates newest-first and gives up after a fixed
  `max_tries`, insertion here keeps each hash bucket as a binary search
  tree ordered by the candidate's suffix bytes (LZMA's bt4 shape, ported
  as behavior not code per ADR-0006 — no bt4 source exists anywhere in
  this crate or the archive; built from the published algorithm
  description instead): one downward walk both inserts the new position
  and returns the longest match among the nodes on the insertion path, so
  with `max_depth` at least the bucket's tree height the match found is
  length-exact (proven equal to a brute-force scan of the same hash
  bucket). A shallower `max_depth` is *not* the same trade `MatchFinder`
  makes via `max_tries`: `MatchFinder::find_best` is read-only, so a low
  `max_tries` bounds only that one call, while `insert_and_find` mutates
  the tree on every call — cutting a walk short permanently unlinks the
  unvisited candidates from the bucket, so one shallow call degrades
  every later, even full-depth, query into that bucket, and repeated
  shallow calls compound the loss (caught by post-merge review stress
  testing, not by the 6 shipped tests below; fixed in the doc comments,
  not the algorithm — the pruning matches real bt4's `cutValue`
  mechanic per ADR-0006, so it is correct behavior, just previously
  undersold). A wiring slice must treat `max_depth` as a constant
  per-pass setting, never a value varied call-to-call for speed.
  Deliberately does not carry two things a wired-in successor needs:
  eviction of positions older than `WINDOW` (the tree only grows) and the
  `len0`/`len1` prefix-reuse optimization real bt4 finders use to avoid
  re-comparing already-matched bytes (`suffix_common_len` always compares
  from scratch) — both are speed/memory work, not correctness work, and
  wait for the wiring slice. | 6 unit tests: no match before any position
  is inserted; an exact repeat's reported length and distance checked
  directly; a brute-force cross-check across 400 bytes of low-entropy
  pseudo-random data (Xorshift32 mod 5, so hash buckets build real tree
  structure) proving every returned length matches a full same-bucket
  scan when `max_depth` cannot truncate the walk (the first draft of this
  test compared against *every* earlier position rather than only those
  sharing `i`'s hash bucket, and failed on a length-1 match neither
  finder can ever see by construction — corrected before landing, not a
  finder bug); zero `max_depth` finds nothing but leaves the tree
  structure consistent for later inserts; a 65,000+-byte identical run
  stays within `MAX_MATCH_LEN` and does not hang. All five root
  CLAUDE.md gates clean (one private-intra-doc-link warning from the new
  public struct's docs naming private `MatchFinder`/`suffix_common_len`,
  fixed by dropping the links, same class as S2-A41). | No bpb
  measurement: not yet wired to any parse pass, so there is no champion
  to diff against — `progress.jsonl` records this as `kind: "patch"` with
  null bpb deltas, same reason as S2-A40/S2-A41. Remaining S1-P2 scope:
  wire this finder into `parse_optimal` in place of (or alongside)
  `MatchFinder`, add window eviction, add per-position adaptive prices
  (the DP's price table is currently frozen per round, S1-P2's other
  named gap), and measure a real bpb delta on sqlite/json/jsonl-shaped
  data, S1-P2's named target.
- S2-A43 | ACCEPTED | Second slice of ROADMAP M3's second standing lead
  (S1-P2, btultra2-class parse): the `len0`/`len1` length-prefix reuse
  optimization S2-A42 named and deliberately deferred, added to
  `lz::BinaryTreeMatchFinder::insert_and_find`. Prompted by re-reading
  S2-R2's own diagnosis before attempting SSE's next slice (S1-P1's
  remaining scope names an SSE path that S2-R1 already closed; S1-P2's
  remaining scope named a concrete, buildable prerequisite instead —
  picked over SSE for being unclaimed and well-specified, not because it
  ranks above S1-P1 in the standing-leads list). `suffix_common_len`
  gained a `start` parameter; `insert_and_find` tracks the common length
  already proven against the nearest node linked so far on each of the
  "less"/"greater" chains and starts each new comparison from the
  shorter of the two instead of byte 0. Sound because both chains stay
  sorted relative to `i`: any node still to be visited lies between the
  last-linked "less" node and the last-linked "greater" node in suffix
  order, so it shares at least their common prefix with `i` before a
  single byte of it is compared. **Measured, not assumed, against the
  exact fixture S2-R2 failed on** (`compression-experiment` skill's
  "prove the capability" step, `rust-craft`'s mechanical-sympathy
  emphasis on measuring instead of assuming): a hand-timed A/B (`start`
  forced to 0 vs. this optimization) on 200,000 bytes of one repeated
  value showed no measurable difference (~15ms at n=3,000 either way,
  scaled). Mechanism, found by tracing the algorithm rather than
  guessing from the timing alone: on a run of one repeated byte, every
  candidate's suffix ties with `i`'s up to the shorter one's end, so
  every comparison's tie-break (`insert_and_find`'s ordering rule) sends
  every candidate to the *same* side — the untouched side's common
  length never leaves 0, and `min(len0, len1)` is 0 forever. Length-prefix
  reuse only pays off when the walk actually alternates sides. A second
  hand-timed A/B on 300 near-duplicate 200-byte blocks (one varying byte
  per block, deliberately shaped closer to S1-P2's sqlite/json/jsonl
  target than a single-byte run) showed a real ~3.5x (970ms unoptimized,
  280ms with reuse) — real alternation from the varying byte gives the
  optimization something to bound. New test
  `binary_tree_near_duplicate_blocks_benefit_from_prefix_reuse` pins that
  win as a guard (asserts under 3s, generous headroom over the measured
  280ms); the existing `binary_tree_matches_brute_force` test (unchanged)
  is the correctness guard — it already independently re-derives every
  reported match's length via `match_len`, which a wrong `start` bound
  would have failed immediately, and still passes.
  | 1 new test (above); all five root CLAUDE.md gates clean. | No bpb
  measurement: still not wired to any parse pass, same reason as
  S2-A42. `progress.jsonl`
  records this as `kind: "patch"` with null bpb deltas. **Does not by
  itself unblock S2-R2's swap**: the issue #179 fixture (one repeated
  byte) is exactly the case this optimization cannot help, by the
  mechanism above, so re-wiring today would fail the same speed guard the
  same way. Remaining S1-P2 scope: a fix for the one-sided-branching
  pathology specifically — a cheap insert-only fast path for `dp_round`'s
  `carry` to skip through (so `insert_and_find`'s full walk is never
  reached on a long carried run), or a `nice_len`-style early exit once a
  found match is already long enough that a longer one cannot improve the
  DP price — before repeating the swap; window eviction and per-position
  adaptive prices remain untouched from S2-A42.
- S2-A44 | ACCEPTED | Third slice of ROADMAP M3's second standing lead
  (S1-P2, btultra2-class parse): `nice_len`, a third parameter on
  `lz::BinaryTreeMatchFinder::insert_and_find`, the early-exit half of the
  fix S2-A43 named but did not build (a cheap insert-only fast path, or a
  `nice_len`-style early exit). The walk now stops visiting further
  candidates once the best match found so far is at least `nice_len` long,
  cut off the same way an exhausted `max_depth` already is; passing
  `MAX_MATCH_LEN` (65535) reproduces the old unbounded search exactly,
  since `suffix_common_len` itself never reports a longer match than that.
  **Falsified the obvious follow-on hypothesis before it shipped**
  (`compression-experiment` skill's "measured, not assumed"): the first
  draft claimed this closes S2-A43's named one-sided-branching pathology
  (issue #179's 200,000-byte single-repeated-byte fixture) outright,
  reasoning that a low `nice_len` (128) would stop the walk after one
  candidate instead of up to `max_depth`. Measured against that exact
  fixture: 32.9s, still an order of magnitude past the issue's 15s speed
  guard. Root cause, found by tracing rather than re-guessing: `nice_len`
  only bounds how many *candidates* a walk visits, not the cost of scanning
  any single one — on a repeated-byte run, `suffix_common_len` itself scans
  to `MAX_MATCH_LEN` on the very *first* candidate, before `nice_len` is
  ever consulted. Rewritten before landing to claim only what's true: a
  new test measures `nice_len`'s real, positive effect on a shape where
  per-candidate cost is cheap and candidate *count* is what varies (the
  300-near-duplicate-block generator S2-A43 already introduced, unbounded
  `max_depth`) — 69ms with `nice_len` 50 vs. 228ms with no early exit, a
  real ~3.3x, smaller than the `len0`/`len1` win but compounding with it
  (both apply to every call). Does **not** unblock S2-R2's swap: the issue
  #179 fixture is unaffected, by the mechanism above. Remaining S1-P2
  scope, now sharper: the wiring blocker isn't candidate count, it's the
  per-candidate scan cost on highly repetitive runs, which needs an actual
  insert-only path that skips `suffix_common_len` itself while a `carry`
  is active, not a smaller `max_depth`-like bound layered on top of it;
  window eviction and per-position adaptive prices remain untouched from
  S2-A42.
- S2-A45 | ACCEPTED | S1-D2/S2-D1's scheduled-workflow slice, named as
  remaining scope since S2-A25: a new `corpus-fetch-check` workflow
  (`.github/workflows/corpus-fetch-check.yml`) runs clippy, tests, and doc
  for `mothergod-bench` with `--features corpus-fetch`, weekly (Sunday
  05:41 UTC, offset from the other advisory sweeps) plus
  `workflow_dispatch`, tests with `--include-ignored` so
  `fetch_and_cache_smoke_tests_the_real_pins` finally executes against the
  live pinned URLs. Closes the hole the feature gate left: keeping
  `ci.yml`'s required checks cheap meant zero CI coverage for the gated
  module, non-network unit tests included, so a stale `bench/corpus.toml`
  pin (URL moved, checksum drifted) would have surfaced only when an
  experiment run needed the real corpus. Designed and locally verified by
  the heartbeat in issue #231; landed by the BDFL because
  `.github/workflows/` paths need `GH_ADMIN_TOKEN` (issue #24). `fmt` is
  deliberately absent from the job: rustfmt formats by syntax, not active
  `cfg`s, so `ci.yml`'s default-feature check already covers the module's
  formatting. | Re-verified before landing, not restated from the issue:
  clippy clean, 111/111 tests pass including the real-network smoke test
  (the suite has grown from the issue's 62 since it was filed), doc build
  clean. The first scheduled run is the end-to-end proof of the YAML
  itself; a red run there is the alarm doing its job. | No bpb deltas:
  CI-coverage infrastructure, `kind: "patch"` in `progress.jsonl`.
  Remaining S1-D2/S2-D1 scope after this: the CI baseline gate's workflow
  wiring and real Silesia finals numbers (throughput-bound, per S2-D1).
- S2-A46 | ACCEPTED | Fourth slice of ROADMAP M3's second standing lead
  (S1-P2, btultra2-class parse): closes the gap S2-A44 measured and named
  as remaining scope — `nice_len` bounded how many candidates
  `lz::BinaryTreeMatchFinder::insert_and_find` visited, but not the cost
  of scanning any one of them, so the issue #179 fixture (200,000 bytes of
  one repeated value) still cost a full `MAX_MATCH_LEN`-length
  `suffix_common_len` scan on its very first candidate. `suffix_common_len`
  gained a `limit` parameter (`max_len = ....min(limit)`), and
  `insert_and_find` now passes its own `nice_len` as that limit instead of
  only checking `best_len < nice_len` between candidates. Sound for the
  same reason S2-A43's `start` bound is: a truncated scan still reports a
  real, verified common length, just possibly short of the true one — the
  struct's own docs already frame `nice_len` as "good enough, stop
  looking," and this extends that trade from "stop looking at more
  candidates" to "stop paying to confirm this one further," the same
  trade a small `max_depth` already makes over candidate count. On a
  repeated-byte run every candidate's capped scan now reaches `nice_len`
  immediately, so the walk stops after exactly one candidate instead of
  paying a second `MAX_MATCH_LEN`-length scan per position. | 2 new
  tests: `binary_tree_nice_len_caps_reported_length_when_true_match_is_longer`
  (a 300-byte repeated-'x' run with `nice_len` 50 must report length 50,
  not the true 299 — the correctness half, that the cap is honored, not
  just fast) and
  `binary_tree_nice_len_bounds_per_candidate_scan_cost_on_repeated_byte_run`,
  the issue #179 fixture itself run directly against the standalone finder
  with `nice_len` 128, asserting under 5s. All five root CLAUDE.md gates
  clean; `binary_tree_matches_brute_force` (nice_len `MAX_MATCH_LEN`,
  where the new `limit` is a no-op) still passes unchanged, the
  correctness guard for the unbounded case. | **Measured, not assumed**:
  the new issue #179 fixture test completes in ~0.11s in an unoptimized
  debug build (~0.04s release), against S2-A44's own measurement of 32.9s
  for `nice_len` alone on the identical fixture — roughly a 300x
  reduction, and comfortably inside the 15s budget `dp_round`'s existing
  regression guard (`optimal_roundtrip_long_run_of_one_repeated_byte_stays_linear`)
  enforces once this finder is wired in. No bpb measurement: still not
  wired to any parse pass (this measures the standalone finder directly,
  not through `dp_round`, which still uses `MatchFinder`'s hash chain) —
  `progress.jsonl` records this as `kind: "patch"` with null bpb deltas,
  same as S2-A42 through S2-A44. **Does not yet re-attempt S2-R2's swap**:
  this closes the per-candidate-cost half of the gap S2-A44 named, but
  `dp_round`'s `carry` reuse still cannot skip `insert_and_find`'s call
  entirely on a long run the way it skips `MatchFinder::find_best` — every
  position still pays one bounded-now-but-nonzero `O(nice_len)` call, and
  `dp_round` would need a `nice_len` choice of its own (currently nothing
  in `dp_round` passes one) plus window eviction (still absent from
  S2-A42) before the wiring slice is worth re-attempting. Remaining S1-P2
  scope: pick a `nice_len` for `dp_round`'s use of this finder, add window
  eviction, add per-position adaptive prices (the DP price table is still
  frozen per round), then re-attempt S2-R2's swap and measure a real bpb
  delta on sqlite/json/jsonl-shaped data, S1-P2's named target.
- S2-A47 | REJECTED (process, not ratio) | Re-attempted S2-R2's swap per
  S2-A46's own remaining-scope note: `dp_round` called
  `finder.insert_and_find(i, MAX_TREE_DEPTH_OPTIMAL=640,
  NICE_LEN_OPTIMAL=128)` every position in place of `MatchFinder::insert`
  + a carry-skipped `find_best`, `MAX_TREE_DEPTH_OPTIMAL` held equal to
  the retired `MAX_CHAIN_TRIES_OPTIMAL` so the measurement isolated the
  finder swap, same methodology as S2-R2. Measured, not assumed: `cargo
  x check` clean; `cargo test --all-targets` green including the issue
  #179 regression guard S2-R2 broke (budget 15s, measured 1.06s debug /
  0.10s release, S2-A46's `nice_len` scan cap doing exactly the job it
  was built for); `bench::baseline` (11 train cases) net **-0.05376
  b/B** (`x86_dense_code` alone worsened, by +0.00016, inside
  `TOLERANCE_BITS` 0.02 but not literally zero-regression); sealed-only
  kinds `access_log` **-0.00016**, `gradient_image` unchanged. These
  numbers reproduce S2-R2's (it85) train/val deltas bit-for-bit, because
  `nice_len=128` never actually truncates a match on any of these
  generators — only the previously-unbounded per-candidate scan cost
  changed. Not S1-P2's named target either way: `json_records` and
  `sqlite_like_records` moved by -0.00064 and 0 respectively, the win is
  almost entirely `entropy_ladder_h1`/`h2` and `markov_h8_2_trap`.
  **Not merged, and not rejected on the merits**: `tests/golden.rs`'s
  `fixtures_decode_and_reencode_to_the_pinned_frame` fails, because
  `compress()`'s token choices changed, and its own message requires a
  `FORMAT_VERSION` bump + ADR (CLAUDE.md hard rule 5) to fix. This
  change touches no frame layout, method byte, or model semantic hard
  rule 5 names — `codec::decode` is byte-for-byte unchanged and a
  pre-change frame still decodes identically — so bumping the version
  for it would be the first bump ever for a purely encoder-side parse
  heuristic (0→1 and 1→2, ADR-0026/ADR-0028, were both genuinely
  decode-visible). Editing the golden pin to narrow its scope in the
  same PR that benefits from the narrowing is exactly the "don't grade
  your own claim" hazard hard rule 3 names, so this stopped instead of
  either bumping the version on its own authority or touching the test.
  Ruling requested: issue #290. Candidate code (the `dp_round` wiring,
  `MAX_TREE_DEPTH_OPTIMAL`, `NICE_LEN_OPTIMAL`) reverted in full, same as
  S2-R2; `BinaryTreeMatchFinder` itself (S2-A42/S2-A46) is unaffected.
  Remaining S1-P2 scope, once issue #290 resolves: land this wiring
  (with or without the format ceremony, per the ruling), then window
  eviction and per-position adaptive prices, still untouched from
  S2-A42.
- S2-A48 | ACCEPTED | Landed S2-A47's identical `dp_round` wiring: issue
  #290's ruling resolved between S2-A47 and this slice (`tests/golden.rs`,
  #292/#293) — an encoder-only change (`decode` byte-for-byte unchanged)
  regenerates the current-version golden fixture instead of needing a
  `FORMAT_VERSION` bump, so the sole blocker is gone. `dp_round` now
  builds a `BinaryTreeMatchFinder` and calls `insert_and_find(i,
  MAX_TREE_DEPTH_OPTIMAL, NICE_LEN_OPTIMAL)` every position in place of
  `MatchFinder::insert` + the `carry`-skipped `find_best` the deleted
  `next_match_candidate` wrapped; that wrapper and the normal-match
  `carry` variable are deleted outright rather than kept dead, since
  `insert_and_find`'s fused insert+search leaves nothing for a
  skip-the-search cache to skip (`rep_carry`, the separate rep-candidate
  cache, is unaffected and still runs every position). Measured fresh
  rather than trusted from S2-A47's record (`compression-experiment`
  skill, sealed-set discipline): `cargo run -p mothergod-bench --release
  --bin baseline_gate -- check` against a `git stash`-restored pre-change
  build reproduced S2-A47's train numbers bit-for-bit (net **-0.05376
  b/B** across `bench::baseline`'s 11 cases: `entropy_ladder_h1` -0.02912,
  `h2` -0.01200, `json_records` -0.00064, `markov_h8_2_trap` -0.01216,
  `x86_dense_code` +0.00016 worse — inside `TOLERANCE_BITS` 0.02 — every
  other case flat); a standalone throwaway binary (`bench/src/bin/
  measure_sealed_tmp.rs`, deleted before landing) measured the two
  sealed-only kinds the same way, before/after the same stash: `access_log`
  **-0.00016**, `gradient_image` unchanged, also bit-for-bit against
  S2-A47. `bench/baseline.json` updated to the new numbers (`baseline_gate
  -- write` then `cargo x fmt`) so this improvement is the regression
  floor going forward, not just a one-time measurement. `cargo test
  --all-targets`: 158 lib tests green including the issue #179 guard
  (unmeasured this slice; S2-A47 measured 1.06s debug/0.10s release
  against the same 15s budget, and nothing touching the bounded cost
  changed). `tests/golden.rs`'s re-encode pin failed as expected
  (`compress`'s token choices changed, 63 bytes vs the prior 62); the
  pre-change `v2-lz-repeated-text` pair moved to `tests/golden/superseded/`
  unchanged (still decode-checked, forever) and the pair in `tests/golden/`
  regenerated from the new `compress()` output via a second throwaway
  binary (`bench/src/bin/regen_golden_tmp.rs`, also deleted before
  landing) — `codec::decode` itself untouched, so `superseded_fixtures_still_decode`
  and the main fixture's own decode assertion both stay green. Not
  S1-P2's own named target even now: the win is still almost entirely
  `entropy_ladder`/`markov_h8_2_trap`, `json_records` moved a fraction of
  its own deficit and `sqlite_like_records` didn't move at all — real
  progress on that target needs the window eviction and per-position
  adaptive prices S2-A42 deferred, unchanged by this slice. Remaining
  S1-P2 scope: those two, still.
- S2-A49 | ACCEPTED | Closed the window-eviction half of S1-P2's
  remaining scope, unchanged since S2-A42:
  `BinaryTreeMatchFinder::insert_and_find`'s walk now evicts a candidate
  the instant its distance exceeds `WINDOW`, instead of continuing to
  link it into the less/greater chains and descend into its own
  children (only filtered at report time, as before). Proved safe
  before landing, not just tested: a node's `left`/`right` fields are
  written exactly once, at its own insertion, from whatever the
  bucket's tree held at that moment — strictly older positions only —
  so the walk's visited positions are provably a strictly decreasing
  sequence and the first out-of-window node's *entire* remaining
  subtree is also out-of-window; cutting there drops that subtree from
  the bucket for good; nothing re-links it once `head[h]` moves to a
  newer root. Because in-window candidates are always visited before
  any out-of-window one (same monotonic property), no previously
  reported match can ever become unreported: this is a pure
  tree-walk-cost fix, not a ratio change, closing the doc comment's own
  complaint that "long inputs pay unbounded tree-walk cost for buckets
  `WINDOW` cannot use." 2 new tests: an exact-boundary check (distance
  == `WINDOW` still reported, `WINDOW` + 1 never is) and a structural
  one that walks every position still reachable from a bucket's root
  after the eviction and asserts the stale one is gone, not merely
  excluded from the return value — the second fails against the
  pre-fix code (the old root gets linked into the new root's child
  regardless of distance). | `cargo x check` clean; the issue #179
  speed guard and `cargo run -p mothergod-bench --release --bin
  baseline_gate -- check` (11 cases) both stay green with **no bpb
  change**, exactly as predicted — no generator or golden fixture in
  this crate exceeds `WINDOW` (2^20 bytes) yet, so the new code path is
  untouched by any existing measurement; `research/README.md`'s
  capability-patch rule applies (null deltas, no champion to diff
  against). | Remaining S1-P2 scope: per-position adaptive prices,
  still untouched from S2-A42.
- S2-A50 | ACCEPTED | First slice of S1-P2's other remaining gap
  (per-position adaptive prices, untouched since S2-A42): `PriceCounts`
  gained `observe(token, prev_byte)` (left main in #1747), bumping one
  already-decided token's counts, factored out of `tally`'s per-token match arm (`tally`
  now calls it in a loop; identical behavior, proven by a dedicated
  test rather than assumed from the refactor). Standalone, not yet
  called from `dp_round`: the DP's forward pass processes positions in
  strictly increasing order and every relax edge moves strictly
  forward, so by the time the loop reaches position `i`, `dp[i]` is
  already final — nothing at or after `i` can still improve it. That
  means the move that finalized `dp[i]` could legitimately feed a
  running price table as the loop advances, which is what "per-position
  adaptive" means; `tally` cannot do this because it only ever replays
  a *complete* token sequence handed to it after the fact, so it cannot
  sit inside `dp_round`'s own loop. Wiring that observation loop into
  `dp_round` — deciding how often to re-derive `PriceTable` from the
  running `PriceCounts` (every position is affordable in isolation, a
  fixed-size ~4,200-entry rebuild each time, but not amortized over a
  multi-megabyte input at every byte) and re-measuring bpb — is the
  next slice, deliberately deferred: same standalone-primitive-first
  order `BinaryTreeMatchFinder` (S2-A42) and `Sse` (S2-A40) shipped in,
  chosen here to avoid touching `dp_round`'s hot loop, the golden
  fixture, or the issue #179 speed guard in the same change that
  introduces a new, unverified DP behavior. | 6 new unit tests: `observe`
  on a literal bumps exactly its `(context, byte)` cell and nothing
  else, both with a real preceding byte and at stream start (`None`
  context, matching `tally`'s own `pos > 0` check); `observe` on a
  `Match` bumps length and offset only; `observe` on a `Rep` bumps
  length and `rep` only, not offset; repeated `observe` calls
  accumulate; and a direct comparison of `tally`'s output against
  driving `observe` one token at a time from outside (the shape a
  future caller would use) on the same sequence, asserting identical
  counts. `cargo x check` clean; `baseline_gate check` unaffected (11
  cases, no regression) since `dp_round`/`parse_optimal` are untouched.
  | No bpb measurement: `observe` is not called from any parse pass, so
  there is no champion to diff against — `progress.jsonl` records this
  as `kind: "patch"` with null bpb deltas, same reason as S2-A40/S2-A42.
  Remaining S1-P2 scope: wiring the observation loop into `dp_round`
  and measuring a real bpb delta on sqlite/json/jsonl-shaped data,
  S1-P2's named target, still unmoved by every slice so far.
- S2-A51 | REJECTED, see S2-R3 | Tenth slice of S1-P2's remaining scope:
  wired S2-A50's `PriceCounts::observe` into `dp_round`'s forward pass: a
  running price table, rebuilt from the observed counts every 4,096
  finalized moves, replacing the round's single frozen `PriceTable`. Net
  train effect ~−0.050 b/B across `bench::baseline`'s 11 cases, but the
  sealed split regressed on `access_log` (+0.0178 b/B): corpus policy's
  accept rule requires no validation regression, so this fails regardless
  of the net number, and the named target (`json_records`,
  `sqlite_like_records`) did not move favorably either. Full mechanism and
  the `PRICE_REBUILD_INTERVAL` sweep that ruled out an undertuned cadence:
  S2-R3. Remaining S1-P2 scope: an observation rule limited to tokens that
  survive to the final backtrace, not every position's locally-finalized
  move, the actual named sqlite/json/jsonl target, still unmoved by every
  slice so far.
- S1-P1 | RESOLVED 2026-08-29, closed by S2-A60 (`FORMAT_VERSION` 3,
  ADR-0038) | SSE (secondary symbol estimation), oldest standing lead —
  wired behind the literal mixer's binary decomposition
  (`bittree::encode_symbol_sse`/`decode_symbol_sse`, keyed by
  `bittree::sse_context`, refining the six-expert mixer's own blended
  probability at each of the 8 chained binary decisions instead of a lone
  counter). Net train **-0.36736 b/B**, both sealed kinds (`access_log`,
  `gradient_image`) improved, one case (`entropy_ladder_h6`) regressed
  inside the accepted trade. S2-R1's earlier attempt (an SSE stage over
  the flag model's lone order-0 `is_copy` counter) had failed for lack of
  a compound estimate to calibrate; that was the fix. Not the lead's
  originally-named target in a directly measured sense — the five zstd
  text holdouts are held-out finals, never inside the experiment loop
  (`research/corpus/POLICY.md`). Full mechanism, numbers, and the five
  slices that built it (S2-A40/S2-A41/S2-A58/S2-A59/S2-A60): S2-A60's own
  entry below.
- S1-P2 | EXHAUSTED 2026-09-22, closed by S2-R15 (pricing: S2-R3, S2-R5;
  search quality: S2-R10; field-class modeling: S2-R15) | btultra2-class parse: binary-tree match finder with exact
  price feedback + per-position adaptive prices (ours were frozen per round).
  Targets sqlite/json/jsonl residue. First slice: S2-A42 (standalone
  binary-tree match finder, not yet wired). Second slice, wiring it
  straight into `dp_round` in place of the hash-chain `MatchFinder`: tried
  and rejected, S2-R2 — won on ratio (net train −0.054 b/B, no case
  regressed) but broke the issue #179 speed guard, because
  `insert_and_find` fuses insertion with search so `dp_round`'s `carry`
  can no longer skip the walk on a long run, and S2-A42 deliberately
  deferred the length-prefix-reuse optimization that would keep each
  comparison cheap regardless. Third and fourth slices narrowed but did not
  close that gap: length-prefix reuse (S2-A43, real ~3.5x on near-duplicate
  data, no measurable effect on the issue #179 fixture itself, since every
  candidate ties and lands on the same side there) and a `nice_len` early
  exit (S2-A44, real ~3.3x on the same near-duplicate shape, also no effect
  on the fixture — `nice_len` bounds candidates visited, not the cost of
  scanning the one candidate a repeated-byte run always finds first).
  Fifth slice, S2-A46: closed that per-candidate-cost gap directly by
  having `nice_len` also bound `suffix_common_len`'s own scan (a `limit`
  parameter), not just the between-candidate check — the issue #179
  fixture (200,000 bytes of one repeated value) run directly against the
  standalone finder dropped from S2-A44's measured 32.9s to ~0.11s
  (`nice_len` 128), a ~300x reduction, at the cost of reporting a
  candidate's match as exactly `nice_len` long when the true run is
  longer. Sixth slice, S2-A47: re-attempted S2-R2's swap with
  `nice_len=128` — this time the issue #179 guard passes (1.06s debug /
  0.10s release) and the ratio win reproduces S2-R2's exactly (train
  -0.05376 b/B, sealed access_log -0.00016/gradient_image unchanged; not
  actually on the named sqlite/json/jsonl target — the win is almost
  entirely `entropy_ladder`/`markov_h8_2_trap`). Blocked on process, not
  ratio or speed: failed `tests/golden.rs`'s re-encode pin, which at the
  time wanted a `FORMAT_VERSION` bump + ADR for any `compress()` output
  change at the current version, even though this one touched no frame
  layout, method byte, or model semantic CLAUDE.md hard rule 5 actually
  names. Ruling requested rather than decided unilaterally: issue #290,
  resolved (`tests/golden.rs` now regenerates the current-version fixture
  for an encoder-only change instead). Seventh slice, S2-A48: landed the
  identical wiring under that ruling — pre-change `v2-lz-repeated-text`
  moved to `tests/golden/superseded/`, current pair regenerated, numbers
  reproduce S2-A47 bit-for-bit. Eighth slice, S2-A49: closed the window-
  eviction half of the remaining scope — `insert_and_find` now evicts a
  candidate's entire remaining subtree the instant its distance exceeds
  `WINDOW`, proven (not just tested) to never change a reported match,
  since the walk's visited positions are strictly decreasing. Ninth
  slice, S2-A50: standalone primitive for the other half — `PriceCounts`
  can now be fed one already-decided token at a time (`observe`), not
  just replayed from a complete sequence (`tally`) — still not called
  from `dp_round`. Tenth slice, S2-A51/S2-R3: wired that observation loop
  into `dp_round`'s forward pass, rebuilding the price table from the
  running counts every 4,096 finalized moves. Rejected: a real sealed-
  validation regression (`access_log` +0.018 b/B), and the named target
  didn't move favorably either: the net train win was, again, entropy-
  ladder/markov statistical convergence, not sqlite/json/jsonl structure
  (the same shape S2-A47 already flagged once). Eleventh slice, S2-A56:
  a third `dp_round` round (own entry has the numbers), a different
  thread from the intra-round pricing question this scope note is about
  — S1-P2's remaining scope stayed the observation rule below throughout.
  Twelfth slice, S2-R4: a fourth `dp_round`, same shape as S2-A56,
  rejected on a small but real sealed regression, also not this thread.
  Thirteenth slice, S2-R5: tried the
  exact rule S2-R3 named as its remaining scope (observe only tokens
  that survive a backtrace, not every locally-finalized move),
  approximated as a checkpointed backward walk over `state.parent`
  rather than every relax candidate. Also rejected: the same
  `access_log` regression class, smaller (+0.00256) but still present,
  and removing S2-R3's diagnosed candidate-noise source did not fix it,
  pointing at a recency bias in what a partial file prefix's counts
  represent instead. Intra-round adaptive pricing has now failed on two
  different, deliberately-chosen observation rules; the next attempt, if
  any, is not a third variant of the same idea. Fourteenth slice, S2-R10:
  answered the differently-shaped question this entry itself posed —
  whether the match finder's *search quality* (`NICE_LEN_OPTIMAL`,
  `MAX_TREE_DEPTH_OPTIMAL`, both frozen at their issue-#179-speed-guard
  values since S2-A46/S2-A48 and never independently tested as ratio
  levers) rather than pricing was the unmoved target's real bottleneck.
  Rejected: raising either constant, alone or measured up to a 4,000,000-byte
  scale on `json_records`/`sqlite_like_records` directly, changed the
  compressed output by at most one byte, because neither bound ever binds
  on this target's own structure (fixed 20-byte rows, short inter-digit
  literal runs) — the parse already sees every candidate worth seeing at
  the current values. Full mechanism and numbers: S2-R10's own entry.
  Remaining S1-P2 scope: unclear, more so than before — both the
  intra-round pricing angle (S2-A51 through S2-R5) and now the
  match-finder search-quality angle (S2-R10) are closed on this evidence.
  What's left is either a modeling primitive that reaches structure a
  binary-tree parse cannot (e.g. a schema-aware/typed-field literal model,
  in the spirit of S1-P5's per-column direction but for pre-transpose or
  mixed-type records) or accepting that sqlite/json/jsonl residue sits
  near this architecture's ceiling absent one. Fifteenth slice, S2-A99:
  took that remaining scope's own first branch — a standalone primitive
  for a schema-aware/typed-field signal, the same "first slice, not yet
  wired" shape every other lead opened with (S2-A42, S2-A57, S2-A61,
  S2-A64). `fieldtype::FieldState`/`FieldClass`/`field_bank`: a rolling
  state machine over JSON-shaped syntax (quote-toggling with
  backslash-escape absorption, then digit/structural/whitespace/text
  classification of the byte outside any open string) that answers "what
  kind of field is this byte in" without the fixed stride
  `column::column_of` needs `transpose::encode` to have already imposed —
  the "for pre-transpose or mixed-type records" half of this entry's own
  framing, since JSON/JSONL/sqlite-dump row-major bytes carry no such
  stride. Standalone: proven only by 17 unit tests (a realistic JSON
  record byte-by-byte, escape/double-escape edge cases, the bank space
  bound), not measured against `bench::baseline` and not blended into
  `Literal`'s mix. Remaining S1-P2 scope, at the time: the ideal-cost
  pairing `S2-A69`'s methodology used for the column expert's own
  equivalent question — blend a field-class-keyed eighth expert into the
  shipped six under `sqlite_like_records`/`json_records` and the sealed
  set, before any real wiring — still unbuilt. Sixteenth slice, S2-R15:
  built and measured that pairing. Rejected: a sealed-only-kind regression
  (`gradient_image` +0.001598 b/B), despite train improving both named
  targets and the other sealed-only kind (`access_log`) also improving —
  numbers and mechanism in S2-R15's own entry. Remaining S1-P2 scope: back
  to unclear, the same shape this entry's own fourteenth-slice note
  already reached — both the pricing angles (intra-round and match-finder
  search-quality) and now the field-class modeling angle are closed on
  this evidence; what is left is either a different modeling primitive
  entirely or accepting that sqlite/json/jsonl residue sits near this
  architecture's ceiling absent one.
- S1-P3 | EXHAUSTED 2026-09-25, closed by S2-R22 (every named branch, S2-R6
  through S2-R22, failed) | PPM-style escape for literal contexts (see S1-R4). First
  slice: S2-A57 (standalone `Ppm` primitive, PPM Method C escape pricing,
  not yet wired), whose own module doc named three candidate fallback
  targets: order-0, one of `Literal`'s other five experts, or a fresh
  dedicated table. Second slice, S2-R6: measured the first (order-0, the
  mixer's one non-context-keyed bank) via an ideal-cost pairing, before
  committing to a real wiring. Rejected: net regression on
  `bench::baseline` (+0.0458 b/B train average, a severe `gradient_image`
  sealed regression), worst on data where a byte's likelihood genuinely
  depends on context — `markov_h8_2_trap` and every structured generator
  tested — which order-0's global marginal cannot represent; also ruled
  out the second candidate on the reasoning that a context-specific bank
  is exactly as likely to be sparse as whichever one is escaping. Third
  slice, S2-R16: measured the third and last named candidate, a fresh
  dedicated 16-context table keyed on the previous byte's high nibble,
  the same before-wiring ideal-cost-pairing methodology. Rejected too, on
  a different failure shape: train net *regressed* (+0.0348 b/B) even
  though both sealed-only kinds improved this time (`gradient_image`
  −0.1517, the exact case order-0 hurt worst), and S1-P3's own named
  target `sqlite_like_records` moved the wrong direction again, further
  than order-0's own miss. Mechanism: this fallback target genuinely
  fixes order-0's own blind spot (coarse, but not zero, context), but its
  own rescale-onto-bank-total step drifts a genuinely-unobserved symbol's
  floor away from 1 whenever a bank's total diverges from the fallback
  table's own (which ordinary training does, at different rates per
  expert), costing the most on exactly the fixed-record/short-period data
  this project's generators exist to probe. Full numbers and mechanism:
  S2-R16's own entry. Remaining scope, at the time: all three of
  `src/ppm.rs`'s own named fallback candidates were tried and rejected,
  the same "unclear, no further named branch" shape S1-P2 reached after
  its own repeated rejections; what was left was either a substitution
  rule that needs no cross-table rescaling, or accepting the ceiling.
  Fourth slice, S2-R17: built exactly that substitution rule, reviving
  `NibbleFallback` (S2-R16's own 16-context table) with a mechanism that
  never rescales a probability onto another table's total at all, instead
  of S2-R16's "convert to an effective frequency, rescaled onto the
  target bank's own total" rounding step. Rejected anyway, on nearly the
  same shape S2-R16 reached: train net regressed (+0.0278 b/B, 5
  improved, 6 regressed, the same split count as S2-R16), both
  sealed-only kinds improved, and the same three fixed-record/
  short-period generators (`interleaved_audio16`, `sqlite_like_records`,
  `x86_dense_code`) regressed worst. Full numbers and mechanism: S2-R17's
  own entry. Remaining scope: every substitution mechanism this doc's own
  module named, or S2-R17 could construct, rescale-based and
  rescale-free alike, now fails on the same data, for what looks like the
  same underlying reason: not a rounding artifact specific to one
  mechanism, but the six-expert mixer's own adaptive weights, tuned to
  expect an honest Laplace floor from a sparse expert, mishandling
  whatever a foreign substitute reports in its place instead (S2-R17's
  own entry names this the likely mechanism, itself untested). What is
  left, if anything, is a fallback that never enters the six-expert
  mix's per-expert floor at all: an escape event priced and blended as a
  separate, eighth expert-like signal, the same additive (not
  substitutive) architectural shape S1-P5's column expert used, or
  accepting that this lead's ceiling, absent one, sits where S1-P2's own
  repeated-rejection shape already landed. Fifth slice, S2-A100: built
  exactly that additive shape and it worked. `PpmExpertState`
  (`src/literal.rs`) wraps one `Ppm` table per bank, keyed the same
  coarse way `NibbleFallback` was (previous byte's high nibble, 16
  contexts, deliberately reused to isolate the mechanism question from
  the keying question S2-R16/S2-R17 already answered), plus its own
  mixing weight, blended into the mix as a genuinely new term via
  `Literal::mix_ppm`/`update_ppm_expert` — never written into any of the
  six real experts' own banks or totals, unlike every prior slice here.
  Measured the same before-wiring ideal-cost pairing S2-R16/S2-R17 used:
  train net **-0.005530 b/B** (8 of 11 cases improved; `markov_h8_2_trap`
  -0.038598, `interleaved_audio16` -0.007128, `x86_dense_code` -0.005872,
  `json_records` -0.003686 led; `entropy_ladder_h8` +0.000861,
  `base64_wrapped` +0.000031, and S1-P3's own named target
  `sqlite_like_records` +0.000944 were the three regressions, all an
  order of magnitude or more smaller than any regression in
  S2-R6/S2-R16/S2-R17). Sealed: `access_log` **-0.006145**,
  `gradient_image` **-0.176711** — both improved, `gradient_image` by the
  widest margin of any S1-P3 slice measured so far (the same case every
  substitution mechanism helped most when it helped at all, S2-R6/S2-R16/
  S2-R17). Corpus policy's accept rule (train improvement AND no
  validation regression) passes outright. **Accepted.** Mechanism: a
  `Ppm` bank starts every symbol at frequency 0, so on data where its
  16-context key carries no real signal (`entropy_ladder_h8`) it stays
  sparse and contributes near-zero mass everywhere rather than a
  confidently-wrong one (`JOURNAL` S2-R6's order-0 substitution and
  S2-R16/S2-R17's `NibbleFallback` substitution both went the other way:
  a Laplace-smoothed or rescaled substitute injects a specific, often
  wrong, non-zero value straight into an existing expert's own floor).
  More fundamentally, this slice never touches an existing expert's own
  reported estimate at all: the six real experts keep reporting their own
  honest numbers exactly as `Self::update` already calibrates their
  weights to expect, and the new expert's own weight is free to fall
  toward zero wherever it is unhelpful, the same "mixer discounts what
  doesn't help" mechanism `JOURNAL` S2-A69's column expert and S2-A76's
  SSE-survival follow-up both used to explain their own worst case
  merely breaking even. That is the structural difference from every
  rejected substitution in this lead: S2-R17's own diagnosis named the
  six-expert mixer's weights as "tuned to expect an honest Laplace floor
  from a sparse expert, mishandling whatever a foreign substitute reports
  in its place instead" — an additive slot never puts a foreign number in
  another expert's place, so that mishandling has nothing to act on.
  `research/progress.jsonl` it158. Remaining S1-P3 scope, at the time:
  the real wiring slice — a `Method`/`FORMAT_VERSION` bump and an ADR
  (hard rule 5), decode support for every earlier version, and a
  real-bitstream measurement through `mothergod::compress`/`decode`, the
  same shape S1-P5's own `ADR-0046` took after S2-A69's pre-SSE accept —
  plus the still-open, deliberately deferred SSE-interaction question
  S2-A76 asked for the column expert (does this win survive
  `encode_sse`'s calibration stage): both untested for this expert.
  Sixth slice, S2-R18: asked exactly that SSE-interaction question, and
  found the opposite answer S2-A76 found for the column expert — the
  train win flips to a net regression (+0.002604 b/B, 3 of 11 improved,
  `interleaved_audio16` regressing 2-3 orders of magnitude worse than
  every other case) once the additive PPM contribution is calibrated
  through a tree-position-only SSE key, even though both sealed-only
  cases still improve, at roughly a quarter to a half of S2-A100's own
  pre-SSE margin. Rejected on the train side of corpus policy's accept
  rule. Mechanism: S2-A76's own tree-position-only SSE key helped a
  dense, systematic signal (every byte carries a column identity) but
  cannot distinguish "PPM bank silent" from "PPM bank active," so it
  blends two very different `cum7` shapes into one calibration
  trajectory per node, diluting exactly the sparse, intermittent signal
  that makes the additive expert work pre-SSE. Full numbers and
  mechanism: S2-R18's own entry. Remaining S1-P3 scope, at the time: the
  real wiring slice alone — a `Method`/`FORMAT_VERSION` bump, an ADR,
  decode support for every earlier version, and a real-bitstream
  measurement — with the SSE-interaction question now closed (negative): a
  real wiring slice should expect roughly S2-A100's own pre-SSE margin, not
  S2-R18's smaller post-SSE one. Seventh slice, S2-R19: built that real
  wiring (`Literal::encode_ppm`/`decode_ppm`, plain non-SSE bittree,
  matching the configuration S2-A100's own ideal-cost pairing measured) and
  found the prediction false: real-bitstream train net **+0.140771 b/B**
  (five improved, all `entropy_ladder`; six regressed, every structured
  case, led by `interleaved_audio16` +0.383680), a regression two orders of
  magnitude larger than S2-A100's own pre-SSE ideal-cost estimate ever
  suggested. Mechanism, isolated directly: the regression is not PPM's own
  contribution (small and net-positive in isolation) but the loss of
  `encode_sse`'s SSE calibration on the six real experts themselves, which
  `ideal_cost_bits`'s direct-N-ary-division accounting (S2-A100's own
  "baseline" side) never modeled — the *only* real coding path this
  format's decoder ever drives for a 256-symbol literal is bittree's binary
  decomposition, and skipping its SSE stage costs far more than any
  additive expert can recover, on precisely the structured data classes
  this lead exists to help. The one calibrated real-wiring configuration
  (an independent SSE table, S2-R18) was already rejected on the same train
  side, more mildly. With both real-coding configurations this lead can
  name now rejected, S1-P3 reaches the same "unclear, no further named
  branch" state S1-P2 reached: `PpmExpertState`/`Literal::mix_ppm`/
  `update_ppm_expert`/`ideal_cost_bits_ppm_expert_pair` (S2-A100) stay on
  `main`, accepted and unwired, an ideal-cost-only primitive — real-
  bitstream wiring costs more than it saves under every coding
  configuration measured so far (that apparatus left main in #1401,
  dc62137 ("deslop: delete the unwired PPM expert, ppm.rs and its pricing
  pair")). A future slice needs a coding mechanism
  this lead has not yet named, not another substitution or calibration
  variant on the ones already tried. Full record and numbers in S2-R19's
  own entry. Eighth slice, S2-R21: tried the coding mechanism `JOURNAL`
  S2-L1 itself named as this lead's own remaining scope — give SSE
  calibration the "is this expert active" axis a single tree-position-only
  key cannot express. **Rejected**, on the same train-side failure S2-R18
  hit (train net +0.002608 b/B, matching S2-R18's own numbers to within
  measurement noise): the only decoder-visible activity signal is
  bank-level and near-permanent under this architecture (every one of
  `PpmExpertState`'s 16 banks warms up within the first few dozen bytes of
  any real file and stays warm for the rest of it), not the per-symbol
  signal S2-R18's own postmortem actually meant. Closing this lead needs
  either a bank scheme with enough contexts that "warm" stays meaningfully
  rare (untried, and in tension with S2-R16/S2-R17's own finding that a
  coarse key is what let the additive shape work at all) or a coding
  mechanism S1-P3 has not yet named. Full record and numbers in S2-R21's
  own entry. Ninth slice, S2-R22: tried exactly that — a coding mechanism
  rather than another PPM-expert calibration variant, widening the
  literal mixer's one SSE table with a second, independent axis
  (`bittree::sse_context_matchbyte`) instead of adding a ninth mixer
  expert (S1-P8's S2-R20 already tried the identical LZMA matched-byte
  signal that way and it also failed on the sealed set). **Rejected**,
  same shape as every slice since S2-R16: a real, if small, sealed
  regression (`gradient_image` +0.011629 b/B) fails corpus policy's
  accept rule outright regardless of a net-improving train mean.
  `sqlite_like_records`/`json_records` (this lead's own named targets)
  both improved (-0.021786/-0.002850), confirming the underlying
  agreement-with-the-matched-byte signal is real on record-repeat data,
  same as S2-R20's own finding — but every other case measured
  regressed, mildly on the entropy ladder's higher points and
  `markov_h8_2_trap`, more on `interleaved_audio16`/`x86_dense_code`.
  Mechanism: tripling the SSE context count (255 to 765,
  `MATCH_STATES` = 3) triples how many bins must individually warm up
  before calibration earns its keep, an `S1-L4` richness/data tax paid
  again at a finer grain than S2-A60's own `entropy_ladder_h6` regression
  already showed for the plain SSE wiring; `gradient_image` pays it
  worst because its short matches/reps are largely incidental byte
  coincidences on a smooth noisy surface rather than genuine structural
  repeats (S2-R20's own diagnosis for the identical signal), so the
  "does the prefix agree" axis reports near-noise there specifically.
  The same sealed case sinks this signal under both a mixing mechanism
  (S2-R20) and a calibration mechanism (this slice), evidence the
  matched-byte signal itself, not the specific mechanism chosen to
  exploit it, is what is ill-suited to `gradient_image`'s structure.
  Candidate code (`lz::match_byte_at` and its three unit tests,
  `bittree::MATCH_STATES`/`SSE_CONTEXTS_MATCHBYTE`/`match_state`/
  `sse_context_matchbyte`/`walk_sse_matchbyte`/
  `ideal_cost_bits_sse_matchbyte` and their unit tests,
  `Literal::ideal_cost_bits_sse_matchbyte_pair` and its unit tests,
  `codec::SseMatchbyteCostSink`/`ideal_cost_bits_sse_matchbyte_experiment`
  and their unit tests, the scratch binary) was deleted in the PR that
  closes issue #756, per the `compression-experiment` skill's actual rule
  (a rejected candidate leaves whole, meaning departs; #752 misread
  "leaves" as "stays" and shipped it instead), except `walk_sse`'s own
  behavior-preserving extraction into `walk_sse_keyed`, which is
  infrastructure, not candidate-specific (bit-for-bit identical to its
  pre-slice body, every existing SSE test still exercises it unchanged),
  and stays. Every named branch S2-R6 through S2-R22
  has now failed at real-SSE-coding granularity; S1-P3 reaches the same
  "unclear, no further named branch" state S1-P2 reached.
  `research/progress.jsonl` it163.
- S1-P4 | LEAD | LZMA-class windows for large files (xz's remaining edge).
  Several Silesia finals (`mozilla`, `nci`, `samba`, `sao`, `webster`) are
  many times larger than `lz::WINDOW` (1 MiB), so long-range repeats past
  that distance are structurally invisible to the current parse regardless
  of how well it prices what it can see. First slice: S2-A61 (`window` a
  per-instance parameter on `BinaryTreeMatchFinder`, standalone, the wired
  parse still always passes `WINDOW` unchanged). Second slice, S2-A62: the
  `long_range_repeat` corpus generator S2-A61 flagged as possibly needed —
  places a byte-identical repeat at a caller-chosen distance, standalone.
  Third slice, S2-A63: ran the measurement the generator enabled — a
  window under the existing `2^21 - 1` offset-bucket ceiling costs zero
  format change (`bucket()` already covers it) and closes real bpb on a
  planted long-range repeat: train **-0.021443**, sealed **-0.021401**,
  agreeing to four decimal places. Fourth slice, S2-A65: closed the
  `parse_greedy` half of S2-A63's remaining-scope note — its hash-chain
  `MatchFinder` gained the same per-instance `window` parameter
  `BinaryTreeMatchFinder` got in S2-A61, via a new
  `parse_greedy_with_window` (left main in #1613); `parse_greedy` and the wired
  `parse_optimal_with_window` seed pass both still pass `WINDOW`
  unchanged, so nothing currently encoded moves. Fifth slice, S2-R7:
  answered that decision, rejected — despite a net-improving train mean
  (-0.007797 b/B, driven by incidental multi-megabyte-scale recurrence,
  not the Silesia-shaped structure this lead targets), both real sealed-
  only kinds regressed (`access_log` +0.000189, `gradient_image`
  +0.000092), the same "any real validation regression fails accept, net
  number or not" rule S2-R3/S2-R4 applied, on top of a real encode-time
  cost (1.05x-1.41x across every case measured). Remaining S1-P4 scope: a
  blanket `WINDOW` bump is closed off;
  what is left is either a content-adaptive trigger (grow only when a
  cheap pre-pass suggests recurrence past the current window exists, so
  the encode-time cost is paid only where the bpb win is real) or a
  deliberate large-file mode distinct from the default (ROADMAP M5 SPEED
  territory). Sixth slice, S2-A89: built the content-adaptive trigger's own
  first piece — `lz::likely_benefits_from_larger_window`, a cheap sampled
  detector, standalone, not yet wired to `parse_optimal`'s window choice.
  Seventh slice, S2-R9: measured the wiring decision S2-A89 left open —
  gate the window bump on the detector's verdict instead of applying it
  unconditionally — and rejected it: the detector both misses the exact
  scenario this lead targets and still lets through part of the sealed
  regression it exists to prevent. Remaining S1-P4 scope: the detector's
  fixed-position sampling needs replacing with content-defined anchor
  selection before this trigger is trustworthy, or the large-file-mode
  alternative, either still open. Eighth slice, S2-A91: built that
  replacement, `lz::likely_benefits_from_larger_window_content_defined`,
  standalone; proved directly that it closes the alignment blind spot
  S2-R9 found (a planted repeat off the fixed-stride grid is missed by
  the old detector and found by the new one, same test) but left the
  other half of S2-R9's rejection — incidental-collision false positives
  on densely-sampled real data — untested and open. Remaining S1-P4
  scope: answer the false-positive question (a longer anchor, or
  requiring agreement past `DETECTOR_ANCHOR_LEN`) before either detector
  is worth gating a window bump on, or the large-file-mode alternative,
  still open. Ninth slice, S2-A92: answered that question — built
  `lz::likely_benefits_from_larger_window_content_defined_confirmed`,
  requiring `DETECTOR_CONFIRM_LEN` (24) bytes past each anchor to also
  agree byte-for-byte before reporting `true`, which the exact S2-R9
  divergent-tail shape now fails while a real extending recurrence still
  passes. Tenth slice, S2-A93: did that wiring — `lz::
  parse_optimal_adaptive_window`, gated by the confirmed detector between
  `WINDOW` and `ADAPTIVE_WINDOW` (`2^21 - 1`) — and found the regression
  S2-R9 blamed on the detector was actually `parse_optimal_with_window`'s
  own seed pass staying bound to `WINDOW` regardless of the DP's search
  window; binding both to the same chosen window turned every previously
  regressing gated case into an improvement, closing both of S2-R9's
  failure modes for real. Eleventh slice, S2-A94: built the real-bitstream
  counterpart to `ideal_cost_bits_with_window`/`ideal_cost_bits_adaptive_window`
  (`codec::compressed_len_with_window`/`compressed_len_adaptive_window`;
  `compressed_len_with_window` and `ideal_cost_bits_with_window` left main
  in #1584, `lz::Reach` replacing them),
  still not wired to `encode_tokens` itself, so the next slice's
  real-bitstream measurement would not be flying blind on the
  ideal-vs-real coder gap ADR-0038 documents. Twelfth slice, S2-R11: used
  it to re-measure S2-A93's wiring decision for real, across every
  train-eligible kind this crate defines rather than S2-R9's own four —
  and rejected it: `Base64Wrapped(train)` regresses **+0.005874** b/B
  even though the confirmed detector fires on genuine, non-colliding far
  matches there, a third distinct failure mode neither S2-A91's nor
  S2-A92's fix addresses. Remaining S1-P4 scope: isolate why
  `Base64Wrapped`'s confirmed far matches net-lose before either
  tightening the detector with a fourth condition or accepting that
  closing this lead needs gating per-kind local-match density, not just
  a byte-content anchor; `parse_optimal_adaptive_window` (left main in
  #1298) stayed unwired from `compress`/`encode`. A window past
  `2^21 - 1` itself still separately needs `OFFSET_BUCKETS`/`bucket()` widened and a
  `FORMAT_VERSION` bump before it is measurable at all, which still
  leaves the Silesia finals named above (several 10s of MiB) out of
  reach regardless of any of this. Thirteenth slice, S2-A95: isolated
  the mechanism directly — 484 of the 1,529 far matches (32%) displace
  an active `Token::Rep` at the same position, and 463 of those 484
  (96%) are a genuine length win over the rep they replaced, not a tie
  or a shorter trade, ruling out "same length, needlessly pricier" and
  ruling out detector error (S2-R11 already confirmed the matches are
  real, non-colliding recurrences). The real driver is
  `relax_match_candidate`'s fixed bucket-20 distance tax (20 raw bits
  plus header, paid identically 1 byte or 1 MiB past `WINDOW`) against
  `relax_rep_candidates`' near-zero marginal cost for the same-slot
  continuation it displaces: a longer match is not automatically a
  cheaper one once it has to pay that tax instead of reusing a live rep.
  Remaining S1-P4 scope: a gate or price adjustment that accounts for
  what a far match displaces (an active rep, in particular) rather than
  only whether the detector confirms a real recurrence, or the
  large-file-mode alternative, still open. Fourteenth slice, S2-A96:
  standalone capability for the next question this scope note raised —
  `codec::compressed_len_with_seed_and_search_window` (left main in #1584) exposes the seed
  and search windows as independent parameters, the real-bitstream
  counterpart `parse_optimal_adaptive_window`'s own matched-window
  contract does not let through. Fifteenth slice, S2-R12: used it to
  re-test whether S2-R9's own rejected seed/search mismatch (a possible
  self-reinforcement fix, not this scope note's own displacement
  question) explains S2-A95's tax — rejected, it recovers roughly 73% of
  `Base64Wrapped(train)`'s loss but regresses both sealed-only kinds and
  still leaves a genuine ~0.0016 b/B residual, closing the seed-window
  lever for this lead. Sixteenth slice, S2-A97: standalone primitive for
  this scope note's own displacement question — `lz::best_active_rep_len`
  factors the per-slot carry-aware rep scan `relax_rep_candidates`
  already runs into a reusable query, the longest active rep continuation
  at a position, that `relax_match_candidate`'s eventual displacement-aware
  pricing needs before it can weigh a far match's fixed bucket-20 tax
  against what it would cost to keep extending a live rep instead; not
  yet called from `dp_round`. Remaining S1-P4 scope: wire it into
  `relax_match_candidate` behind a threshold (how much of a length edge a
  far match needs over the rep it displaces to earn its tax) and measure
  against S2-R12's own residual, or accept the large-file-mode
  alternative if no threshold clears every prior slice's per-case bar.
  Seventeenth slice, S2-R13: did that wiring and swept the threshold —
  rejected, `base64_wrapped`'s regression barely moved across the swept
  range while `access_log`'s already-accepted win eroded well before
  that; a length-only displacement gate cannot separate the two.
  Remaining S1-P4 scope: the residual needs a signal neither the
  seed-window lever nor a length-based gate used, plausibly how many
  future positions the displaced rep slot would still have served.
  Eighteenth slice, S2-A98: tested exactly that signal across every
  case this lead has an accept/reject verdict on — falsified, future
  service left on the table tracks no consistent relationship to
  accept/reject status (`access_log`'s accepted win leaves the least on
  the table, `json_records`'s accepted win leaves the most).
  Nineteenth slice, S2-R14: spent that last untried pricing angle:
  amortizing a fresh match's distance tax across the near-future reuses
  of the distance it introduces. Rejected, and hard: every cell of a
  4x3 parameter grid regressed every case, train mean +0.144495 b/B at
  the primary point and still +0.085804 at the gentlest, monotone in
  the discount. A token-mix diagnostic named the mechanism. The
  rebate double-counts a saving `relax_rep_candidates` already books
  where it actually occurs, so the DP buys mispriced fresh matches by
  spending the rep tokens that justified the discount (`json_records`
  match tokens 2.9x, rep-covered bytes 33,343 -> 19,621). That result
  also reframes the lead: S2-A95's asymmetry is correct accounting, not
  a defect, so the four slices since have been hunting a bug in a
  number that was never wrong. Remaining S1-P4 scope: no pricing or
  gating signal proposed for this lead since S2-R11 survives contact.
  What is left is the large-file-mode alternative (ROADMAP M5
  territory, a deliberate mode distinct from the default rather than a
  parse heuristic), or accepting that far-match residue on this data is
  not a pricing problem at all. Twentieth slice, S2-R35: re-ran S2-R7's
  blanket bump on the codec of today and read the Silesia finals once
  (issue #1342), rejected on the sealed set while every real file but `xml`
  shrank; the conflict between the two is an open question in S2-R35's own
  entry. Twenty-first slice, S2-A127: the gate by trial, a frame declares its
  reach and the encoder keeps the wide parse only when smaller, wired
  (`FORMAT_VERSION` 17, ADR-0075). Twenty-second slice, S2-A128: the four
  finals S2-A127 left unread, all shrink and all seven losses to zstd -19
  remain; full record in S2-A128's own entry. Twenty-third slice, S2-A129:
  the wide trial started early on the idle trial thread, output bytes
  unchanged, encode 8% to 23% faster on the files measured. The window
  instruments of the earlier slices left main in #1584; the shipped
  `lz::Reach` is measured through `compress`. S1-P4 stays open: S2-A128
  lists a reach past the offset code's ceiling unmeasured. Twenty-fourth
  slice, S2-R38: the first candidate's wide trial beside the narrow winner's,
  rejected; full record in S2-R38's own entry. Twenty-fifth slice, S2-A137:
  a far reach to `2^24 - 1` with its own offset alphabet, accepted
  (`FORMAT_VERSION` 18, ADR-0078); full record in S2-A137's own entry. Twenty-sixth
  slice, S2-A145: a far case in `baseline_gate check`, accepted; full
  record in S2-A145's own entry. Twenty-seventh slice, S2-A146: the far
  trial beside the wide one, accepted; full record in S2-A146's own entry.
  Twenty-eighth slice, S2-A147: `baseline_gate measure` and `delta` read
  a level and a case length, the driver S2-A137's unmeasured far reach at
  `-2` needs; full record in S2-A147's own entry. Twenty-ninth slice,
  S2-A148: `delta` refuses a file lacking a measured case, accepted; full
  record in S2-A148's own entry. Thirtieth slice, S2-A149: `measure`
  records its probe and `delta` refuses another's, accepted; full record
  in S2-A149's own entry. Thirty-first slice, S2-R41: the far reach at
  `-2`, as its one parse and as a second parse kept only when smaller,
  rejected; full record in S2-R41's own entry. Thirty-second slice,
  S2-R42: that second parse gated on the wide parse's far-match rate,
  rejected; full record in S2-R42's own entry.
- S1-P5 | RESOLVED 2026-09-17, closed by S2-A79 (`FORMAT_VERSION` 4,
  ADR-0046) | Per-column modeling after transpose (filter-aware coder,
  OpenZL direction). Target: sao. First slice: S2-A64 (standalone
  `column::column_of`, not yet wired). Second slice, S2-A66: `column::
  column_bank`, wrapping `column_of`'s unbounded result into a fixed-size
  bank space so a future expert's storage sizes from a constant rather
  than the frame's declared `columns` (CLAUDE.md hard rule 2). Third
  slice, S2-R8: measured whether a per-column-bank model would even beat
  the shipped mixer before spending the wiring slice — rejected, a
  column-keyed model *replacing* `Literal` loses more from discarding
  order-1/SSE adjacency than a column-boundary signal alone gains.
  Remaining scope, at the time: whether column identity helps as one
  *more* expert blended alongside the existing six, not a replacement for
  them, is still untested — that needs the actual column-index-keyed
  expert bank in `Literal`, threading the `columns` parameter filter
  selection already knows down to it, and a `FORMAT_VERSION` bump.
  Fourth slice, S2-A69: answered that question via the same
  before-wiring ideal-cost pairing methodology S2-R6/S2-R8 used, this
  time blending a column-keyed seventh expert *into* the shipped mix
  (`Literal::ideal_cost_bits_column_expert_pair`) instead of replacing
  it, sharing the six real experts' one adaptation trajectory
  ([`Literal::ideal_cost_bits`] runs unmodified inside the paired call)
  and letting the seventh expert's own bank and single mixing weight
  adapt on an independent trajectory. Deliberately scoped pre-SSE: this
  measures the raw seven-expert mix, not its interaction with the
  `FORMAT_VERSION` 3 SSE calibration stage (S1-P1), a separable question
  for the real wiring slice. Accepted, at this pre-wiring, pre-SSE
  measurement layer: train improved on both cases, sealed did not
  regress (numbers in S2-A69's own entry). Fifth slice, S2-A76: answered
  the SSE-interaction question this entry named as remaining scope —
  accepted, net train improved and sealed did not regress, but the win is
  smaller than the pre-SSE numbers suggested and uneven across cases: SSE
  calibration already recovers part of what the column signal was worth
  (`sqlite_like_records`'s pre-SSE −0.032494 shrinks to −0.012452
  post-SSE), and fully absorbs it for `interleaved_audio16` (pre-SSE
  −0.021819 flips to a +0.000604 wash post-SSE); `gradient_image`
  (sealed) improved more post-SSE (−0.005562 vs pre-SSE's −0.001672).
  Remaining S1-P5 scope: the real wiring itself (`FORMAT_VERSION` bump,
  threading `columns` from filter selection into `Literal`) and a
  real-bitstream measurement to confirm this ideal-cost signal survives
  contact with the actual coder — expect a real-bitstream win closer to
  S2-A76's post-SSE numbers than S2-A69's pre-SSE ones, and no
  improvement from audio-shaped column structure specifically.
- S2-A69 | ACCEPTED | Fourth slice of ROADMAP M3's fifth standing lead
  (S1-P5, per-column modeling after transpose): before spending the real
  `Literal`/`Method`/`FORMAT_VERSION` wiring slice S2-A64/S2-A66 left as
  remaining scope, and after S2-R8 falsified "column identity alone beats
  the shipped mixer" (not "column identity, blended in as a seventh
  expert alongside the other six, ever helps"), measured the narrower
  hypothesis S2-R8's own entry named. Hypothesis: blending a
  `column::column_bank(column::column_of(position, columns, len),
  max_banks)`-keyed expert into `Literal`'s six-expert mix as a seventh,
  rather than replacing it, reduces ideal-cost bits/byte on
  already-transposed column-structured data without regressing the
  sealed case. New `Literal::ideal_cost_bits_column_expert_pair`: prices
  each literal byte twice from the same pre-update six-expert state —
  once as `Self::ideal_cost_bits` exactly (shared trajectory, including
  its own `update` call, so the six real experts adapt identically to
  production regardless of this method ever running), once with a new
  `ColumnExpertState`'s bank blended in via a seven-wide fixed-point mix
  mirroring `mix`'s own shape. `ColumnExpertState` adapts on its own
  trajectory: its bank observes the byte the same `rescale_bank` free
  function (extracted from `Literal::update`'s previously inline rescale
  loop, behavior-preserving, existing tests unchanged) uses for the five
  default-rate real experts, and its one mixing weight adapts via the
  same continuous-probability-space exponentiated-gradient rule
  `Literal::update` uses, restricted to this one component, never written
  back into the six real weights. `codec::
  ideal_cost_bits_column_expert_experiment` pairs this against the shared
  flag/length/offset/slot costs the same way `CostSink` prices them, so
  any delta is attributable to the literal model alone. Deliberately
  pre-SSE (measures the raw seven-expert mix, not its interaction with
  `FORMAT_VERSION` 3's SSE calibration stage): a separable question left
  for the real wiring slice, not this one. | Measured (model-cost, not
  real-bitstream; `bench` crate generators; git revision at time of run):
  train, the same rotated-window shape S2-R8 used (150,000 generated
  bytes, 50,000-byte window at offset 50,000, train seed
  `0xC01D_BEEF_1234_5678`) — `sqlite_like_records` (columns=20): baseline
  3.285756 -> with-column 3.253262 bpb, **-0.032494**. `interleaved_audio16`
  (columns=2): baseline 5.796946 -> with-column 5.775128 bpb,
  **-0.021819**. Sealed: `gradient_image` (columns=200, `sealed_seed` of
  the same train seed, not rotated, 50,000 bytes): baseline 6.069871 ->
  with-column 6.068199 bpb, **-0.001672** (an improvement, not a
  regression). Every case improved; corpus policy's accept rule (train
  improvement AND no validation regression) passes on both halves.
  Baseline numbers here are not directly comparable to S2-R8's own quoted
  baseline (that measurement went through the SSE-calibrated whole-codec
  `codec::ideal_cost_bits`; this one is deliberately pre-SSE, per the
  scoping note above) — same order of magnitude (sqlite_like_records
  3.285756 here vs 3.266457 there), which is a sanity check on the
  harness, not a claim of equivalence. | Mechanism: unlike S2-R8's
  histogram-only replacement, this seventh expert never displaces the
  six real experts' order-1/SSE-adjacent evidence — it only adds one more
  signal the exponentiated-gradient mixer is free to downweight if it is
  not useful at a given context. The gradient_image case, which paid the
  worst tax in S2-R8's replacement (+2.075129 bpb), essentially breaks
  even here (-0.001672), consistent with "the column-boundary signal is
  real but narrow" — small enough to add for free once it does not have
  to compete for the whole prediction, not large enough to move a case
  dominated by within-column order-1 drift. Candidate code (`ColumnExpertState`,
  `Literal::ideal_cost_bits_column_expert_pair`, the `rescale_bank`
  extraction, `codec::ideal_cost_bits_column_expert_experiment`, their
  unit tests) kept: this is an accepted step at the ideal-cost-pairing
  layer, the same status S2-A58 held for S1-P1 before its own SSE wiring
  landed. The manual driver
  (`bench/src/bin/scratch_column_expert_experiment.rs`) that ran this
  measurement is not: deleted after recording these numbers, same as
  every prior scratch driver regardless of verdict, since the numbers it
  produced are now this entry, not a rerunnable tool. `research/
  progress.jsonl` it117. Remaining S1-P5 scope: see the updated S1-P5
  entry above.
- S2-A76 | ACCEPTED | Fifth slice of ROADMAP M3's fifth standing lead
  (S1-P5, per-column modeling after transpose): S2-A69's own deliberately
  deferred question, whether the seventh column-keyed expert's win
  survives once the mixed probability is calibrated by
  `Literal::encode_sse`'s SSE stage instead of priced directly, the
  refinement every real byte already pays under `FORMAT_VERSION` 3.
  Hypothesis: blending `column_state`'s bank into the seven-expert mix
  and calibrating the result through the same bittree/SSE decomposition
  `Literal::encode_sse` uses reduces ideal-cost bits/byte on
  already-transposed column-structured data without regressing the
  sealed case, the same accept bar S2-A69 cleared pre-SSE. New
  `Literal::ideal_cost_bits_column_expert_pair_sse`: prices `byte` twice
  through the SSE-calibrated path — once as `Self::ideal_cost_bits_sse`
  exactly (so `self.sse`'s one real trajectory adapts identically to
  production regardless of this method running), once with the same
  seven-expert `cum` table `ideal_cost_bits_column_expert_pair` builds
  (factored out as `Self::mix7`, shared by both, behavior-preserving),
  calibrated through `bittree::ideal_cost_bits_sse` against a new
  independent `Sse` table on `ColumnExpertState` — its own trajectory,
  never `self.sse`'s, so probing the with-column path never perturbs the
  six-expert model's real calibration state. The column expert's own
  weight/bank adaptation (`Self::update_column_expert`, the other half of
  the same extraction) is unchanged from S2-A69, shared verbatim by both
  pairing methods. `codec::ideal_cost_bits_column_expert_experiment_sse`
  mirrors `ideal_cost_bits_column_expert_experiment`'s flag/length/
  offset/slot pass-through, differing only in routing the literal price
  through the SSE-paired method. | Measured (model-cost, not
  real-bitstream; `bench` crate generators; same rotated-window shape,
  train seed `0xC01D_BEEF_1234_5678`, and generators S2-A69 used, this
  time transposing each window with `filters::transpose::encode` before
  measuring — S2-A69's own "already-transposed column-structured data"
  precondition, made explicit here): train, `sqlite_like_records`
  (columns=20): baseline (SSE) 3.266457 -> with-column (SSE) 3.254005
  bpb, **-0.012452** (baseline reproduces S2-R8's own SSE-calibrated
  baseline number exactly, a harness sanity check).
  `interleaved_audio16` (columns=2): baseline 5.765049 -> with-column
  5.765653 bpb, **+0.000604**, a wash inside noise. Sealed:
  `gradient_image` (columns=200, `sealed_seed` of the same train seed,
  not rotated): baseline 5.916617 -> with-column 5.911055 bpb,
  **-0.005562** (an improvement, larger than S2-A69's pre-SSE
  -0.001672). Net train (mean of the two cases): **-0.005924**. Corpus
  policy's accept rule (train improvement AND no validation regression)
  passes: net train improved, sealed improved, the same "individual
  cases may mix, net and sealed decide" reading S1-P1's own accept
  applied to its one in-trade regression. | Mechanism: SSE calibrates the
  six-expert mix's own blended probability at each binary-tree node
  using only tree-position context (`bittree::sse_context`), not column
  identity — it corrects *systematic* bias in that probability, and some
  of the bias a missing column signal causes is systematic enough for
  SSE to partially correct without ever seeing the column index
  directly. That explains why the pre-SSE win shrinks rather than
  vanishing on `sqlite_like_records` (a real column-boundary effect SSE
  cannot fully substitute for) and why it fully vanishes on
  `interleaved_audio16` (a two-column low/high-byte split apparently is
  exactly the kind of bias SSE's own calibration already captures).
  `gradient_image` improving *more* post-SSE than pre-SSE suggests SSE
  and the column signal interact favorably there rather than competing —
  not explained further here, a candidate thread for a future slice, not
  this one. Candidate code (`ColumnExpertState`'s new `sse` field,
  `Literal::mix7`, `Literal::update_column_expert`,
  `Literal::ideal_cost_bits_column_expert_pair_sse`,
  `codec::ideal_cost_bits_column_expert_experiment_sse`, their unit
  tests) kept, same status as S2-A69's own candidate code: an accepted
  step at the ideal-cost-pairing layer. `Literal::mix7`/
  `update_column_expert` also replace `ideal_cost_bits_column_expert_pair`'s
  previously-inline blend and weight-update logic, behavior-preserving
  (its own existing unit tests pass unchanged). The manual driver
  (`bench/src/bin/scratch_column_expert_sse_experiment.rs`) that ran this
  measurement is not: deleted after recording these numbers, same as
  every prior scratch driver regardless of verdict. `research/
  progress.jsonl` it125. Remaining S1-P5 scope: see the updated S1-P5
  entry above.
- S2-A77 | ACCEPTED | S1-P6's own first slice (issue #447), the
  `Literal::mix` rebuild S2-A27/S2-A67/S2-A68 already named as the
  mechanism behind decode's floor violation. Hypothesis: `mix`'s single
  fused loop over `symbol` computes two things at once — a per-symbol
  multiply-add across the six experts (independent across symbols) and
  the running `cum` prefix sum (a genuine loop-carried dependency) — and
  the second forces the optimizer to serialize the first too. Splitting
  the loop into pass one (per-symbol multiply-add into a plain `[u64;
  ALPHABET]`, no cross-symbol dependency) and pass two (the same
  `(mixed >> 16) + 1` prefix sum, now over already-computed values) frees
  pass one to autovectorize without changing a single computed value:
  for a fixed symbol, pass one still sums the same six terms in the same
  expert order (0..EXPERTS) the old fused loop did, and pass two performs
  the identical running sum. Bit-for-bit identical output by
  construction, not by testing alone — an encoder-only-shaped argument
  that happens to apply to a decode-side hot loop too, so no
  `FORMAT_VERSION` bump or golden fixture update (hard rule 5). | Measured:
  `baseline_gate check` — 11 cases, no regression, bits/byte identical
  on every case (a pure speed change). Decode throughput,
  `crate::codec::decode` on 8 MiB of `test_support::Xorshift32`
  pseudo-random bytes forced through `Method::Lz` via
  `crate::codec::encode` directly (the same incompressible-data/forced-Lz
  shape `MAX_DECODED_LEN`'s doc comment already used for its own 1780
  ns/byte figure), this run's sandbox, two runs each side: before
  1818.0/1820.9 ns/byte (mean 1819.5), after 1554.7/1594.5 ns/byte (mean
  1574.6) — a 13.5% reduction, about 1.16×. Canterbury's held-out finals
  (`docs/benchmarks/canterbury.md`, real bitstreams): not regenerated by
  this slice, since bits/byte identity is already established by
  `baseline_gate check` above; the last committed regeneration (as of
  2026-09-01T09:32:52Z) has `xargs.1` (the file S2-A67 first flagged
  under the floor) at 0.596 MB/s decode, still under the 1 MB/s floor —
  cited as the standing figure this slice narrows the gap against, not
  a claim this slice re-measured it. | Mechanism: the equivalence argument
  is this entry's Hypothesis text above. `Literal::decode`'s
  O(ALPHABET) linear symbol-scan is untouched, a smaller and separate
  bottleneck (at most 256 comparisons per byte against `mix`'s 1536
  multiply-add-shift operations) — left for a later slice if it's ever
  worth its own measurement. | Remaining S1-P6 scope: this slice alone
  does not reach the floor. Bit-decomposed coding already shipped
  (S2-A58/S2-A59, wired as SSE at S2-A60, `FORMAT_VERSION` 3) without
  removing the per-byte rebuild this slice targets — `bittree` is
  handed the same 257-entry `cum` `mix` still rebuilds from scratch, per
  issue #447's curator note (2026-09-03). The lead's remaining open
  directions: the incremental cumulative structure (S1-P6's original
  ~10× target, not yet spent), tANS fast path (~100×), explicit AVX2
  blend (~1.5×). Issue #447 stays open, updated with these numbers.
  `research/progress.jsonl` it126.
- S2-A78 | REJECTED | S1-P6's remaining incremental-cumulative-structure
  direction (issue #447, following S2-A77's autovectorization slice).
  Hypothesis: a per-bank order-statistics structure (a Fenwick/
  binary-indexed tree over each of the six experts' 256-entry frequency
  tables) could let `mix` answer the handful of point queries
  `bittree::walk_sse` actually reads (one per tree level, `LEVELS` = 8)
  in `O(EXPERTS * log ALPHABET)` instead of today's full `O(EXPERTS *
  ALPHABET)` array build, leaving every coded bit identical to today's
  output. No candidate was implemented: the blocking fact is an exact
  arithmetic identity, not a corpus-dependent outcome, so no train/val
  measurement applies (kind `wild`, same shape as it68's decode-time
  characterization). | Mechanism: `mix` computes `cum[symbol + 1] =
  cum[symbol] + (mixed[symbol] >> 16) + 1`, a per-symbol floor division
  of the combined six-expert sum, applied before the running total ever
  sees the next symbol. Answering `cum` at one position needs the sum of
  `(mixed[i] >> 16) + 1` over every `i` below it, and floor does not
  distribute over addition: `mixed = [3*65536 - 1, 2]` gives per-symbol
  floors `2, 0` (sum 2), but `(196607 + 2) >> 16 = 3`, a whole unit off
  (verified directly, not asserted). A Fenwick tree over each bank's raw
  (pre-shift) frequencies answers `O(log n)` range-sum queries against
  `mixed` itself, not against `cum`'s floored, per-symbol-summed form —
  getting the latter still means visiting every `i` below the query
  position individually, the same `O(ALPHABET)` work `mix` already does.
  The one reformulation that does answer in `O(log ALPHABET)` — floor
  the aggregate once instead of every symbol, `cum(position) =
  (prefix_sum_mixed(position) >> 16) + position` — computes a materially
  different number per symbol than today's `mix`, a bitstream change
  (`FORMAT_VERSION` bump, golden fixtures, a real ratio re-measurement
  per hard rule 5), not the same-output speed change this lead's
  remaining budget was scoped for. Separately, and independent of the
  floor problem: `banks()` re-derives a context-hash-keyed bank per
  expert every call, and `update()` re-adapts every mixing weight every
  call (S1-A4's context-sensitive weights, exponentiated gradient), so
  the six-bank *combination* `mix` blends essentially never repeats from
  one literal to the next — only the six single-bank raw-frequency
  tables persist meaningfully across calls, and those alone cannot
  answer the per-symbol-floor query below the `O(ALPHABET)` bound just
  shown. | The incremental-cumulative direction closes here as
  infeasible without a `FORMAT_VERSION` bump; S1-P6's remaining scope
  narrows to the tANS fast path and the explicit AVX2 blend.
  `research/progress.jsonl` it127.
- S2-A79 | ACCEPTED | S1-P5's real-wiring slice, closing the lead
  (`FORMAT_VERSION` 4, ADR-0046): `Literal::encode_column`/`decode_column`
  code a `Candidate::Transpose` frame's literals through the seven-expert
  mix (`Literal::mix7`) instead of the six-expert `encode_sse`/`decode_sse`,
  reusing `Literal::update`/`update_column_expert` verbatim rather than a
  new coupled update (the six real experts adapt exactly as `encode_sse`
  leaves them, `ColumnExpertState` adapts separately against the seven-way
  mixed estimate that was actually coded — the same order S2-A76's ideal-
  cost pairing already measured, not a new design). `codec::decode` reads
  its already-parsed filter selector alongside the declared version to
  pick the path; every other candidate is byte-for-byte unchanged at
  version 4. | Measured, real bitstreams (`mothergod::compress`, this run's
  sandbox): `bench/baseline.json`'s 11 fixed train-tier cases show no
  regression (`baseline_gate check` passes); 10 of 11 are byte-identical
  (none select `Candidate::Transpose` in the real encoder trial at these
  fixed seeds/lengths). `entropy_ladder_h6` does select
  `Candidate::Transpose(96)` on both the unpatched and patched build (a
  `filters::select::pick` entropy-margin artifact on iid noise, unrelated
  to this slice's target shape) and moves 6.179200 -> 6.178240 bpb
  (**-0.000960**), two orders of magnitude inside `TOLERANCE_BITS` (0.02);
  not written back to `bench/baseline.json` (see ADR-0046's Consequences
  for why). Two purpose-built train/sealed pairs (synthetic fixed-width
  tabular data, each column cycling through its own period with ~20% of
  bytes jittered off the clean pattern so the literal model carries real
  weight, not just LZ repeats — both real encoder trials reduce to
  `Candidate::Transpose(96)`): 8-column shape, train 8464 -> 8298 bytes
  (**-0.055333 bpb**), sealed 8400 -> 8240 bytes (**-0.053333 bpb**);
  20-column shape, train 22556 -> 22344 bytes (**-0.028267 bpb**), sealed
  22643 -> 22432 bytes (**-0.028134 bpb**). All four improve; corpus
  policy's accept rule (train improvement, no validation regression)
  passes on both pairs. Sealed-only `gradient_image`/`access_log`: both
  select `Candidate::Identity` on both codec versions at this generator's
  default parameters, byte-identical — `filters::select::TRANSPOSE_COLUMNS`'s
  fixed candidate list does not include `gradient_image`'s true 200-column
  width, so this slice's real corpus impact is narrower than S1-P5's
  original "target: sao" framing hoped; widening that candidate list is
  separate scope (a `filters::select` heuristic question), not reopened
  here. | Mechanism: full argument in ADR-0046's Decision section, not
  duplicated here. New golden fixture `tests/golden/v4-tabular-columns`
  (same plaintext as `v3-tabular-columns`, re-encoded); that pair stays
  committed, decode-only, forever. `research/progress.jsonl` it128.
- S2-A80 | REJECTED | S1-P6's remaining explicit-AVX2-blend direction
  (issue #447), following S2-A77/S2-A78. Hypothesis: hand-written AVX2
  intrinsics for `mix`'s per-symbol multiply-add pass (the pass S2-A77
  split out for autovectorization) could beat the compiler's own
  vectorization by controlling lane width and instruction selection
  directly, with output staying bit-for-bit identical (integer
  multiply-add-then-sum over `u64` is associative regardless of lane
  order, no precision loss). No candidate implemented: every
  `std::arch` SIMD intrinsic is an `unsafe fn`, and `src/lib.rs:4`/
  `src/bin/mothergod.rs:1` carry `#![forbid(unsafe_code)]` crate-wide —
  a documented quality-boundary choice (ADR-0017), load-bearing for the
  weekly Miri lane's guarantee that no undefined behavior reaches the
  decode path (ADR-0043) — and `forbid`, unlike `deny`, cannot be
  locally lifted by a nested `#[allow(unsafe_code)]`; verified against
  `rustc`'s own lint semantics, not asserted. The one route to SIMD
  that stays in safe code, `std::simd` (portable SIMD), is nightly-only
  and unavailable here too: `rust-toolchain.toml` pins `channel =
  "stable"`. | Mechanism: this is a policy conflict, not a
  corpus-dependent outcome (kind `wild`, same shape as S2-A78/it68: no
  candidate to keep or delete, nothing to measure). Lifting
  `forbid(unsafe_code)` is a quality-boundary change squarely in
  ADR-0017's own territory, not a call this slice makes on its own
  authority. | S1-P6's remaining scope narrows to the tANS fast path
  alone; explicit AVX2 blend is closed until a future ADR revisits
  `forbid(unsafe_code)`. `research/progress.jsonl` it129.
- S2-A81 | ACCEPTED | First slice of S1-P6's remaining tANS fast path
  (issue #447, after S2-A80 closed AVX2): `src/tans.rs`'s
  `normalize_frequencies`, a standalone, not-yet-wired primitive every
  tANS/FSE-family coder needs before it can build encode or decode
  tables — rescaling raw symbol counts onto a power-of-two total
  (`1 << table_log2`) so a future coder's state transform can use
  shifts and masks instead of division. Largest-remainder rounding:
  floor each symbol's ideal share (bumping a nonzero count's floor-to-
  zero up to 1, since nothing downstream could ever code a symbol at
  frequency 0), then settle the exact total by adding to or removing
  from the entries whose rounding was least faithful to their true
  share first, ranked by `(counts[i] * table_target) % total` and tied
  by ascending index, this slice's own tie-break choice for determinism.
  No archive precedent (grepped `research/imports/session-1/mothergod.rs`
  clean of any ANS-family code, same check S2-A57/S2-A64 ran for their
  own leads). Review (PR #576) measured the surplus-removal branch
  O(nonzero.len() * surplus) on a shape with one dominant entry and
  the rest pinned at the forced-nonzero floor (750ms at 20,000 distinct
  symbols): the round-robin loop re-scanned every already-exhausted
  entry once per single-slot removal. Rewritten to a single forward
  pass over the same remainder-sorted order, taking each entry's full
  headroom before advancing instead of one slot per revisit — O(n log n)
  overall (the sort dominates), 4.2s -> well under 200ms on that shape.
  | 12 unit tests: sum equals the target total across 6 distinct
  count/`table_log2` shapes, every originally-nonzero symbol keeps a
  nonzero share, zero entries stay zero, exact-power-of-two counts
  pass through unchanged, a dominant symbol claims most of the table,
  determinism (same input twice), the `distinct == target` edge
  (forces every entry to exactly 1), `u32::MAX`-scale counts do not
  overflow, the dominant-outlier surplus-removal shape stays under a
  200ms bound, and two panics (`table_log2 >= 32`, more distinct
  symbols than table slots); `cargo x check` (fmt, clippy pedantic +
  missing_docs, test, doc) clean. | No bpb measurement: this primitive
  has no coder around it yet to produce a bitstream, same reason
  S2-A42/S2-A57/S2-A64
  gave for their own first slices — `progress.jsonl` records this as
  `kind: "patch"` with null bpb deltas; `baseline_gate check` confirms
  the existing 11 cases are unaffected (nothing wired). Remaining S1-P6
  scope: the encode/decode state-transform tables built from a
  normalized frequency table (the "spread" step), the coder's state
  machine itself, wiring behind a new fast `Method` variant, and the
  `FORMAT_VERSION` bump and real-bitstream measurement that wiring
  needs.
- S2-A82 | ACCEPTED | Second slice of S1-P6's remaining tANS fast path
  (issue #447, after S2-A81's `normalize_frequencies`): `src/tans.rs`'s
  `spread_symbols`, the classic FSE/tANS "spread" step — assigning each
  of a `1 << table_log2`-slot table to exactly one symbol from a
  normalized frequency table, symbol `s` taking exactly `freq[s]` slots.
  Scattered by a fixed stride (`spread_stride`, private) instead of
  packed contiguously per symbol: any stride odd relative to the
  power-of-two table size is coprime to it, so its additive orbit mod
  `table_size` visits every slot exactly once before repeating, the only
  property placement correctness needs. Magnitude borrowed from FSE's
  own constant (half the table plus an eighth plus three) for the
  scattering quality real FSE/tANS decode tables rely on, with the low
  bit forced on: the bare constant lands on `table_size` itself (hence
  even) at `table_size == 8`, which would collapse every placement onto
  slot 0. No archive precedent, same check S2-A81 ran. | 9 unit tests:
  two panics (`table_log2 >= 32`, a `freq` that does not sum to
  `1 << table_log2`), a hand-computed 4-slot table, per-symbol placement
  counts across the same 6 shapes S2-A81's sum-total test used, an
  independent reimplementation of the stride walk asserting no slot is
  ever written twice and every slot is written once (a per-symbol-count
  check alone cannot rule out a slot collision that happens to land on
  the default fill value, a real symbol id), determinism, a single-slot
  table, and the `table_size == 8` even-constant edge; `cargo x check`
  (fmt, clippy pedantic + missing_docs, test, doc) clean. | No bpb
  measurement, same reason as S2-A81: no coder yet to produce a
  bitstream — `progress.jsonl` records this as `kind: "patch"` with null
  bpb deltas; `baseline_gate check` confirms the existing 11 cases are
  unaffected (nothing wired). Remaining S1-P6 scope: the encode/decode
  transition tables built from a spread assignment (state deltas and
  next-state arithmetic), the coder's state machine itself, wiring
  behind a new fast `Method` variant, and the `FORMAT_VERSION` bump and
  real-bitstream measurement that wiring needs.
- S2-A83 | ACCEPTED | Third slice of S1-P6's remaining tANS fast path
  (issue #447, after S2-A82's `spread_symbols`): `src/tans.rs`'s
  `build_decode_table`, the classic FSE/tANS decode-table construction
  step — turning a spread assignment into the per-slot entries a real
  decoder indexes by state (which symbol, how many bits to read next,
  and the baseline those bits are added to for the next state).
  `FSE_buildDTable`'s own construction, no archive precedent, same check
  S2-A81/S2-A82 ran: each symbol's occurrences in the spread table,
  visited in slot order, are numbered consecutively starting at that
  symbol's own normalized frequency (the state range a canonical tANS
  table reserves for it), and a given occurrence number's bit count and
  baseline fall straight out of that number's highest set bit
  (`table_log2` minus the bit position for the count, that many bits
  shifted in and `1 << table_log2` subtracted back off for the
  baseline). A private `highbit32` helper wraps `u32::ilog2` (clippy's
  `manual_ilog2` caught a hand-rolled `leading_zeros` reimplementation in
  one of this slice's own tests during review, applied to both). | 12
  unit tests: three panics (`table_log2 >= 32`, a `freq`/`table_symbol`
  length mismatch, an out-of-range symbol id in `table_symbol`), a
  hand-computed 4-slot table (worked by hand against the construction
  formula), the decode table's symbol column matching the spread table
  it was built from exactly, bit-count/baseline range bounds across the
  same 6 shapes S2-A81/S2-A82's tests used, an independent cross-check
  recomputing each occurrence's expected bit count and baseline from its
  position among that symbol's own occurrences rather than reusing the
  function's own running counter, determinism, and a single-symbol
  whole-table case (needs 0 bits per decode and is an identity map
  slot-to-slot, the trivial-probability-1 sanity check); `cargo x check`
  (fmt, clippy pedantic + missing_docs, test, doc) clean. | No bpb
  measurement, same reason as S2-A81/S2-A82: no coder yet to produce a
  bitstream — `progress.jsonl` records this as `kind: "patch"` with null
  bpb deltas; `baseline_gate check` confirms the existing 11 cases are
  unaffected (nothing wired). Remaining S1-P6 scope: the mirroring
  encode-table construction, the coder's actual read/write state machine
  over both tables, wiring behind a new fast `Method` variant, and the
  `FORMAT_VERSION` bump and real-bitstream measurement that wiring
  needs.
- S2-A84 | ACCEPTED | Fourth slice of S1-P6's remaining tANS fast path
  (issue #447, after S2-A83's `build_decode_table`): `src/tans.rs`'s
  `build_encode_table`, the mirroring encode-table construction
  S2-A83 named as remaining scope. Inverts `build_decode_table`'s own
  per-symbol occurrence numbering rather than recomputing it: a decoder
  answers "slot `p` decodes to which symbol, at which occurrence"; an
  encoder already knows the symbol it is about to emit and needs the
  opposite lookup, "symbol `s`'s occurrence `n` sits at which slot," so
  this function makes one pass over the same spread table
  `build_decode_table` walks and records each symbol's occurrences (in
  slot order, which is also ascending order since the pass is a single
  forward scan) into a per-symbol `Vec<u32>` of slot positions, instead
  of a per-slot struct. `FSE`'s own real encode tables (`symbolTT`,
  `deltaFindState`/`deltaNbBits`) fold this lookup into a division-free
  closed form; this slice keeps the plain table because nothing yet
  reads it inside a hot loop to make that optimization pay for itself —
  the coder's state machine (remaining scope below) is what would tell
  whether the closed form is worth the extra complexity, not a decision
  to make ahead of having one. | 12 unit tests: three panics
  (`table_log2 >= 32`, a `freq`/`table_symbol` length mismatch, an
  out-of-range symbol id), a hand-computed 4-slot table (the same
  worked example `build_decode_table`'s own hand-computed test uses,
  read in the opposite direction), each symbol's row length matching
  its `freq` entry, rows sorted ascending by construction, an
  independent cross-check filtering the spread table for each symbol
  and comparing the resulting slot list directly (not reusing
  `build_encode_table`'s own scan), a round-trip property test feeding
  every `(symbol, slot)` pair the encode table names back through
  `build_decode_table` and asserting the decoded symbol matches,
  determinism, and a zero-count symbol getting an empty row rather than
  a missing one or a panic; `cargo x check` (fmt, clippy pedantic +
  missing_docs, test, doc) clean. | No bpb measurement, same reason as
  S2-A81 through S2-A83: no coder yet to produce a bitstream —
  `progress.jsonl` records this as `kind: "patch"` with null bpb
  deltas; `baseline_gate check` confirms the existing 11 cases are
  unaffected (nothing wired). Remaining S1-P6 scope: the coder's actual
  read/write state machine over both tables, wiring behind a new fast
  `Method` variant, and the `FORMAT_VERSION` bump and real-bitstream
  measurement that wiring needs.
- S2-A85 | ACCEPTED | Sixth slice of S1-P6's remaining tANS fast path
  (issue #447, after S2-A84's `build_encode_table`): `src/tans.rs`'s
  `encode_symbol`, `encode_message`, `decode_message` — the coder's
  actual read/write state machine over both tables. `decode_message`
  needs no new algorithm: `DecodeSlot` already fully specifies a decode
  step (index by state, read `nb_bits` bits, add `new_state_base`), so
  it is a loop over that plus real bit reads. Encoding has no closed
  form yet (`build_encode_table`'s own docs deferred one, "nothing yet
  reads it inside a hot loop to make that optimization pay for itself"):
  `encode_symbol` instead searches `encode_table[symbol]`'s occurrences
  for the one whose decode range covers the target state, relying on
  the property that an FSE/tANS decode table's per-symbol occurrence
  ranges partition `[0, table_size)` exactly and contiguously (an
  `encode_symbol_is_the_exact_inverse_of_a_decode_step` test walks every
  slot's every admissible bits value and confirms the search recovers
  it exactly). `encode_message` threads `encode_symbol` backward over a
  whole symbol sequence — reverse order, the direction a stack-like ANS
  state actually threads through — collecting bits in encode order,
  reversing once, then packing into a real byte buffer (a private
  `BitWriter`, LSB-first) that `decode_message`'s counterpart
  (`BitReader`) reads forward from byte 0; no existing bit-I/O
  abstraction in the crate fit (`coder.rs`'s is an arithmetic-coding
  range coder, not a plain bit packer), so both are new and scoped to
  this module. | 15 unit tests (`BitWriter`/`BitReader` round trip and
  bounds panic, `encode_symbol` panics/hand-computed example/exact
  inverse-of-decode-step property, `encode_message`/`decode_message`
  round trip including the single-symbol-table and empty-message edges,
  an out-of-range `initial_state` panic) plus a
  `encode_decode_message_round_trips_for_arbitrary_symbol_sequences`
  proptest over arbitrary alphabets, table sizes, and symbol streams (a
  separate `#[cfg(not(miri))] mod proptests`, mirroring `coder.rs`'s own
  layout and its reasoning for excluding Miri: interpretation cost
  multiplied by the case count, with the deterministic examples already
  walking the same paths for UB observation); `cargo x check` clean. |
  No bpb measurement, same reason as S2-A81 through S2-A84: no `Method`
  wiring yet, so no real bitstream to measure — `progress.jsonl` records
  this as `kind: "patch"` with null bpb deltas; `baseline_gate check`
  confirms the existing 11 cases are unaffected (nothing wired). This
  closes the "read/write state machine" item. Remaining S1-P6 scope:
  wiring this coder behind a new fast `Method` variant, and the
  `FORMAT_VERSION` bump and real-bitstream measurement that wiring
  needs.
- S2-A86 | ACCEPTED | S1-P6's remaining tANS fast path (issue #447, after
  S2-A85's `encode_symbol`/`encode_message`/`decode_message`): the first
  real measurement of `src/tans.rs`'s standalone primitives, still
  without any `Method` wiring or `FORMAT_VERSION` change. A new
  `bench/src/bin/tans_measure.rs` binary builds an order-0 static tANS
  coder per buffer (`table_log2=10`: `normalize_frequencies`,
  `spread_symbols`, `build_decode_table`, `build_encode_table`,
  `encode_message`, `decode_message`), asserts an exact round trip, and
  compares its bits/byte against `order0_entropy_bits` (the theoretical
  floor) and against `mothergod::compress`/`decompress`'s (`Method::Lz`,
  the champion) real bits/byte and MB/s on the identical buffer — no
  network fetch, four `mothergod_bench` generator buffers at 200,000
  bytes, seed `0xC0FFEE123456789A` (S2-A1's own convention):
  `entropy_ladder(h=2)`, `entropy_ladder(h=6)`, `markov_h8_2_trap`,
  `access_log`. | Real numbers (`cargo run -p mothergod-bench --release
  --bin tans_measure`): tANS lands within 0.0005–0.2546 bits of the
  entropy floor on every buffer (`entropy_ladder(h=2)`: 2.0058 vs 1.9980;
  `entropy_ladder(h=6)`: 6.2504 vs 5.9958, the widest gap, `table_log2=10`
  granularity coarsening at a flatter/higher-entropy distribution;
  `markov_h8_2_trap`: 8.0012 vs 7.9982; `access_log`: 4.7910 vs 4.7905) —
  the primitives are a tight, efficient order-0 coder, not merely a
  correct one. Against the champion, tANS wins only on pure iid noise
  (`entropy_ladder(h=2)`: 2.0058 vs 2.3432 bpb, the champion's
  context-mixing overhead costing it on data with no context to mix) and
  loses everywhere order-1+ structure exists (`entropy_ladder(h=6)`:
  6.2504 vs 6.1345; `markov_h8_2_trap`: 8.0012 vs 2.3432, the trap's
  whole point — order-1 correlation no order-0 histogram can see;
  `access_log`: 4.7910 vs 0.7951, LZ matches an order-0 coder cannot
  exploit) — expected for an order-0 coder measured against a
  context-mixing one, not a competition. Speed is the actual finding: on
  the same buffers, tANS's `encode_message`/`decode_message` ran
  23×–342× faster encode and 21×–305× faster decode than
  `mothergod::compress`/`decompress` in every single case (e.g.
  `access_log`: 26.29 vs 0.53 MB/s encode, 213.79 vs 10.12 MB/s decode).
  | 5 focused unit tests (histogram counting, a small-fixed-buffer round
  trip, the MB/s arithmetic, a single-symbol buffer's near-zero bpb) plus
  a round-trip assertion inside the measurement itself for every
  generated buffer; `cargo x check`: 4 stages green; `cargo clippy
  --all-targets -- --deny warnings` clean; `cargo doc --no-deps` clean;
  `baseline_gate check`: 11 cases, no regression (nothing wired,
  unaffected). No bpb measurement against the champion in
  `progress.jsonl`: this characterizes a different tool for a different
  tier, not a champion-replacement candidate, same reason S2-A81 through
  S2-A85 used null deltas; `research/progress.jsonl` it135. Verdict on
  continuing toward the wiring slice: numbers support it. tANS sits
  within noise of its own theoretical floor and runs one to two orders of
  magnitude faster than the champion on every buffer measured, exactly
  the ratio-for-speed trade a `level -1` fast path needs — but only as an
  additional low tier alongside the champion, never a replacement: the
  ratio gap on any data with order-1+ structure (the common case) is
  large and structural, not a bug to fix. Remaining S1-P6 scope
  unchanged: `Method` wiring, the `FORMAT_VERSION` bump, and a real-
  bitstream sealed-validation measurement, still open (issue #447).
- S2-A87 | ACCEPTED | S1-P6's remaining tANS fast path (issue #447, after
  S2-A86's measurement): the piece every prior slice left implicit by
  threading `freq` straight from `normalize_frequencies` into
  `spread_symbols` inside one process. A decoder has no access to the
  original byte counts `normalize_frequencies` was computed from, so a
  real bitstream needs the normalized frequency table itself on the
  wire. `src/tans.rs` gained `write_freq_table`/`read_freq_table`
  (varint `table_log2`, varint alphabet length, then one varint per
  entry) plus the private `write_varint_u32`/`read_varint_u32` pair they
  ride on. `read_freq_table` is this coder's first byte-level contact
  with untrusted input, so it is fully validating, not merely correct:
  it rejects a `table_log2` past a new `MAX_TABLE_LOG2` (16, generous
  headroom past S2-A86's `table_log2=10`, capping the eventual decode
  table's slot count regardless of how small the coded payload is), an
  alphabet length past the bytes actually remaining (bounding the
  returned `Vec`'s allocation by the input's own size, never by the
  untrusted length field alone), a malformed varint (an overlong
  encoding past the 5 bytes a `u32` ever needs, or one that overflows
  `u32`), and a table whose entries do not sum to exactly
  `1 << table_log2`. Still standalone: nothing calls either function
  outside this module's own tests. | 19 unit tests (varint round trips
  and rejections, freq-table round trips, and one rejection per
  validation clause above, including a truncate-at-every-prefix sweep
  that only pins "never `Ok`, never a panic" since which error variant a
  given cut lands on depends on exactly where it falls) plus a proptest
  extending S2-A85's own `freq_table_log2_and_symbols` strategy to cover
  `write_freq_table`/`read_freq_table` round trips over arbitrary
  alphabets and table sizes; `cargo x check`: 4 stages green; `baseline_gate
  check`: 11 cases, no regression (nothing wired, unaffected). Remaining
  S1-P6 scope unchanged: `Method` wiring, the `FORMAT_VERSION` bump, and
  a real-bitstream sealed-validation measurement, still open (issue
  #447).
- S2-A88 | ACCEPTED | S1-P6's remaining tANS fast path (issue #447, after
  S2-A87's `write_freq_table`/`read_freq_table`): the "real-bitstream
  sealed-validation measurement" S2-A87 left as remaining scope, still
  without wiring anything to a `Method`. S2-A86 measured 4 hand-picked
  buffers and used `access_log`'s raw generator seed directly even though
  `DatasetKind::AccessLog` is sealed-only (`research/corpus/POLICY.md`,
  "held-out seeds AND held-out dataset kinds") — a policy gap, not just
  thin coverage. `bench/src/bin/tans_measure.rs` now covers all 9
  `DatasetKind`s (the entropy ladder at two points bracketing the class,
  one buffer per remaining kind), every sealed-only kind (`AccessLog`,
  `GradientImage`) generated at `sealed_seed` of the shared seed instead
  of the seed directly, and charges `write_freq_table`'s serialized bytes
  into the tANS frame size, not just `encode_message`'s bare output — a
  real decoder needs that table on the wire (S2-A87), so leaving it
  uncharged would understate every case's real cost. Each measurement now
  also reports `tans_would_win`: whether `tans_frame_len <
  champion_bytes.len()`, the literal question a `Method`-wiring decision
  needs, not a bits/byte comparison in the abstract. | Real numbers
  (`cargo run -p mothergod-bench --release --bin tans_measure`, 200,000-byte
  samples, `table_log2=10`): tANS-as-third-candidate would win on exactly
  **1 of 10** buffers — `entropy_ladder(h=2)` (2.0162 vs champion 2.3432
  bpb, tANS's own frame-size accounting now including its ~258-byte fixed
  freq-table overhead, one varint per byte-alphabet slot regardless of how
  few symbols actually occur). Every other buffer loses, including two
  kinds S2-A86 never measured (`sqlite_like_records`: 6.1234 vs 3.4004;
  `x86_dense_code`: 5.7047 vs 2.5534) and the two sealed-only kinds under
  their policy-correct seed (`access_log`: 4.8003 vs 0.7960; `gradient_image`:
  7.9075 vs 5.7550). A run of one repeated byte (a case wiring would also
  need to survive) does not flip either: the champion's match-based
  redundancy elimination crushes it far below tANS's fixed table overhead.
  | 2 new unit tests pinning the win/lose computation itself as a
  regression guard (`tans_wins_over_the_champion_on_skewed_iid_noise`,
  `tans_does_not_win_over_the_champion_on_a_run_of_one_byte`), 1 new test
  confirming every `DatasetKind` is represented in `cases()`, the existing
  entropy-floor test's buffer size raised (1,000 → 50,000 bytes) since the
  freq-table charge added above meant 1,000 bytes no longer amortized it
  to the sub-0.5-bpb bar that test asserts; `cargo x check`: 4 stages
  green; `baseline_gate check`: 11 cases, no regression (nothing wired,
  unaffected). | Verdict on the wiring question S2-A86 left open: **park
  it.** A 1/10 win rate, on a class (skewed-but-not-flat iid byte
  distributions) narrow enough that `compress`'s existing `Stored`/`Lz`
  choice already handles it acceptably (2.3432 bpb, not 8), does not
  justify a `FORMAT_VERSION` bump, an ADR, and a permanent new public
  `Method` variant (SIMPLICITY: public API surface grows for a case that
  loses on 9 of 10 realistic buffers). The "zstd-class -1 mode" the LEAD
  entry below names is a different, larger design than what S2-A81
  through S2-A87 built: zstd's own fast levels keep LZ matching and swap
  only the entropy stage, where every slice here built a whole-buffer
  order-0 coder with no match stage at all — S2-A86's `access_log` result
  (4.79 vs 0.80 bpb, a 6× ratio loss) is LZ's matches disappearing
  entirely, not an entropy-coder gap tANS could close. A genuine fast tier
  needs tANS threaded into the LZ token stream's literal coding, not a
  parallel whole-frame `Method`; that is a materially different, bigger
  integration this issue's remaining checklist item ("Method wiring")
  undersold. Recorded here so the next session does not re-measure the
  same question: standalone tANS-as-automatic-candidate is closed,
  negative; the LZ-preserving fast-literal-stage direction is untried and
  is S1-P6's actual remaining scope.
- S2-A90 | REJECTED | S1-P6's remaining LZ-preserving fast-literal-stage
  direction (issue #447, after S2-A88): before building the integration
  (`Method` wiring, `FORMAT_VERSION` bump, decoder support) S2-A88 flagged
  as materially bigger than any prior slice, measure whether it is even
  bit-cost-plausible by pricing only the literal-byte stream a real
  optimal parse produces, so the redundancy LZ's matches already remove
  is out of the comparison on both sides. | New
  `bench/src/bin/tans_literal_measure.rs`: for each of `tans_measure`'s 10
  buffers (mothergod_bench generators, 200,000-byte samples, seed
  0xC0FFEE123456789A, sealed-only kinds at `sealed_seed`), runs
  `lz::parse_optimal`, walks the tokens exactly as `codec`'s private
  `walk_tokens` does (`Context::after_literal`/`after_copy`, same order),
  and splits the walk into the literal-byte stream plus the champion's
  real per-literal cost (`Literal::ideal_cost_bits_sse`, the `encode_sse`
  path every non-`Transpose` candidate actually codes literals through).
  An order-0 static tANS coder (`normalize_frequencies` through
  `encode_message`, `table_log2=10`) then codes that same literal-byte
  stream, freq-table bytes charged in (S2-A87/S2-A88's accounting). Real
  numbers: tANS loses on **10 of 10** buffers, not just most — even
  `entropy_ladder(h=2)`, the one buffer where whole-buffer tANS won in
  S2-A88, loses here (2.7727 vs 2.7374 bits/literal-byte) because the
  champion's context state (word-hash bank, SSE calibration) keeps
  adapting across a match boundary while an order-0 coder starts fresh
  every buffer. The loss is small in whole-buffer terms on the four
  kinds where literals are a small fraction of the parse (`access_log`
  6.3% literal: +0.0256 bits/byte of the whole buffer; `json_records`
  4.5%: +0.0187; `base64_wrapped` 3.8%: +0.0709; `entropy_ladder(h=2)`
  17.6%: +0.0062) but severe on the kinds a genuine fast tier would most
  need to survive, where literals dominate the parse: `gradient_image`
  95.5% literal, +2.1217 bits/byte of the whole buffer; `interleaved_
  audio16` 89.8%, +1.5386; `entropy_ladder(h=6)` 93.1%, +0.2141;
  `markov_h8_2_trap` only 13.6% literal but the champion's context model
  crushes this trap by design (3.1938 bits/literal-byte) while an
  order-0 coder cannot see past its flat marginal histogram at all
  (8.0403), the widest per-literal gap measured (+4.8466). 4 unit tests
  (literal extraction preserves order and byte-for-byte content on an
  all-literal buffer, a long single-byte run leaves only a handful of
  leading literals, the empty-stream `None` case, a round-trip-verified
  positive measurement on a real buffer) plus the existing
  `cases_cover_every_dataset_kind` shape from `tans_measure`; `cargo x
  check`: 4 stages green; `baseline_gate check`: 11 cases, no regression
  (nothing wired, unaffected). | Closes the LZ-preserving fast-literal-
  stage direction, negative: an order-0 static coder loses to the
  context-mixing champion on every buffer tested, catastrophically on
  literal-heavy data, because the champion's context keeps adapting
  through match boundaries in a way a fresh-per-buffer order-0 table
  cannot match regardless of how few bytes it prices. This was S1-P6's
  last open branch that respects the crate's own constraints (S2-A78
  closed the incremental-cumulative direction as `FORMAT_VERSION`-bump-
  class, S2-A80 closed explicit AVX2 as blocked by `forbid(unsafe_code)`
  independent of measurement). S1-P6 has no further small-slice avenue
  left unmeasured; reopening it needs either a genuinely new idea (an
  adaptive/context-conditioned fast coder, which reintroduces the
  per-byte adaptation cost this lead exists to amortize away) or lifting
  `forbid(unsafe_code)` (ADR-0017's call, not this lead's). CHANGELOG.md
  untouched: nothing wired to a `Method`, no public API or user-visible
  behavior changed.
- S1-P6 | EXHAUSTED 2026-09-20, closed by S2-A88 and S2-A90 within the
  current format (ADR-0053 closes SIMD on decode) | Speed tier: bit-decomposed coding (LPAQ-style, ~10×), tANS
  fast path (~100×, zstd-class -1 mode). Concrete target as of S2-A27:
  `Literal::decode`'s all-literal worst case measures ~1170 ns/byte
  (~854 KB/s), under the ROADMAP SPEED floor (≥1 MB/s decode) —
  `Literal::mix` rebuilds all 256 cumulative entries from scratch every
  byte instead of an incremental structure. S2-A67/S2-A68 later measured
  the same floor violation on real corpus files (Canterbury's `xargs.1`
  0.775 MB/s, Silesia's `x-ray` 0.392 MB/s and `sao` 0.428 MB/s), a
  finding that sat unlinked until issue #447 gave it a queue entry.
  S2-A77 took the first slice: splitting `mix`'s fused loop cut decode's
  measured ns/byte by about 13.5% on this sandbox (`xargs.1` still under
  the floor after it), autovectorization-shaped, not an incremental
  structure. Bit-decomposed coding above already shipped (S2-A58/S2-A59/
  S2-A60, `FORMAT_VERSION` 3) without reaching the floor, since `bittree`
  is handed the same from-scratch `cum`. S2-A78 closed the incremental-
  cumulative direction as infeasible without a `FORMAT_VERSION` bump
  (`mix`'s per-symbol floor does not distribute over a prefix sum, and
  the six-expert combination itself never repeats call to call). S2-A80
  closed the explicit-AVX2-blend direction too, blocked by the crate's
  own `forbid(unsafe_code)` (ADR-0017/ADR-0043) independent of any
  corpus measurement; the tANS fast path is the sole remaining open
  scope. S2-A81 took tANS's own first slice: `src/tans.rs`'s
  `normalize_frequencies`, standalone and not yet wired. S2-A82 took the
  next slice, the "spread" step (`spread_symbols`), also standalone and
  not yet wired. S2-A83 took the decode-table construction step
  (`build_decode_table`), also standalone and not yet wired. S2-A84 took
  the mirroring encode-table construction step (`build_encode_table`),
  also standalone and not yet wired. S2-A85 took the coder's actual
  read/write state machine over both tables (`encode_symbol`,
  `encode_message`, `decode_message`), standalone over a real (if
  scratch) byte buffer and still not wired to any `Method`. S2-A86 then
  measured the whole standalone coder for real without wiring it to
  anything: within 0.0005–0.2546 bits of the order-0 entropy floor on
  every buffer tested (`bench/src/bin/tans_measure.rs`), 23×–342× faster
  encode and 21×–305× faster decode than the champion
  (`mothergod::compress`/`decompress`) on the same buffers, losing on
  ratio wherever order-1+ structure exists (expected, not a defect).
  S2-A88 then ran the real-bitstream sealed-validation measurement this
  entry's own "remaining scope" line used to name: full 9-`DatasetKind`
  coverage, policy-correct sealed seeding, freq-table bytes charged into
  the frame size. Verdict: **park whole-buffer tANS-as-automatic-`Method`-
  candidate**, closed negative — it would win on only 1 of 10 realistic
  buffers, a class `compress`'s existing `Stored`/`Lz` choice already
  handles acceptably, not worth a `FORMAT_VERSION` bump and a permanent
  public API addition. This lead's own "zstd-class -1 mode" framing named
  a different design than what got built: zstd's fast levels keep LZ
  matching and swap only the entropy stage, where S2-A81 through S2-A87
  built a whole-buffer order-0 coder with no match stage, which is why
  S2-A86's structured-data losses were so large (LZ's matches vanishing
  entirely, not an entropy-coder gap). S2-A90 then measured that
  remaining branch directly, pricing only the literal-byte stream a real
  optimal parse produces (so LZ's own redundancy removal is out of the
  comparison on both sides): an order-0 static tANS coder loses to the
  champion on 10 of 10 buffers, catastrophically on literal-dominated
  ones (`gradient_image` 95.5% literal: +2.12 bits/byte of the whole
  buffer), because the champion's context state keeps adapting across
  match boundaries in a way a fresh-per-buffer order-0 table cannot
  match. Closed, negative. S1-P6 has no further small-slice avenue left
  that respects the crate's own constraints: bit-decomposed coding
  shipped without reaching the floor, the incremental-cumulative
  direction is `FORMAT_VERSION`-bump-class, explicit AVX2 is blocked by
  `forbid(unsafe_code)` (ADR-0017), and both tANS directions (whole-
  buffer automatic candidate, LZ-preserving literal-stage swap) lose on
  bits/byte. Reopening this lead needs a genuinely new idea, not a next
  slice of what is already here.
  The standalone tANS module and its two measurement bins were deleted
  (issue #908); the last tree carrying them is cfdc5e2 ("deslop: collapse
  sse.rs's Sse/LogitSse twins onto one Table (#944)"), so a reopening
  starts from `git show cfdc5e2:src/tans.rs`. The measurements above stay.
  Encode's own second was profiled for #1309: S2-A121 (stage split, the
  published figure is a contended wall-clock), S2-A122 (independent blocks,
  measured, not wired); S2-A125 and S2-A126 wired two blocks and then two
  trials at once.
- S2-A103 | REJECTED | Re-checked S2-A80/it129's explicit-SIMD blocker
  against an external claim (operator-forwarded article, "State of SIMD
  in Rust 2026") that Rust 1.87 stabilized calling platform intrinsics
  without wrapping each one in `unsafe`. Verified the condition it129
  named has not changed: the stabilization moves where `unsafe` sits
  (once per `#[target_feature]` dispatch boundary, not once per
  intrinsic) but does not remove it there, since the compiler still
  cannot prove a runtime-detected feature is present at the call site
  without one; `src/lib.rs:4`/`src/bin/mothergod.rs:1` still carry
  `#![forbid(unsafe_code)]` (checked against the tree, not memory), which
  forbids that one call site same as it forbade the old per-intrinsic
  ones. `std::simd` (the only route with zero `unsafe` anywhere) is
  still nightly-only per the same article; `rust-toolchain.toml` still
  pins `channel = "stable"` (checked).
  | Mechanism: policy conflict, unchanged (kind `wild`, no candidate,
  nothing to measure).
  | Closes the re-check. Explicit SIMD stays closed until ADR-0017
  itself is revisited; a future re-check should look for stable
  portable SIMD or a crate-wide unsafe-boundary carve-out, not another
  intrinsics-ergonomics stabilization. `research/progress.jsonl` it169.
- S1-P7 | RESOLVED 2026-09-01, closed by it124/ADR-0041 | Production
  hardening: streaming mode, frozen format spec v1. The fuzzing half landed: targets S2-A25, scheduled CI
  S2-A53, remaining fuzz scope named in S2-A53. First slice toward the
  streaming-mode half: S2-A70 (a precondition, not the streaming API
  itself). First slice of the bounded-memory-decode half, a separate
  thread from S2-A70's ring-buffer precondition: S2-A71
  (`mothergod::decompress_bounded`, a caller-configurable ceiling below
  `codec::MAX_DECODED_LEN`, not the streaming/block API itself either).
  Streaming mode and frozen format spec v1 remain untouched; streaming
  mode's ring-buffer design also depends on how filter-undo interacts
  with a bounded output buffer, a second obstacle beyond S2-A70's LZ-loop
  precondition, per S2-D4 — decided 2026-08-30: scope the ring-buffer
  decoder to `Identity`/`Delta`/`Bcj` frames, `Transpose` keeps today's
  whole-buffer path, no `transpose` redesign required. The decision's own
  prerequisite (a public predicate so a caller can reason about the split,
  not a silent fallback) landed as S2-A72. Scoping the ring-buffer decoder
  itself before writing it found it is not decomposable into a small
  standalone primitive the way S2-A70/S2-A71/S2-A72 were: S2-D5. S2-D5's
  combined sink-abstraction-plus-real-caller slice, narrowed to
  `Candidate::Identity` (the one candidate needing no filter-chunking work
  first), landed as S2-A73: `mothergod::decompress_to_writer`. `Delta`'s
  turn, S2-A74: `filters::delta::Undo` gives the delta transform its own
  incremental decode form, wired into the same streaming path Identity
  uses. `Bcj`'s turn, S2-A75: `filters::bcj::Undo` gives the bcj transform
  its own incremental decode form (lookahead, not lookback, unlike
  `Delta`), wired into the same streaming path. Streaming-mode scope is now
  closed for every candidate but `Transpose`, excluded by design per S2-D4.
  Remaining S1-P7 scope, closed here: the frozen format spec v1 half.
  ADR-0041 rules on issue #422's two questions — the format is ready to
  freeze now (a live research lead never gates it, since a model-class
  change lands as a new `FORMAT_VERSION` under hard rule 5 regardless),
  and freezing means a stability commitment at the current version, not
  reverting the wire byte to 1. `docs/format/SPEC.md`'s status flips from
  "DRAFT/unstable" to "stable, frozen": every version it documents (2, 3)
  decodes forever, and CLAUDE.md hard rule 5's "unless an ADR drops one"
  carve-out is retired for those versions (version 1's retirement,
  ADR-0026/ADR-0028, predates the freeze and stands). No `FORMAT_VERSION`
  bump, no code change — a policy commitment about future ADRs, not a
  wire change. Both halves of this lead are now closed.
- S2-A70 | ACCEPTED | `codec::decode` now rejects a match distance beyond
  `lz::WINDOW`, not just beyond the output written so far
  (ROADMAP M4's bounded-memory decode guarantee, a precondition for
  S1-P7's streaming-mode half). `OFFSET_BUCKETS` (21) lets the offset
  model's bucket-20 residual bits represent a decoded value up to
  `2 * WINDOW - 1`; the encoder's match finder (`insert_and_find`) never
  searches past `WINDOW`, so any real bitstream's distance already fits,
  but nothing in `copy_checked`'s `distance <= output.len()` check ever
  enforced the tighter bound. Left unrejected, an adversarial payload
  could force this decoder to keep output far past what any real
  bitstream needs to reference — the actual blocker for ever making
  decode's memory O(window) instead of O(declared_len): a future
  ring-buffer decoder physically cannot satisfy a request the wire
  format didn't already guarantee stays in-window. Checked once, at the
  match-token's own distance decode (before `RepCache::push_front`), not
  again on the rep path: `RepCache::initial()`'s defaults ([1, 4, 8]) and
  every value `push_front`/`promote` ever place in it originate from a
  match distance that already passed this check, so the invariant holds
  by construction. | No bpb measurement: rejects input no real encoder
  produces, so `bench::baseline`'s 11 cases are unchanged (`baseline_gate
  check`: no regression, finals reports fresh); `research/progress.jsonl`
  records this as `kind: "patch"` with null deltas, it118. | New unit
  test `match_distance_beyond_window_is_rejected`, hand-crafted the same
  way `bad_match_distance_is_rejected_not_panicking` already is: a single
  match token coded through a real `Encoder`, distance one past `WINDOW`,
  asserting `Error::Corrupt`. `cargo x check`: 4 stages green. Remaining
  S1-P7 streaming-mode scope: the ring-buffer decoder itself (replacing
  `output: Vec<u8>` with a fixed `WINDOW`-sized buffer and a sink for
  bytes that fall out of it) and the frozen format spec v1 half, both
  untouched by this slice.
- S2-A71 | ACCEPTED | First slice of ROADMAP M3's seventh standing lead
  (S1-P7, production hardening: streaming mode, frozen format spec v1)
  addressing the bounded-memory-decode half by a different mechanism than
  S2-A70's ring-buffer precondition: `mothergod::decompress_bounded(input,
  max_len)`, a new public function alongside the unchanged
  `mothergod::decompress`, lets a caller supply its own output-size
  ceiling instead of always accepting `codec::MAX_DECODED_LEN`'s 256 MiB.
  `max_len` is clamped to `MAX_DECODED_LEN`, never raised past it: that
  constant is the only ceiling this decoder's worst-case decode time has
  been measured against (S2-A27), so a caller can tighten its own memory
  budget but cannot use this function to relax the safety-tested bound.
  `codec::decode` gained the same `max_len: u32` parameter, replacing its
  internal use of the `MAX_DECODED_LEN` constant directly (`decode`'s
  sole external call site, `decompress_bounded`, passes the
  already-clamped value); its one internal call site inside
  `mothergod::decompress` is now a thin wrapper calling `decompress_bounded`
  with `codec::MAX_DECODED_LEN`, so existing behavior is unchanged
  bit-for-bit. `Method::Stored`, which `codec::decode` never sees
  (`decompress`/`decompress_bounded` handle it directly, since it has no
  declared-length field of its own), gained its own `max_len` check
  against the payload's own byte count, but only when a caller's `max_len`
  is strictly tighter than `MAX_DECODED_LEN`: unlike `Method::Lz`'s
  declared-length field, a stored payload's length is read straight from
  `input` and is never spoofable past it, so `MAX_DECODED_LEN` itself buys
  it no safety margin, only a compatibility break — review caught a first
  version that bounded it unconditionally, which would have made
  `decompress` reject any incompressible input at or past 256 MiB that
  round-tripped on `main`, violating hard rule 1 for a real, reachable
  input class (PR #377 review thread). No `FORMAT_VERSION` bump and no ADR:
  `docs/format/SPEC.md` already names this ceiling "a decoder policy, not
  a wire-format field," and this slice only makes that policy
  caller-configurable within the one value already proven safe, changing
  no bit on the wire. A second review round caught two more gaps in the
  same PR: `Error::TooLarge(u32)`'s `Display` impl still named
  `codec::MAX_DECODED_LEN` unconditionally as "this decoder's maximum,"
  false the moment `decompress_bounded` rejects at a caller's tighter
  bound instead; and `codec::decode`'s `max_len` parameter went
  unclamped internally, relying entirely on `decompress_bounded` (its
  only in-crate caller) to have clamped first, a guarantee that lived
  only in a doc comment for a `#[doc(hidden)]`-but-`pub` function any
  dependent crate can call directly. Fixed by widening `Error::TooLarge`
  to `{ len: u32, max: u32 }` (source-level break, pre-1.0, no
  `FORMAT_VERSION` implication) so the message names the bound actually
  violated, and by adding `let max_len = max_len.min(MAX_DECODED_LEN);`
  as `decode`'s first line, a no-op at its one sanctioned call site and
  a real guarantee for any other. | 7 new unit tests (`codec.rs`'s
  `caller_supplied_max_len_below_max_decoded_len_is_honored`,
  `decode_clamps_a_max_len_above_max_decoded_len` (the second round's
  finding); `lib.rs`'s
  `decompress_matches_decompress_bounded_at_the_max`,
  `decompress_bounded_rejects_an_lz_frame_over_its_own_tighter_bound`,
  `decompress_bounded_rejects_a_stored_frame_over_its_own_tighter_bound`,
  `decompress_bounded_clamps_a_max_len_above_max_decoded_len`,
  `decompress_roundtrips_a_stored_payload_past_max_decoded_len` (the
  first round's boundary finding, built via `build_frame` directly
  rather than `compress` to avoid running the LZ encoder over 256+ MiB),
  plus every existing `codec::decode` call site and `Error::TooLarge`
  construction updated for the new parameter/shape, including S2-A70's
  own new `match_distance_beyond_window_is_rejected` test landed just
  ahead of this slice); the bench crate's
  `baseline_gate check` still reports the existing 11 cases with no
  regression and both finals reports fresh, confirming this change
  touches no encoded bitstream. `cargo x check`: 4 stages green. | No bpb
  measurement: `research/progress.jsonl` records this as `kind: "patch"`
  with null deltas, it119. Remaining S1-P7 scope: the streaming/block API
  itself (this slice is bounded-memory-decode only, still a single-shot
  whole-buffer call, same as S2-A70's ring-buffer precondition being
  unwired) and the frozen format spec v1.
- S2-D4 | DEBT | Issue #380: streaming decode (S1-P7's streaming-mode
  half, ROADMAP M4) is blocked by more than the LZ token loop. `codec::
  decode` calls `undo_filter(candidate, output)` once, after the token
  loop finishes, over the complete buffer. S2-A70's `WINDOW` guard makes
  the token loop itself close to streamable — nothing before
  `output.len() - WINDOW` can ever be referenced again — but
  `undo_filter`'s four candidates aren't uniformly streaming-compatible:
  `filters::delta::decode` and `filters::bcj::decode` are sequential with
  small fixed lookback (a stride, or the 5-byte call/jmp instruction),
  but `filters::transpose::decode` writes `out[i]` scattered across the
  *entire* buffer in column-major order (`for start in 0..columns { ...
  out[i] = data[pos]; i += columns }`) — output isn't produced in address
  order even though the total length is known upfront, so a sequential
  `Write` sink can't consume it incrementally; it needs either full
  buffering or a seekable sink. `Candidate::Transpose` isn't a rare
  corner case: `filters::select::pick` shortlists it whenever a probe's
  column-wise order-1 entropy beats identity/delta/BCJ (fixed-record-width
  data, `JOURNAL` S1-A2's x-ray dataset), so a streaming design that only
  handles the LZ loop would silently stop bounding memory whenever the
  encoder picked `Transpose` — a leaky guarantee a caller can't reason
  about, since filter choice is an internal encoder heuristic. Named fix,
  either: (1) redesign `transpose` to decode against a seekable/blocked
  sink, or (2) scope true streaming decode to `Identity`/`Delta`/`Bcj`
  frames only, falling back to today's whole-buffer path for `Transpose`
  and documenting the split precisely in the public API. No code changed;
  investigation only, while scoping S1-P7's top-of-list slice before
  committing to one.
  **Decision (2026-08-30): (2).** Redesigning `transpose` around a
  seekable or blocked sink (option 1) makes every future streaming caller
  either provide seekable output or accept the block-size/complexity cost
  of a second decode strategy for one filter, to buy a guarantee real
  frames may not even need — `filters::select::pick` chooses `Transpose`
  only when it wins probe entropy, so most frames already qualify for
  streaming under option 2 with no redesign. Option 2 also decomposes:
  the ring-buffer decoder (S2-A70's named remaining piece) can be built
  and tested against `Identity`/`Delta`/`Bcj` alone, with `Transpose`
  unchanged, rather than gating that work on a `transpose` rewrite first.
  The public streaming API MUST surface this split explicitly (e.g. a
  queryable "does this frame decode incrementally" predicate derived from
  the frame's stored `Candidate`, not a silent fallback) so a caller can
  reason about its own memory bound; no code implements this yet. |
  Remaining S1-P7 streaming-mode scope, decision made, implementation
  still open: the ring-buffer decoder itself, scoped to
  `Identity`/`Delta`/`Bcj` per the decision above, `Transpose` frames
  keeping today's whole-buffer `undo_filter` path.
- S2-A72 | ACCEPTED | S2-D4's own named prerequisite: `mothergod::
  decodes_incrementally(input)`, a new public function that reads a
  frame's header and (for `Method::Lz`) its 2-byte filter selector, and
  reports whether the frame's filter choice is one the future ring-buffer
  decoder will handle (`Identity`/`Delta`/`Bcj`) or not (`Transpose`) —
  without decoding any of the payload. Ported no archive behavior; this
  predicate has no precedent, since the archive never bounded decode
  memory at all. `Method::Stored` always answers `true`: it has no filter
  step, so nothing about it depends on the split S2-D4 decided. Shares its
  header parsing with `decompress_bounded` via a new private `parse_header`
  helper (`MAGIC`/`FORMAT_VERSION`/`Method` dispatch, previously inlined
  in `decompress_bounded` alone), so the two functions' idea of a
  well-formed header cannot drift apart. No `FORMAT_VERSION` bump: reads
  an existing wire field, writes nothing, changes no bit any encoder
  produces. | 6 new unit tests (`lib.rs`): a `Method::Stored` frame, each
  of `Identity`/`Delta`/`Bcj` hand-built via a new `lz_frame_header` test
  helper (which also de-duplicated two existing tests' identical inline
  header-building), `Transpose`, a malformed filter selector
  (`Error::Corrupt`), a payload truncated before the filter selector
  (`Error::Truncated`), and a bad-magic frame proving the shared
  `parse_header` errors propagate. `cargo x check`: 4 stages green,
  240 lib tests (up from 234); `baseline_gate check`: 11 cases, no
  regression, both finals reports fresh — no codec or bitstream path
  touched. | No bpb measurement: `research/progress.jsonl` records this
  as `kind: "patch"` with null deltas, it120. Remaining S1-P7
  streaming-mode scope, unchanged: the ring-buffer decoder itself.
- S2-D5 | DEBT | Scoped S1-P7's named remaining piece (the ring-buffer
  decoder itself) before writing it, the same "primitive first" order
  S2-A64/S2-A70/S2-A71/S2-A72 each took for their own leads. It does not
  decompose the same way. Built a standalone `Window` type in `src/lz.rs`
  (fixed-capacity ring buffer over `WINDOW` bytes, tracking an absolute
  write position, handing each byte to a caller-supplied sink the instant
  it is produced so nothing is retained past what a future match/rep
  distance could still reference) plus differential unit tests against
  `copy_checked`'s overlapping-run semantics (distance shorter than
  length, the max-distance boundary case, before-the-start rejection,
  many wraps past a small test capacity). `cargo x lint` rejected it
  outright: `dead_code` fires on the plain `lib` clippy target (not just
  `--all-targets`, which also runs the `lib test` target where
  `#[cfg(test)]` usage does count) because nothing in non-test code ever
  constructs a `Window` — S2-A2's escape (`pub mod filters`, reachable as
  external library surface without any in-crate caller) does not apply
  here, since an internal ring buffer is not a defensible standalone
  surface for 0.1 the way a reversible filter transform is (`library-
  surface-0-1`, PR #360), and every other lead's "unwired" first slice
  (S2-A2/A3/A4's filters aside) was in fact wired to a real caller
  immediately: S2-A70 modified `decode`'s existing check in place,
  S2-A71/S2-A72 are new `pub` functions `decompress`/`decompress_bounded`
  or a real embedder can call directly and this crate's own tests
  exercise as such. `Window` had neither.
  Tried making it real by wiring it into today's `codec::decode` as a
  drop-in replacement for `copy_checked`, reading match/rep copy sources
  through the ring buffer instead of `output[start + k]`. This is worse
  than dead code, not better: `decode`'s public contract still returns a
  fully-resident `Vec<u8>` (nothing about this slice changes that), so
  every call would carry `output` (already retaining everything) *and* a
  redundant `WINDOW`-sized (1 MiB) `Window` buffer duplicating output's
  own tail, for zero benefit — a straight memory regression on the one
  path real callers use today, the opposite of `rust-craft`'s mechanical-
  sympathy discipline. A ring buffer only pays for itself once something
  downstream actually stops retaining the bytes it evicts; short of that
  pairing, it is pure overhead.
  Mechanism, stated generally: S1-P7's remaining piece is not "a ring
  buffer" plus "wire it in" as two separate slices, because the first
  half has no honest standalone value — the value only exists at the
  seam between the ring buffer and a real sink that discards old bytes,
  and today's `decode`/`decompress`/`decompress_bounded` all promise a
  complete `Vec<u8>` result, so none of them has such a seam yet. The
  next real slice has to land the ring buffer and a genuine bounded-
  memory caller together, not as a tested-but-unused primitive first.
  Narrowest honest shape for that combined slice, given `filters::delta`
  and `filters::bcj` are still whole-slice functions today (S2-A2/S2-A4's
  own "forward accumulation"/"never re-examined" descriptions say the
  *algorithms* are streaming-compatible, but the current code is not
  chunked): a new sink-based decode path scoped to `Candidate::Identity`
  only (`undo_filter`'s no-op case — the LZ loop's own output already
  is the final byte stream, nothing to buffer after it), exposed as a
  real public function real callers can reach (e.g. a `Write`-targeting
  `decompress_to_writer`, falling back to today's whole-buffer `decode`
  then one bulk write for every other `Candidate`, matching S2-D4's
  `Identity`/`Delta`/`Bcj`-streams/`Transpose`-buffers split at least for
  the one candidate that needs no filter-chunking work first). Streaming
  `Delta`/`Bcj` is separate, smaller follow-on scope once each filter
  gains an incremental decode form; `Transpose` stays excluded per
  S2-D4. No code merged from this investigation: the `Window` type and
  its tests were reverted in full, `research/progress.jsonl` gains no
  row (an obstacle-only investigation, same as S2-D4's own). Remaining
  S1-P7 streaming-mode scope: the combined sink-abstraction-plus-real-
  caller slice above, sized for its own dedicated PR rather than a
  heartbeat aside.
- S2-A73 | ACCEPTED | S2-D5's combined sink-abstraction-plus-real-caller
  slice, narrowed to the one candidate it named as needing no
  filter-chunking work first: `mothergod::decompress_to_writer(input,
  max_len, writer)`, writing decoded bytes to any `std::io::Write`
  incrementally instead of collecting a `Vec<u8>`. `lz::Window`, a
  fixed-`WINDOW`-capacity ring buffer (absolute write position mod
  `WINDOW`, so a byte older than `WINDOW` pushes is silently overwritten —
  sound because `ensure_within_window` already rejects any legitimate
  reference to it), replaces `codec::decode`'s `output: Vec<u8>` on a new
  `codec::decode_identity_streaming` path taken only when the frame's
  filter selector is `Candidate::Identity`: the one candidate whose
  `undo_filter` step is the identity transform, so the raw LZ token stream
  this path replays *is* the final output, nothing left to buffer
  afterward. Every other candidate (and `Method::Stored`) falls back to a
  whole-buffer `decode` plus one bulk `write_all`, matching S2-D4's
  `Identity`/`Delta`/`Bcj`-streams/`Transpose`-buffers split for exactly
  the slice that needs no further filter work — `Delta`/`Bcj` streaming
  remains open, named in the S1-P7 lead entry above. | No bpb measurement:
  capability patch, no codec/bitstream change (`encode`/`decode` both
  untouched; `decode_to_writer`'s Identity path is new code alongside
  them, not a modification to either) — `baseline_gate check`: 11 cases,
  no regression, finals reports fresh, confirming it. | Mechanism proving
  the ring buffer's per-byte updates match `decode`'s batch ones: a
  match/rep copy's `Context::after_copy(&output[start..])` folds
  `word_hash` over the whole copied run and takes `prev1`/`prev2` from its
  last two bytes; calling the existing public `after_copy` once per byte
  with a one-element slice, in order, is exactly equivalent (each call's
  output feeds the next call's `self`, so the fold and the last-two-bytes
  tracking both telescope to the same final state a single multi-byte call
  would reach) — verified by inspection, not by adding a second
  parallel-but-separate implementation to keep in sync. A copy's source
  distance from the *current* write position stays constant through its
  own loop even for an overlapping run (distance < length): both the
  current and source position advance by one per byte, so their
  difference never changes, the same identity `copy_checked`'s
  one-byte-at-a-time loop already relies on. `cargo x lint`'s
  `dead_code` objection that sank S2-D5's standalone `Window` does not
  apply here: `Window` has a real in-crate caller
  (`decode_identity_streaming`) from the same commit that introduces it.
  | 21 new tests: `lz::Window`'s own (push/get, an overlapping-run replay
  matching `copy_checked`'s doc-comment shape, wraparound past `WINDOW`
  capacity leaving in-range bytes undisturbed); `codec`'s existing
  `roundtrip` fixtures (empty, single byte, all-literals, a long
  single-byte run, cyclic data, pseudo-random bytes, binary data with
  zero bytes, the founding archive source, the 50x-repeat shrink case)
  extended to also assert `decode_to_writer`'s output byte-for-byte
  against `decode`'s, plus the columnar-drift fixture proving the
  non-Identity fallback; `decode_to_writer`-level adversarial tests
  (bad match distance, distance beyond `lz::WINDOW`, declared length past
  `MAX_DECODED_LEN` on both the Identity and fallback paths, a writer
  that always fails proving its error comes back unwrapped rather than
  folded into the decode-error wrapping); `decompress_to_writer`-level
  tests mirroring `decompress_bounded`'s own (Stored/Lz parity with
  `decompress`, a Stored frame over a tighter bound, an unsupported
  version, a failing writer). None of the 1 MiB wraparound path is
  exercised through the full codec (a real round trip that size is
  minutes-scale per S2-A17's own note on `parse_optimal`); it is
  unit-tested directly on `Window` instead. `research/progress.jsonl`
  it121. Full record: this entry, S1-P7 lead entry updated above.
- S2-A74 | ACCEPTED | `Delta`'s turn at S2-A73's remaining scope
  (`Delta`/`Bcj` streaming, `Transpose` staying excluded per S2-D4).
  Unlike `Identity`, `Delta`'s `undo_filter` step is not a no-op, but it
  is a small fixed-lookback accumulate (`out[i] = out[i-stride] +
  data[i]`), so it undoes one byte at a time with no more state than the
  last `stride` bytes it has itself produced — new `filters::delta::Undo`,
  differentially tested against the batch `decode` it shadows (feeding it
  `encode`'s output one byte at a time must reproduce the original
  input, across strides 1 through 255, the full range an adversarial
  header byte can request, not just `pick`'s own `MAX_DELTA_STRIDE` (96)
  ceiling). Wired into `codec::decode_to_writer`'s existing streaming
  path (S2-A73's `decode_identity_streaming`, renamed
  `decode_undoable_streaming` and generalized over a new `StreamUndo`
  enum) rather than adding a parallel path: `window` still holds the
  *filtered* byte stream throughout, since match/rep distances reference
  positions in what the encoder's LZ pass actually saw (`apply_filter`
  runs before `encode_tokens`) — only the byte handed to `writer` differs
  per candidate, threaded through both the literal branch and
  `copy_streamed`'s per-byte loop, never `window` or `context`, which stay
  on the filtered stream unchanged. `Bcj` and `Transpose` are unaffected,
  still routed to `decode`'s whole-buffer path. | `cargo x check`: 4
  stages green. `baseline_gate check`: 11 cases, no regression, both
  finals reports fresh — `encode`/`decode` both untouched, this only adds
  a second streaming path alongside them. 8 new `Undo` unit tests
  (differential against `decode`, matching its own empty/shorter-than-
  stride/wrapping-overflow/various-strides cases); one existing
  integration test renamed and tightened
  (`roundtrip_columnar_drift_data_selects_delta_and_streams_it`, now
  pinning the kind byte to 1 (`Delta`) rather than just non-identity,
  since this fixture is the only regression coverage of
  `decode_undoable_streaming`'s `Delta` path through a real `encode()`
  trial); one new crafted test
  (`decode_undoable_streaming_delta_path_covers_copy_streamed_too`)
  building a `Candidate::Delta` frame directly from a short repeating
  filtered pattern, bypassing `pick`'s trial selection, because
  `columnar_drift_data`'s random walk gives `parse_optimal` no repeat
  long enough to price a match over literals — without it, `copy_streamed`'s
  own `undo.apply` call would have shipped unexercised. | No bpb
  measurement: capability patch, no codec/bitstream change.
  `research/progress.jsonl` it122. Full record: this entry, S1-P7 lead
  entry updated above.
- S2-A75 | ACCEPTED | `Bcj`'s turn at S2-A74's remaining scope (`Transpose`
  staying excluded per S2-D4). Unlike `Delta`'s fixed lookback, `Bcj`'s
  `undo_filter` step needs fixed *lookahead*: whether a filtered byte starts
  an instruction is decidable the instant it arrives (`0xE8`/`0xE9` or not),
  but rewriting that instruction's operand needs the four bytes that follow
  it — not yet available when the opcode byte itself reaches the streaming
  decoder. New `filters::bcj::Undo`: `apply(filtered_byte) -> Resolved`, a
  fixed-capacity (`INSTRUCTION_LEN`, 5) buffer type avoiding a heap
  allocation per byte in the hot loop (`rust-craft` skill), resolving to
  zero bytes while buffering a candidate instruction's still-incoming
  operand, one byte immediately for a non-opcode byte, or all 5 the instant
  an operand completes; `finish() -> Resolved` flushes a trailing opcode
  byte seen too close to the stream's end to resolve, the same
  too-short-for-any-instruction case `rewrite`'s own scan bound leaves
  untouched. Differentially tested against `decode` by feeding `encode`'s
  output through `apply` one byte at a time (plus a trailing `finish`)
  across empty/too-short/no-opcode/adjacent-instructions/wrapping-overflow/
  jmp fixtures. Wired into `codec.rs`: `StreamUndo` gained a
  `Bcj(bcj::Undo)` variant, and its `apply` method changed shape — it now
  takes the writer directly (`apply(byte, writer) -> io::Result<()>`)
  rather than returning a byte for the caller to write, since `Bcj`'s
  output length per call varies (0/1/5) where `Identity`/`Delta`'s is
  always 1; this unifies all three under one call shape without a shared
  buffer type crossing the `filters`/`codec` boundary. A new
  `StreamUndo::finish(writer)` call after `decode_undoable_streaming`'s
  token loop flushes `Bcj`'s trailing bytes (a no-op for
  `Identity`/`Delta`). `decode_to_writer` now dispatches `Candidate::Bcj`
  to the streaming path instead of the whole-buffer fallback; only
  `Transpose` still falls back. `decompress_to_writer`'s and
  `decodes_incrementally`'s doc comments, stale since S2-A74 shipped Delta
  streaming without updating them, now name all three streaming candidates.
  | `cargo x check`: 4 stages green, 276 lib tests (up from 267).
  `baseline_gate check`: 11 cases, no regression, both finals reports fresh
  — `encode`/`decode` both untouched. 2 new codec-level tests: a call-dense
  fixture (many `call rel32` instructions targeting the same absolute
  address, mirroring `filters::select::pick`'s own opcode-density fixture)
  proving `encode()` actually selects `Candidate::Bcj` and the streaming
  path reproduces `decode()`'s output; a hand-built `Candidate::Bcj` frame
  from a repeating filtered instruction, exercising `copy_streamed`'s own
  undo call the same way S2-A74's `Delta` fixture did.
  `streaming_falls_back_to_decode_for_non_identity_declared_length_over_the_max`
  renamed and repointed at `Candidate::Transpose`, the one candidate still
  on the fallback path, since `Bcj` no longer is. | No bpb measurement:
  capability patch, no codec/bitstream change. `research/progress.jsonl`
  it123. Full record: this entry, S1-P7 lead entry updated above.
- S1-P8 | RESOLVED 2026-09-26, closed by S2-A102 (`FORMAT_VERSION` 5,
  ADR-0052) | GLN-style predictors / more experts (2026 AIT Challenge
  entries), only after SSE. First slice, S2-R20: LZMA's own "matched
  literal" byte (the byte at the current rep0 distance back from the
  position being coded), generalized as a ninth additive expert through
  this project's proven recipe (S1-P5's column expert, S1-P3's PPM
  expert), deliberately not the from-scratch GLN gating architecture
  this lead's own name still names (declined near S2-A99 under a single
  session's time budget). Train net **-0.007642 b/B** (7 of 11 improved,
  `sqlite_like_records` **-0.046757** the single largest train move any
  S1-P2/S1-P3/S1-P8 additive-expert slice has measured); sealed split:
  `access_log` -0.003024 improved, `gradient_image` +0.003002 regressed.
  **Rejected**: corpus policy's accept rule fails outright on the sealed
  regression alone. Full numbers and mechanism: S2-R20's own entry.
  Second slice, S2-R23: a genuinely different signal per S2-R20's own
  remaining-scope note — a from-scratch hash-based match model (its own
  hash table over the reconstructed byte stream, independent of
  [`crate::lz`]'s parse), weight-keyed by match length so a long confirmed
  match earns trust a short/incidental one never does. Train net
  **-0.001661 b/B** (mean; `json_records` -0.022140 and `base64_wrapped`
  -0.010033 carried the improvement); sealed split: `access_log` -0.004661
  improved, `gradient_image` **+0.000245** regressed — tiny (12x smaller
  than S2-R20's own deciding regression, 47x smaller than S2-R22's) but
  real and reproducible. **Rejected**: corpus policy's binary
  no-validation-regression rule draws no size exception. Full numbers and
  mechanism: S2-R23's own entry. Third slice, S2-R24: S2-R23's own
  remaining-scope note's first untried option, hard-suppress a fresh,
  unconfirmed guess (`match_len_bucket` `0`) at the mixing site itself
  instead of letting a learned weight decide it, so it contributes exactly
  as much as no candidate at all: nothing. Sealed `gradient_image` regression
  essentially eliminated (**+0.000000151 b/B**, noise-floor, vs S2-R23's
  +0.000245), confirming the hypothesis that unconfirmed guesses were the
  regression's source. But train net flips to **+0.000102 b/B** (regressed,
  7 of 11 worse): the suppressed bucket carried real signal too;
  `json_records`'s improvement collapsed from S2-R23's -0.022140 to
  -0.003526, and `x86_dense_code` — a large regression under every prior
  mechanism (S2-R20 +0.003781, S2-R22 +0.007659, S2-R23 +0.006163) — stayed
  large at **+0.004056**, this slice's own largest train regression;
  `sqlite_like_records`, this lead line's own named residue target, moved
  only to +0.000006 (near-neutral, still not a win). **Rejected**:
  corpus policy's accept rule fails on the train side this time, the
  mirror image of S2-R20/S2-R22/S2-R23's sealed-side failures. Full
  numbers and mechanism: S2-R24's own entry. Remaining S1-P8 scope: four
  structurally independent mechanisms (S2-R20's mixing weight, S2-R22's SSE
  axis, S2-R23's length-gated weight, S2-R24's hard length-threshold
  suppression) have each traded off between `gradient_image`'s tax and
  real train-side signal without clearing both bars at once, the same
  "unclear, no further named branch" state S1-P2/S1-P3 both reached.
  Slice S2-R25 changed the mixing rule instead of
  adding a fourth signal: PAQ7-style logit-domain mixing of the same six
  experts, the transfer pair a GLN is built on. Train net **-0.085830
  b/B** at its train-tuned rate, ten of eleven cases improved, the largest
  train effect this lead has measured; rejected on `gradient_image`
  **+0.000346**, a sealed margin that flips sign with the mixing learning
  rate rather than holding the wall the three signal slices hit. Full
  record in S2-R25's own entry. What is left is a rate schedule in place
  of S2-R25's fixed learning-rate constant (an annealed or count-derived
  step, since that slice's sealed failure is a hyperparameter knife edge
  rather than the wall the three signal slices hit), the from-scratch GLN
  gating architecture this lead's own name still names (declined near
  S2-A99, again after S2-R23, and a third time after S2-R24, under a
  single session's time budget every time), or accepting this lead's
  ceiling absent one. Sixth slice, S2-A101: that rate schedule, a
  per-weight-key step size decaying from S2-R25's 0.006 toward its 0.002
  as the key's weight vector takes steps. Train net **-0.090784 b/B** at
  its train-tuned decay, more than either constant rate reached; both
  sealed kinds improved (`gradient_image` **-0.009122**). **Accepted**,
  unwired; full record in S2-A101's own entry.
- S2-A52 | ACCEPTED | Silesia counterpart to S2-A45's Canterbury-facing
  `finals_report`: a new `silesia_report` binary (`bench`'s `corpus-fetch`
  feature) fetches each of Silesia's 12 individually pinned
  `bench/corpus.toml` entries (filtered by `corpus == "silesia"`, not a
  second hardcoded name list), decompresses with the already-tested
  `decompress_silesia`, and would write `docs/benchmarks/silesia.md` via
  the same `finals::format_report` `finals_report` already uses.
  Capability only, not run: `finals_report`'s own module doc measured
  Silesia's smallest file (`xml`, 5.3 MB) at 39s (~0.14 MB/s), so the full
  ~200 MB corpus is on the order of half an hour — too slow for a by-hand
  PR turn, the same call `finals_report` already made for Silesia's
  absence; this slice stops at capability, the same shape `finals_report`
  itself landed in (#252) before `canterbury.md` was generated in a
  follow-up (#253). `format_report` gained a `generator_bin` parameter
  (was hardcoded to say "finals_report" in every report's regeneration
  line, which would have made a Silesia report lie about which binary
  produced it) so both callers name themselves correctly. Also collapsed
  a real duplicate noticed while adding a third copy: `repo_root()`
  existed once in `finals_report.rs` and once in
  `render_baseline_graph.rs`; both now call a single
  `mothergod_bench::repo_root()`. `date -u` timestamp logic similarly
  consolidated into `mothergod_bench::reference::generated_at()`, shared
  by `finals_report` and `silesia_report` (kept out of
  `render_baseline_graph`, which isn't built with `corpus-fetch` and
  shouldn't need to be). | New tests:
  `format_report_names_its_generator_binary`,
  `generated_at_produces_an_iso8601_utc_timestamp`; full `cargo x check`
  clean; `cargo clippy -p mothergod-bench --all-targets --features
  corpus-fetch -- --deny warnings`, `cargo test -p mothergod-bench
  --features corpus-fetch --all-targets -- --include-ignored` (113
  passed, including the real-network
  `fetch_and_cache_smoke_tests_the_real_pins`), and `cargo doc -p
  mothergod-bench --features corpus-fetch --no-deps` all clean, matching
  `corpus-fetch-check.yml`'s exact commands; `baseline_gate check`
  unaffected (11 cases, no regression) since no codec code changed. | No
  bpb measurement: `silesia_report` has never been run, so there is no
  Silesia number to report yet — `progress.jsonl` records this as `kind:
  "patch"` with null bpb deltas, same reason as S2-A45. Remaining
  S1-D2/S2-D1 scope: an actual real Silesia run, by hand or via a
  scheduled workflow (issue #231).
- S2-A53 | ACCEPTED | Scheduled CI for S2-A25's fuzz targets, the
  remaining scope issue #53 named and issue #295 designed:
  `fuzz-check.yml` (#297) runs `decode_arbitrary` and `roundtrip`
  weekly, Sunday 06:13 UTC, offset from the other advisory sweeps, on
  Linux x64 only, 30s per target, nightly installed explicitly so a
  missing toolchain fails loudly instead of silently costing the first
  fuzz step its time budget. A found crasher fails the job, wakes the
  fixer via the alarm (ADR-0036), and uploads `fuzz/artifacts/` for
  promotion into `tests/adversarial/` as a regression seed.
  Deliberately single-OS, not #53's cross-OS `monster` suggestion:
  libFuzzer needs a nightly sanitizer-coverage rebuild per OS, and six
  instrumented rebuilds for a 30-second smoke check buy runner minutes,
  not coverage. | Verified locally before wiring (#295): 36,701
  executions of `decode_arbitrary` and 694 of `roundtrip`, no crashes,
  one 15s slow unit on a decode-amplification input matching the
  bounded-not-fast pattern S2-A25 first measured at 12s. First
  scheduled run 2026-08-30. | No bpb measurement: CI-coverage infra,
  not a ratio experiment; `progress.jsonl` records `kind: "patch"`
  with null deltas. Remaining M4 fuzz scope: cross-OS coverage in
  `monster`, the OSS-Fuzz application (needs an operator contact
  email, `blocked-on-human` when picked up), and an explicit
  allocation-limiter target beyond `MAX_DECODED_LEN`'s existing bound.
- S2-A54 | ACCEPTED | S2-A52 shipped `silesia_report` capability-only:
  Silesia's full corpus at the measured `xml` throughput (~0.14 MB/s
  single-threaded) is on the order of half an hour serially, too slow for
  one PR's by-hand turn. Closed that gap by parallelizing instead of
  waiting for a scheduled workflow: `mothergod_bench::reference::measure_all`
  runs one OS thread per file (`std::thread::scope`, no new dependency) —
  every file's measurement (`mothergod::compress` plus the three
  reference-compressor shells) touches only its own bytes, no shared
  mutable state, so spreading independent CPU-bound work across cores
  changes wall-clock time only, never which bytes get compressed or how.
  `finals_report` and `silesia_report` both call this one function now
  instead of each looping over its files in-process, collapsing a
  near-duplicate measurement loop that existed only because the two
  binaries fetch their corpora differently (tarball vs. 12 independent
  files) into one place that has nothing to do with that difference.
  | Measured: 8m20s wall clock (22m15s total CPU) on 4 cores for the full
  12-file, ~212 MB Silesia corpus, against the serial ~half-hour estimate
  `finals_report`'s module doc carried; `cargo x check` clean; `cargo
  clippy -p mothergod-bench --all-targets --features corpus-fetch --
  --deny warnings`, `cargo test -p mothergod-bench --features
  corpus-fetch --all-targets -- --include-ignored` (114 passed, up from
  113: the new `measure_all_measures_every_file_and_preserves_input_order`
  test), `cargo doc -p mothergod-bench --features corpus-fetch --no-deps`
  all clean, matching `corpus-fetch-check.yml`'s exact commands;
  `baseline_gate check` unaffected (11 cases, no regression) since no
  codec code changed. | Real Silesia numbers, landed in
  `docs/benchmarks/silesia.md`: aggregate 2.069848 bits/byte vs zstd
  -19's 1.996629 and xz -9e's 1.829058 (regret +0.240790 against the
  stronger reference); mothergod already beats both references outright
  on `ooffice` (regret -0.172963). Closes S2-D1/S1-D2's "real Silesia
  finals numbers" line and ROADMAP M2's report line, done by hand;
  nightly/weekly scheduling of either report is still unwired (a
  workflow file, `agent-system` scope, not this session's to land).
- S2-A55 | ACCEPTED | Issue #327: `canterbury.md`/`silesia.md` were
  regenerated by hand and could silently drift stale against the codec
  between hand-runs — confirmed live while landing this, not just
  theorized: they were last generated 2026-08-25, and every codec change
  since (S2-A48's binary-tree parse wiring, S2-A50's `PriceCounts::observe`,
  among others) had moved mothergod's numbers without either report
  following, e.g. `canterbury.md`'s `alice29.txt` read 2.589852 b/B,
  actually 2.587958. Closed without touching `.github/workflows/**`
  (this session's push identity cannot write workflow files; that path is
  the BDFL's alone, `agents/GOVERNANCE.md` "Push identity"): a
  `crate::baseline::fingerprint` (dependency-free 64-bit FNV-1a over
  `format_baseline`'s canonical text) embedded as an HTML comment in every
  report `finals::format_report` writes, naming the `bench/baseline.json`
  it was generated against. `baseline_gate check` (the existing required
  `ratio` job's own binary, no CI YAML changed) now also reads both
  reports and fails when either's embedded fingerprint doesn't match the
  current committed baseline — a content invariant against the committed
  files, not a PR-diff heuristic, so it holds regardless of which commit
  touched which file, and it needs no network fetch to check (only
  `finals_report`/`silesia_report` themselves, run by hand, need the
  real corpora). | `cargo x check` clean; `cargo clippy -p mothergod-bench
  --all-targets --features corpus-fetch -- --deny warnings` clean;
  `cargo run --release --features corpus-fetch --bin finals_report` and
  `--bin silesia_report` re-run to catch both reports up (see the
  Canterbury numbers above; Silesia's aggregate is unchanged within
  measurement, both reference-compressor numbers and mothergod's own,
  since no case in `bench/baseline.json`'s gate touches Silesia-shaped
  data specifically — the drift concentrated in the Canterbury text
  files SSE/binary-tree-parse work targets); `baseline_gate check` green
  against the refreshed reports. | Not a ratio experiment: no codec code
  changed in this PR, only the reporting layer catching up to already-
  recorded changes. Remaining scope this doesn't close: nightly/weekly
  regeneration scheduling is still unwired and still `agent-system`
  scope (a workflow file), same carve-out S2-A54 named.
- S2-A56 | ACCEPTED | S2-A9's own doc comment flagged the archive's
  `lz_opt` structure as "two DP rounds... not iterated to convergence"
  the day it was ported, and no slice had tested that gap since.
  `parse_optimal` now runs a third `dp_round`, reseeding its price table
  from the second round's own token sequence the same way the second
  round already reseeds from the first — pure repetition of an
  already-proven-correct step, not new DP machinery, so it carries none
  of S2-R2/S2-R3's wiring risk (a fresh `MatchFinder`, or intra-round
  price observation racing the forward pass). | `cargo x check` clean;
  the full `lz` module suite (40 tests) including the issue #179 speed
  guard (200,000-byte single-byte run, 0.15s for the whole module, well
  under the 15s bound — a third round adds a constant ~50% more
  `dp_round` work, not a new asymptotic cost); `tests/golden.rs`'s
  `fixtures_decode_and_reencode_to_the_pinned_frame` passed unchanged, no
  fixture regen needed — the pinned `v2-lz-repeated-text` fixture's parse
  already converged by round two, so its re-encode is bit-identical
  either way; this is still an encoder-only change per issue #290's
  ruling (`decode` untouched), just one this particular fixture happens
  not to exercise. | Measured on `bench::baseline`'s 11 train cases and
  the two sealed-only kinds (`access_log`, `gradient_image`), fixed
  seeds, `CASE_LEN` 50,000: net train effect ~−0.039 b/B, ten of eleven
  cases improved (`entropy_ladder_h6` −0.01104, `markov_h8_2_trap`
  −0.00624, `entropy_ladder_h4` −0.00736 carried most of it;
  `entropy_ladder_h8` flat), one regression within `TOLERANCE_BITS`
  (`base64_wrapped` +0.00144). Sealed split both improved: `access_log`
  −0.00112, `gradient_image` −0.00368 — no validation regression, unlike
  every S1-P2 wiring attempt so far (S2-R1's ladder tax, S2-R3's
  `access_log` regression). S1-P2's actual named target moved favorably
  but modestly (`json_records` −0.00256, `sqlite_like_records`
  −0.00096): real, but small enough that this slice does not claim to
  close S1-P2, which stays open at its S2-A51/S2-R3 stopping point — an
  observation rule limited to backtrace survivors, still unbuilt.
  `bench/baseline.json`, `docs/benchmarks/baseline.{md,svg}`, and (issue
  #327's fingerprint gate, S2-A55, now required) `canterbury.md`/
  `silesia.md` all regenerated to match: Canterbury aggregate 1.382712 ->
  1.381605 b/B (regret vs the stronger reference -0.020683 -> -0.021790),
  Silesia aggregate 2.069848 -> 2.068237 b/B (regret +0.240790 ->
  +0.239178) — both finals move the same direction as train/sealed, a
  small real win, not a regression the gate would have caught either way.
  Whether a fourth round keeps paying, and at what compress-time cost,
  is untested and a candidate next slice. Tested: see S2-R4, rejected on a
  sealed-validation regression despite a train win.
- S2-A57 | ACCEPTED | First slice of ROADMAP M3's third standing lead
  (S1-P3, PPM-style escape for literal contexts): a standalone
  `Ppm` primitive (`src/ppm.rs`), not yet wired into
  [`Literal`](crate::literal::Literal) or `codec.rs`, same shape S1-P1's
  first slice (S2-A40) and S1-P2's first slice (S2-A42) both took. Closes
  the gap `JOURNAL` S1-R4's near-miss diagnosis named: every adaptive
  table in this crate (`Model`, `Literal`'s six expert banks) Laplace-
  smooths every symbol to frequency 1 at construction, so "never observed
  in this context" and "observed once, decayed back near the floor" are
  indistinguishable in the table's own state — there is no representable
  escape signal a caller could act on. `Ppm` starts every symbol at
  frequency 0 instead, tracks the count of distinct symbols seen
  (`distinct`), and prices an unseen symbol's context as an explicit
  escape event under classic PPM Method C (escape frequency = distinct
  symbols so far, coding space `total + distinct`), with `encode`/
  `decode`/`encode_escape` driving the real range coder
  (`crate::coder`) the same way `Model::encode`/`decode` do, plus
  advisory `price_symbol`/`price_escape` (`-log2`, off the coding path,
  same `disallowed_methods` carve-out as `lz.rs`'s `PriceCounts::price`).
  Different from `JOURNAL` S1-R5 (rejected): S1-R5 blended every context
  unconditionally toward order-0, damaging the best-trained contexts
  most; `Ppm` only escapes a genuinely never-seen symbol, so a
  well-trained context essentially never pays the escape cost — the
  distinction S1-R4's diagnosis called for. | 12 unit tests: fresh-table
  escape is free and universal, observing a symbol clears only that
  symbol's own escape flag, `distinct` counts each symbol once regardless
  of repeats, a symbol's price falls as it recurs, escape price rises as
  one symbol dominates uncontested and is lower for a context that keeps
  discovering new symbols than one that stopped after its first (Method
  C's qualitative shape, proven, not just asserted), `encode`/
  `encode_escape`/`decode` panic on their documented misuse (coding an
  unseen symbol as real, escaping or decoding an empty table), a mixed
  real-symbol-and-escape sequence round-trips exactly through the real
  coder, and rescaling never turns a zero entry nonzero across 10,000
  repeats. `cargo x check` 4 stages green. | No bpb measurement: this
  primitive is not yet wired to any `Method` variant or reachable from
  `Literal`/`codec.rs`, so there is no champion to diff against —
  `progress.jsonl` records this as `kind: "patch"` with null bpb deltas,
  same reason S2-A40/S2-A42 did for their own first slices.
  `baseline_gate check` confirms no regression (unaffected, no coding
  path changed). Remaining S1-P3 scope: picking where the escape's
  lower-order fallback lands (order-0? one of `Literal`'s other five
  experts? a fresh dedicated table?) and measuring the wired result
  against `bench::baseline`.
- S2-A58 | ACCEPTED | First implementable slice of S1-P1's own named next
  step: S2-R1's postmortem (`sse.rs` module docs) says the next SSE
  attempt "wants a compound/mixed estimate to calibrate instead (the
  literal mixer's eventual binary decomposition is the obvious one), not
  another raw `Model` split" — this builds that decomposition as a
  standalone primitive, the same pattern S2-A40/S2-A41/S2-A42/S2-A50/
  S2-A57 already used for their own first slices. New `src/bittree.rs`:
  `encode_symbol`/`decode_symbol` code one byte as 8 chained binary
  decisions over a caller-supplied 257-entry cumulative table (shaped
  like `Literal::mix`'s own output), each step splitting the current
  candidate symbol range at its midpoint and asking whether the true
  symbol falls in the upper half, at the probability that split has
  under the table. The chain rule of probability makes the product of
  those 8 binary probabilities equal the direct
  `(cum[symbol+1]-cum[symbol])/cum[ALPHABET]` ratio exactly, so this is
  the same partition `crate::coder::Encoder::encode`/`decode` already
  perform, reshaped into a sequence of binary decisions instead of one
  256-way division — the shape `crate::sse::Sse` calibrates, one context
  per (bit position, decided-prefix) pair, once wired. `ideal_cost_bits`
  checks that identity directly. | 9 unit tests: every symbol round-trips
  exactly on both a uniform and a heavily skewed synthetic table (not
  `Literal`'s own tables — this module is fully standalone, no dependency
  on `literal.rs`), a 2,000/5,000-symbol sequence round-trips through one
  real coded stream, ideal cost matches the direct symbol cost to
  `1e-9`, and real coded length tracks summed ideal cost within 5%
  (looser than `Literal::ideal_cost_bits`'s 1%, since this pays 8 chained
  16-bit-quantized `encode_bit` calls per symbol instead of one direct
  range division); `cargo x check` 4 stages green; `baseline_gate check`
  unaffected (no coding path changed, nothing wired in yet). | No bpb
  measurement, same reason S2-A40/S2-A42/S2-A50/S2-A57 recorded null
  deltas for their own first slices: not yet wired to any `Method`
  variant, no champion to diff against. `research/progress.jsonl` it103.
  Remaining S1-P1 scope after this slice: see S2-A59.
- S2-A59 | ACCEPTED | S2-A58's own remaining-scope note named the first
  open item as picking the `Sse` context keying for a (bit position,
  decided-prefix) pair; this slice decides it, as a standalone function,
  same pattern S2-A40/S2-A58 used for their own first slices rather than
  bundling the decision into the riskier wiring slice. `bittree::sse_context(depth,
  prefix)` maps one step of `encode_symbol`/`decode_symbol`'s walk (tree
  depth `0..8`, decided prefix `0..2^depth`) to a unique index in
  `0..255`, the classic LZMA-literal-coder node numbering
  (`(1 << depth) + prefix`, shifted to be 0-indexed): the cheapest scheme
  that still gives every one of the walk's 255 internal nodes its own
  calibration context, no coarser (folding nodes loses exactly the
  distinction the walk observed) and no finer (nothing more than tree
  position is available per node — the symbol identity is what has not
  been decided yet). Passes on the "256-context-per-bit-position" and
  hashed-context alternatives S2-A58's note raised: both would key on
  more than tree position alone (an order-1 dependency on the previous
  decoded byte), a genuinely different design question from "which
  context does this walk step address," left for the wiring slice to
  raise again if the plain scheme underperforms. | 5 new unit tests (14
  total in `bittree.rs`, up from 9): every `(depth, prefix)` pair the
  walk can reach maps into a bijection onto `0..255` (`SSE_CONTEXTS`);
  every one of the 256 symbols' root-to-leaf paths through
  `encode_symbol`'s own walk visits 8 distinct contexts, checked against
  the walk's real `lo`/width arithmetic rather than asserted in
  isolation; both out-of-range panics (`depth >= LEVELS`, `prefix >=
  2^depth`); `SSE_CONTEXTS == 255`. `cargo x check` 4 stages green;
  `baseline_gate check` unaffected (pure function, no coding path
  touched, nothing wired in yet). | No bpb measurement, same reason
  S2-A58 recorded a null delta: not yet wired to any `Method` variant, no
  champion to diff against. `research/progress.jsonl` it104. Remaining
  S1-P1 scope: wire `bittree::encode_symbol`/`decode_symbol` +
  `sse_context` behind `Literal::encode`/`decode` in place of the direct
  256-way `mix`/scan, with one `Sse` table of `bittree::SSE_CONTEXTS`
  contexts calibrating the mixer's own per-decision probability, bump
  `FORMAT_VERSION`, measure a real bpb delta on the corpus policy's
  train/sealed split — S2-R1's postmortem is still the live risk here:
  the prior wiring attempt showed a raw order-0 binary decision has
  little systematic bias left for SSE to correct, and this slice does
  not yet know whether a mixer-derived decision differs enough to change
  that verdict.
- S2-A60 | ACCEPTED, closes S1-P1 | S2-A59's own remaining-scope note: the
  wiring slice, `FORMAT_VERSION` 3 (ADR-0038). `literal::Literal` gained an
  `sse: Sse` field (`Sse::new(bittree::SSE_CONTEXTS)`) and
  `encode_sse`/`decode_sse`, coding the same mixed `cum` table
  `encode`/`decode` already build through `bittree::encode_symbol_sse`/
  `decode_symbol_sse` (new combinators next to `encode_symbol`/
  `decode_symbol`, reusing their private `check_table_shape`/
  `upper_half_probability` rather than duplicating the chain-rule walk):
  each of the 8 levels refines the raw upper-half probability through
  `sse.refine(sse_context(depth, prefix), raw_p)` before
  `Encoder::encode_bit`/`Decoder::decode_bit`, then updates on the raw
  probability. `Literal::update` still runs unconditionally after every
  symbol regardless of path, so the six-expert mixer keeps adapting
  identically. `codec::decode` gained a `version: u8` parameter (threaded
  from `lib.rs::decompress`, which already had it in scope) and dispatches
  the literal decode call on it (`codec::LITERAL_SSE_MIN_VERSION` = 3);
  `EncodeSink::literal` always calls `encode_sse` (compression targets the
  newest version); `tests/golden/v2-lz-repeated-text.mgdc` still decodes
  unchanged, and a new `tests/golden/v3-lz-repeated-text` pair pins the
  new shape. `codec::ideal_cost_bits`'s `CostSink` also switched to a new
  `Literal::ideal_cost_bits_sse`/`bittree::ideal_cost_bits_sse` (pure
  `-log2` sum through the same SSE-refined chain, no `Encoder`): the old
  `ideal_cost_bits` still exists (`Literal`'s own tests use it against the
  pre-SSE `encode`), but leaving `CostSink` on it would have silently
  desynced ideal-cost pricing from what `EncodeSink` actually codes now,
  exactly the hazard `codec.rs`'s own module docs warn `TokenSink`
  exists to prevent — caught by
  `ideal_cost_bits_tracks_real_encoded_length_within_one_percent` failing
  at 1.33% before this fix. | Measured on `bench::baseline`'s 11
  train-tier cases and the two sealed-only kinds (`access_log`,
  `gradient_image`): net train **-0.36736 b/B**
  (`interleaved_audio16` -0.36368 carried most of it; `base64_wrapped`
  -0.01312, `x86_dense_code` -0.01760, `json_records` -0.01024,
  `entropy_ladder_h1` -0.00512 also improved; `entropy_ladder_h2`
  +0.00016 and `markov_h8_2_trap` +0.00016 flat, `entropy_ladder_h4`
  +0.01040 and `sqlite_like_records` +0.00800 both inside
  `TOLERANCE_BITS`). Sealed split both improved: `access_log` -0.01264,
  `gradient_image` -0.13472. One case regressed past `TOLERANCE_BITS`
  (0.02): `entropy_ladder_h6`, +0.02368 — iid random data at 6 bits/byte,
  where the pre-SSE mixer already pays ~0.156 b/B of modeling noise above
  the 6.0 floor, and SSE's per-context warm-up plus the 8-chained-binary-
  decision path's own quantization add roughly another 0.024 on top, with
  no real systematic bias there for SSE to correct. `research/corpus/
  POLICY.md`'s accept rule (train improvement, no validation regression)
  reads on the net numbers; the `entropy_ladder_h6` regression is declared
  here as the accepted trade `baseline_gate check`'s own message asks
  for, and `bench/baseline.json` updated to the new numbers in the same
  PR (`baseline_gate write` + `cargo x fmt`). | Mechanism: unlike S2-R1's
  lone order-0 `is_copy` counter, the six-expert mixer's blended
  probability at each binary-tree node is a genuinely compound estimate
  with real systematic bias for SSE to find and correct — largest where
  the mixer's own six-way blend is noisiest relative to the true
  structure (`interleaved_audio16`'s two-rate fast/slow byte-interleave
  pattern, `gradient_image`'s smooth low-order drift), smallest to
  negative where there is no structure to find (the entropy ladder, worst
  at `h6`). `cargo x check`: 4 stages green, 206 lib tests (up from 192:
  5 new round-trip/SSE-win tests in `bittree.rs`, 9 in `literal.rs`),
  golden and adversarial suites green including a new
  `tests/adversarial/lz-v3-truncated-literal-stream` seed (a real
  `FORMAT_VERSION` 3 frame truncated mid-literal-stream, exercising
  `decode_sse`'s panic-free-on-truncation path the same way
  `literal::tests::decoding_truncated_stream_does_not_panic_through_sse`
  already does at the `Literal` layer). `docs/adr/0038-wire-sse-into-the-
  literal-mixer.md` records the decision; `docs/format/SPEC.md` updated
  for the version-gated literal sub-stream shape. `bittree.rs`'s and
  `sse.rs`'s "remaining scope" docs updated to point here instead of
  restating the now-closed wiring question. Not S1-P1's originally named
  target even now in a directly measured sense: the five zstd text
  holdouts are held-out finals, never inside the experiment loop
  (`research/corpus/POLICY.md`) — this PR's Canterbury/Silesia report
  regeneration is a mechanical fingerprint refresh
  (`bench/baseline.json` changed), not an accept signal.
  `research/progress.jsonl` it105.
- S2-A61 | ACCEPTED | First slice of ROADMAP M3's fourth standing lead
  (S1-P4, LZMA-class windows for large files): `lz::BinaryTreeMatchFinder`
  now takes `window: usize` as a constructor parameter instead of reading
  the crate-wide `lz::WINDOW` constant (1 MiB) directly, the same
  standalone-primitive-first order S1-P1/S1-P2/S1-P3 each opened with
  (S2-A40, S2-A42, S2-A57) — except here the primitive already exists and
  is wired; this slice only frees the one hardcoded bound
  `insert_and_find`'s eviction check (`distance > WINDOW`) used, so a
  larger window is measurable on the standalone finder before any of the
  real decisions (offset-bucket count, `Model` alphabet size,
  `FORMAT_VERSION`) get made. `dp_round`, the wired parse `codec.rs`
  actually calls, still constructs its finder with `WINDOW` explicitly —
  bit-for-bit identical output, no format or ratio effect. Motivation:
  several Silesia finals (`mozilla`, `nci`, `samba`, `sao`, `webster`) are
  many times larger than 1 MiB, so long-range repeats past that distance
  are currently invisible to the parse regardless of pricing quality —
  `research/corpus/POLICY.md` already names enwik8/9 as "relevant once
  large windows land (M3+)". | 1 new unit test
  (`binary_tree_larger_window_finds_matches_the_default_window_would_miss`,
  207 lib tests total, up from 206): a finder constructed with `WINDOW * 2`
  finds a match at that distance, and a finder constructed with the
  default `WINDOW` on the same data does not — proving the parameter
  actually gates reach rather than being threaded through unused. The 13
  existing call sites (the wired `dp_round` plus 12 test finders) all pass
  `WINDOW` explicitly, so none of them changed behavior. `cargo x check`:
  4 stages green (the doc stage first caught a private-intra-doc-link
  warning from `WINDOW`'s public doc comment naming the now-parameterized
  private `BinaryTreeMatchFinder::new`, fixed by dropping the link, same
  class as S2-A41/S2-A42). | No bpb measurement: `dp_round`'s own call is
  unchanged, so there is no champion to diff against —
  `progress.jsonl` records this as `kind: "patch"` with null bpb deltas,
  same reason as S2-A40/S2-A42/S2-A57. Remaining S1-P4 scope: measure
  whether a larger window actually helps on train-tier data shaped like
  the named Silesia targets (a long-range-repeat generator does not yet
  exist in `bench/`'s corpus — may itself need a capability slice first,
  `research/corpus/POLICY.md`'s "our own" generator class); decide how a
  larger window reaches the coder — `lz::OFFSET_BUCKETS`/`bucket()` and
  `codec.rs`'s `Model::new(lz::OFFSET_BUCKETS)` currently assume 21
  buckets (`bucket(WINDOW) == 20`) sized for a 1 MiB bound, and `to_u32`'s
  `u32`-fits assumption caps any window this scheme could ever use at
  `u32::MAX`; wire the chosen window behind a real parse pass and bump
  `FORMAT_VERSION`. `research/progress.jsonl` it107.
- S2-A62 | ACCEPTED | Second slice of ROADMAP M3's fourth standing lead
  (S1-P4, LZMA-class windows for large files): a `long_range_repeat`
  corpus generator added to `bench/` (`bench/src/lib.rs`), the capability
  S2-A61's own remaining-scope note flagged as possibly needed first — no
  existing generator in `bench`'s corpus could place a repeat at a
  caller-chosen distance, so a larger window's train-tier effect (several
  Silesia finals many times larger than `lz::WINDOW`) had nothing to
  measure against. Not ported from the founding session (`corpus.py`
  predates this need); a new "our own" generator per
  `research/corpus/POLICY.md`. Fills `len` bytes at 6 bits of order-0
  entropy (dense enough that a planted repeat is the only long-range
  structure to find), then copies the first 4,096 bytes
  (`LONG_RANGE_REPEAT_TEMPLATE_LEN`) to a caller-chosen `distance`, so the
  two occurrences are byte-identical and exactly `distance` apart by
  construction — no separate template draw, the filler's own first block
  doubles as the template. | 7 new unit tests (108 bench tests total, up
  from 101): exact length across three (len, distance) pairs, determinism,
  seed independence, both panics (`distance` shorter than the template,
  `len` too short for both occurrences), the planted-pair placement across
  three distances including one past `lz::WINDOW` (1,052,672 bytes), and a
  full 4,096-byte sliding-window scan over the output proving exactly two
  occurrences exist — no incidental collision from the filler at that
  entropy and length. A new case also joined
  `generators_round_trip_through_the_frame_format`, the other nine
  generators' existing lossless check. `cargo x check`: 4 stages green
  (the doc stage first caught the same private-intra-doc-link class as
  S2-A41/S2-A42/S2-A61 — two doc comments linked the private
  `LONG_RANGE_REPEAT_TEMPLATE_LEN` constant via `` [`...`] ``, fixed by
  dropping to plain code-span text). | No bpb measurement: not wired into
  `DatasetKind`/`bench::baseline`'s CI ratio gate — that gate's `CASE_LEN`
  is 50,000 bytes, far below `lz::WINDOW`, and folding a >1 MiB case into
  every PR's regression gate is a separate sizing decision this capability
  slice does not make — `progress.jsonl` records this as `kind: "patch"`
  with null bpb deltas, same reason as S2-A40/S2-A42/S2-A57/S2-A61.
  Remaining S1-P4 scope, unchanged from S2-A61 except the generator gap
  now closed: run the actual experiment (a real `dp_round` pass at a
  larger window against `long_range_repeat`-shaped train-tier data), decide
  how a larger window reaches the coder (`lz::OFFSET_BUCKETS`/`bucket()`,
  `codec.rs`'s `Model::new(lz::OFFSET_BUCKETS)`, both sized for the 1 MiB
  bound today, and `to_u32`'s `u32`-fits ceiling on any window this scheme
  could ever use), wire the chosen window behind a real parse pass, bump
  `FORMAT_VERSION`. `research/progress.jsonl` it108.
- S2-A63 | ACCEPTED | Third slice of ROADMAP M3's fourth standing lead
  (S1-P4, LZMA-class windows for large files): ran the experiment
  S2-A62's own remaining-scope note named, and closed the piece of it
  that needs no wiring or `FORMAT_VERSION` decision. `bucket()` is
  `floor(log2(v))`, so every distance up to `2^21 - 1` already falls
  inside `OFFSET_BUCKETS`'s existing 21 slots (`bucket(WINDOW)` is 20,
  the same slot every value up to `2^21 - 1` shares); a window anywhere
  under that ceiling is measurable through the crate's real adaptive
  models today, no bitstream change needed. Two new functions carry
  `window` down to where `dp_round` was hardcoded to the wired `WINDOW`:
  `lz::parse_optimal_with_window(data, window)` (left main in #1818;
  `parse_rounds` took its place; `parse_optimal` is now a
  thin wrapper passing `WINDOW`; `parse_greedy`'s seed pass stays bound by
  the wired `WINDOW` regardless, since it only shapes the first round's
  starting price table, not correctness) and
  `codec::ideal_cost_bits_with_window(data, window)` (left main in #1584; `ideal_cost_bits`
  likewise now wraps it), mirroring S2-A61's parameterize-the-primitive
  pattern one level up the call stack. `dp_round` itself gained a
  `debug_assert!` that `window`'s bucket stays inside `OFFSET_BUCKETS`,
  since `prices.offset` has exactly that many entries and an
  out-of-range bucket panics on the index rather than mispricing
  silently. | Measured with a throwaway `#[ignore]`d test (run locally,
  not committed, per S2-A62's own note that folding a >1 MiB case into
  every PR's gate is a separate sizing decision): `bench::long_range_repeat(len:
  1,222,672, seed, distance: 1,198,576)` (template 4,096 B past
  `lz::WINDOW`, well under the `2^21 - 1` ceiling), `old_window =
  lz::WINDOW` (1,048,576) vs `new_window = 1,248,576`. Train seed
  (`0xC0FFEE123456789A`): 6.295301 -> 6.273858 bpb, **-0.021443**. Sealed
  seed (`sealed_seed` of the same key): 6.295546 -> 6.274145 bpb,
  **-0.021401**. Both seeds agree to four decimal places: no
  seed-specific fluke. | Mechanism: at `old_window` the far occurrence of
  the 4,096-byte template is invisible to the parse (evicted past
  `WINDOW`), so those bytes cost the dense 6-bit-entropy filler's own
  floor; at `new_window` `dp_round`'s `BinaryTreeMatchFinder` reaches the
  first occurrence and a single match token replaces roughly
  `4,096 * 6` bits of literal coding, matching the measured delta's
  order of magnitude (`24,576 bits / 1,222,672 bytes ~= 0.0201 bpb`,
  close to the ~0.0214 measured once match/flag overhead is included).
  The win scales with the repeat's share of the file: proportionally
  larger on a file with more long-range structure than this one
  generator config plants, proportionally smaller on one with less.
  `cargo x check`: 4 stages green, 209 lib tests (up from 207: one new
  `lz::tests::optimal_with_window_reaches_a_repeat_a_smaller_window_would_miss`
  (left main in #1642, folded into
  `optimal_wide_reaches_a_repeat_past_standard_window` when the `window`
  argument became a `Reach`)
  proving `window` gates `parse_optimal_with_window`'s reach end to end,
  round-trip included; one new
  `codec::tests::ideal_cost_bits_with_window_drops_once_a_repeat_becomes_reachable`
  proving the real Models pipeline reports the cost drop, not just the DP's
  own price heuristic). Both new public functions are additive: the
  wired `parse_optimal`/`ideal_cost_bits` call sites are unchanged, so
  this ships zero effect on any currently-encoded bitstream and no
  `FORMAT_VERSION` bump. Remaining S1-P4 scope: a window past `2^21 - 1`
  needs `OFFSET_BUCKETS`/`bucket()` widened and a `FORMAT_VERSION` bump
  before it is measurable this way, which still leaves the Silesia
  finals named in S2-A61 (several 10s of MiB) far out of reach; decide
  whether the wired `WINDOW` itself should grow to (or toward) the
  `2^21 - 1` ceiling this slice proved free of format cost, including
  `parse_greedy`'s own hash-chain finder (still hardcoded to `WINDOW`,
  unexamined here) and the encode-time cost of a larger tree (SPEED,
  ROADMAP M5, untouched by this slice). `research/progress.jsonl` it109.
- S2-A64 | ACCEPTED | First slice of ROADMAP M3's fifth standing lead
  (S1-P5, per-column modeling after transpose): a standalone
  `column::column_of(position, columns, len)` in a new `src/column.rs`,
  the same "pure mapping function, standalone, not yet wired" shape
  S2-A59's `bittree::sse_context` took for its own lead. `filters::
  transpose::encode` already regroups a row-major stream into column-major
  order (`JOURNAL` S1-A2) so a downstream model with only short-range
  context can see a column's own regularity as byte adjacency, but
  `literal.rs`'s "alignment" expert only keys on `position & 3`, a fixed
  period-4 phase useful for interleaved fixed-width records — it has no
  notion of *which* transposed column a byte belongs to, so it cannot
  give a column its own distribution at the instant a column boundary is
  crossed, only after re-adapting from a few bytes of the wrong column's
  evidence. `column_of` is the arithmetic a future column-index-keyed
  expert needs: `transpose::encode` groups column `c` into `len /
  columns` bytes (`rows`), plus one more for the first `len % columns`
  columns (`long_columns`, the row remainder's leftover bytes) — the
  first `long_columns` columns (each `rows + 1` wide) sit at the front of
  the output, the rest (each `rows` wide) after, so a closed-form
  division locates any position's column without replaying the filter's
  own loop. | 6 unit tests (215 lib tests total, up from 209): a property
  test across 11 lengths (0 to 1000) times 11 column counts comparing
  every position's `column_of` result against
  `naive_column_of_each_position`, an independent replay of `transpose::
  encode`'s own nested loop that records column index instead of copying
  a byte (so a divergence would mean the closed form disagrees with the
  filter it describes, not just with itself); single-column identity;
  exact-division equal-width columns; the remainder case matched directly
  against `filters::transpose`'s own `encode_groups_by_column` fixture
  (`[a,A,b,B,c]` -> `[a,b,c,A,B]` under 2 columns); columns wider than the
  data (every position its own column, mirroring `transpose`'s own
  `roundtrip_fewer_rows_than_columns`); the documented
  `position >= len` panic. `cargo x check`: 4 stages green;
  `baseline_gate check` unaffected (11 cases, no regression — pure
  function, no coding path touched, nothing wired in yet). | No bpb
  measurement, same reason as every other lead's first slice
  (S2-A40/S2-A42/S2-A57/S2-A58/S2-A61/S2-A62): not yet wired to any
  `Method` variant or reachable from `Literal`/`codec.rs`, no champion to
  diff against — `progress.jsonl` records this as `kind: "patch"` with
  null bpb deltas. `research/progress.jsonl` it110. Remaining S1-P5
  scope: see the updated S1-P5 entry above — an actual column-index-keyed
  expert bank in `Literal`, threading `columns` down from filter
  selection, a `FORMAT_VERSION` bump, and a real bpb measurement (`sao`'s
  regret is currently +0.656965 b/B on the Silesia held-out final,
  `docs/benchmarks/silesia.md`, the largest of any file there — named
  here for target framing only, per `research/corpus/POLICY.md` held-out
  finals are never an accept/reject signal inside the experiment loop).
- S2-A65 | ACCEPTED | Fourth slice of ROADMAP M3's fourth standing lead
  (S1-P4, LZMA-class windows for large files): closed S2-A63's own
  remaining-scope note that `parse_greedy`'s hash-chain finder was "still
  hardcoded to WINDOW, unexamined", the one match finder on the wired
  path S2-A61 (`BinaryTreeMatchFinder`) and S2-A63
  (`parse_optimal_with_window`) had not yet parameterized. `MatchFinder`
  (the hash chain `parse_greedy` and `parse_optimal`'s seed pass both
  use) gained a `window: usize` field, stored by a new `MatchFinder::new
  (data, window)` and read by `find_best` in place of the crate-wide
  `WINDOW` constant. A new `parse_greedy_with_window(data, window)` is
  the real function body; `parse_greedy` is now a thin wrapper passing
  `WINDOW` unchanged, mirroring `parse_optimal`/`parse_optimal_with_window`'s
  own split (S2-A63). `parse_optimal_with_window` does not call it: its
  own docs already record, as a deliberate choice, that the seed pass
  stays bound to the wired `WINDOW` regardless of the DP rounds' window —
  this slice makes that choice measurable on its own, it does not revisit
  it. | 1 new unit test (216 lib tests total, up from 215):
  `greedy_with_window_reaches_a_repeat_a_smaller_window_would_miss`, the
  same planted-repeat shape as S2-A63's own
  `optimal_with_window_reaches_a_repeat_a_smaller_window_would_miss`
  (left main in #1642),
  proving a small window never reports a match past it and a large one
  finds the planted repeat, round-tripping either way. `cargo x check`:
  4 stages green (lint first caught a `clippy::doc_markdown` finding on
  an unbacktick'd `parse_greedy` in the new function's own doc comment,
  fixed). `baseline_gate check`: 11 cases, no regression — `parse_greedy`
  and `parse_optimal_with_window` both still pass `WINDOW` unchanged, so
  no currently-encoded bitstream moves and no `FORMAT_VERSION` bump is
  owed. | No bpb measurement, same reason as every other lead's
  parameterize-the-primitive slice (S2-A40/S2-A42/S2-A57/S2-A58/S2-A61/
  S2-A62/S2-A64): standalone, not yet wired to a different value than
  today's — `progress.jsonl` records this as `kind: "patch"` with null
  bpb deltas. `research/progress.jsonl` it111.
- S2-A89 | ACCEPTED | S1-P4's own remaining scope after S2-R7's rejection of
  an unconditional `WINDOW` bump: "grow the window only when a cheap
  pre-pass suggests recurrence past it exists, paying the encode-time cost
  only where the bpb win is real," named as one of two untried directions
  and, unlike the other (a deliberate large-file mode, ROADMAP M5
  territory), buildable as a standalone primitive ahead of any wiring
  decision — the same first-slice shape every other lead opened with
  (S2-A42 for S1-P2, S2-A57 for S1-P3, S2-A64 for S1-P5, S2-A81 for S1-P6).
  `lz::likely_benefits_from_larger_window(data, base_window)` samples an
  8-byte anchor (`DETECTOR_ANCHOR_LEN`) every 64 bytes (`DETECTOR_STRIDE`),
  remembers the most recent position each exact anchor was seen at, and
  reports `true` the first time two occurrences sit more than `base_window`
  bytes apart — never measuring match length or cost, never choosing a
  window itself, and never touching `dp_round`, `parse_optimal_with_window`,
  or any wired call site. Anchors compare byte-for-byte through a `HashMap`
  key, so a `true` result names a real recurrence, never a hash collision
  (S2-R7's own blanket-bump measurement paid real sealed-set bpb and
  1.05x-1.41x encode time on data without this kind of recurrence at all;
  this function exists so a future wiring slice can pay that cost
  conditionally instead). | 4 new unit tests: false below and exactly at
  `base_window` (data cannot contain a wider gap, the early-return case),
  false on stride-aligned noise with no repeated anchor, true when a
  planted repeat sits just past `base_window`, false when the same planted
  repeat sits at or under `base_window` (the actual filtering logic, not
  just non-sampling) — all four share a `planted_repeat` test helper that
  fills each 64-byte block with a distinct byte so no sampled anchor
  collides by construction. `cargo x check`: 4 stages green, 361 lib tests
  (up from 357). `baseline_gate check`: 11 cases, no regression (nothing
  wired, unaffected). | No bpb measurement: this is a detector, not a parse
  change, so there is no champion to diff against — `progress.jsonl`
  records this as `kind: "patch"` with null bpb deltas. Remaining S1-P4
  scope: the wiring decision itself — call this detector before choosing
  `parse_optimal`'s window, decide the actual candidate window and
  threshold (this slice picked `DETECTOR_ANCHOR_LEN`/`DETECTOR_STRIDE` for
  cheapness, not tuned against any corpus), and measure the resulting
  train/sealed bpb and encode-time cost on the conditional path, which
  S2-R7 never did because nothing before this slice could tell the wired
  parse when to pay the larger window's cost. `research/progress.jsonl`
  it138.
- S2-A66 | ACCEPTED | Second slice of ROADMAP M3's fifth standing lead
  (S1-P5, per-column modeling after transpose): `column::column_bank
  (column, max_banks)` (`column % max_banks.get()`), the bound
  `column_of` (S2-A64) still lacked. A future column-index-keyed expert's
  bank storage must size from a constant alone, never from the frame's
  declared `columns`: a decoder reads `columns` from untrusted compressed
  input, so sizing bank count to it directly would let a hostile frame
  drive unbounded allocation, CLAUDE.md hard rule 2. `literal.rs`'s
  existing five non-order0 experts already solve the identical unbounded-
  context problem the same way — `ORDER2_BASE`'s `& 0xFFF`, `WORD_BASE`'s
  `& 0xFFF`, `ALIGN_BASE`'s `position & 3` — so this borrows that
  convention rather than inventing one: real per-column separation for
  the common case this lead targets (structured data with a modest
  column count), aliasing distant columns onto the same bank rather than
  allocating one per column for an adversarial `columns` value. | 4 new
  unit tests (220 lib tests total, up from 216): identity when `columns`
  fits within `max_banks`; explicit wraparound arithmetic for 10 columns
  into 4 banks; every result of 100 columns stays under a 3-bank cap; an
  end-to-end check piping every position of a 37-column, 200-byte stream
  through `column_of` then `column_bank` into a 5-bank space. `cargo x
  check`: 4 stages green; `baseline_gate check`: 11 cases, no regression
  — pure function, nothing wired in yet. | No bpb measurement, same
  reason as S2-A64 and every other lead's non-wired slice: no `Method`
  variant or mixer reads this yet, so there is no champion to diff
  against — `progress.jsonl` records this as `kind: "patch"` with null
  bpb deltas. `research/progress.jsonl` it113 (it112 is PR #353's S2-R7,
  still open at this writing; picking it113 avoids a same-id collision
  regardless of merge order). Remaining S1-P5 scope,
  unchanged from S2-A64: an actual column-index-keyed expert bank wired
  into `Literal`, threading `columns` down from filter selection, a
  `FORMAT_VERSION` bump, and a real bpb measurement — `column_of` and
  `column_bank` together are the arithmetic that wiring needs, still
  neither one is called from `literal.rs` or `codec.rs`.
- S2-R8 | REJECTED | Third slice of ROADMAP M3's fifth standing lead
  (S1-P5, per-column modeling after transpose): before committing to the
  real `Literal`/`Method`/`FORMAT_VERSION` wiring slice S2-A64/S2-A66 both
  left as remaining scope, measured whether column identity would even
  help, the same "pair a hypothetical against the shipped model via
  ideal-cost accounting, before wiring" methodology S2-R6 used for S1-P3.
  Hypothesis: replacing `Literal`'s six-expert mix with `max_banks`
  independent order-0 `Model`s, one per `column::column_bank(column::
  column_of(position, columns, len), max_banks)`, reduces ideal-cost
  bits/byte on already-transposed column-structured data. A new
  `codec::ideal_cost_bits_column_bank_experiment(data, columns,
  max_banks)` walks the same `lz::parse_optimal` token stream
  `codec::ideal_cost_bits` prices, coding flag/length/offset/slot symbols
  identically and pricing only literal bytes differently, so any delta
  between the two is attributable to the literal model alone, not a
  confound from also changing the parse. | Measured (all model-cost, not
  real-bitstream, numbers; bench crate generators, git revision
  `5aaf0314`; `CASE_LEN` 50,000): train, a rotated window (offset 50,000
  into 150,000 generated bytes, row-width-aligned so the rotation
  doesn't cut a record in half) at train seed `0xC01D_BEEF_1234_5678`,
  distinct from `bench::baseline::CASE_SEED` — `sqlite_like_records`
  (columns=20, S1-P5's own "sao"-shaped train target): 3.266457 ->
  3.347801 bpb, **+0.081344**. `interleaved_audio16` (columns=2): 5.765049
  -> 5.811079 bpb, **+0.046029**. Sealed: `gradient_image` (columns=200,
  `DatasetKind::GradientImage` is sealed-only, `sealed_seed` of the same
  train seed, not rotated): 5.916617 -> 7.991745 bpb, **+2.075129**, the
  worst of the three by a wide margin. Every case regressed; corpus
  policy's accept rule (train improvement AND no validation regression)
  fails on both halves at once, not just one. | Mechanism: an order-0
  histogram, even a fresh one per column, only ever knows a symbol's
  marginal frequency inside its own bank — it cannot represent "this
  byte's value depends on the previous byte in this same column," which
  is exactly the correlation `transpose::encode` was built to expose
  (`JOURNAL` S1-A2) and exactly what `Literal`'s fast/slow order-1 experts
  already spend most of their weight on once a column run gets going. The
  regression scales with how locally smooth/correlated the data is:
  `gradient_image`'s pixels drift gradually down each column (a strong
  order-1 signal a histogram cannot use at all) and paid the worst tax;
  `sqlite_like_records`' mixed categorical/numeric fields are the most
  histogram-friendly of the three (a few fields have only a handful of
  distinct values) and paid the least. The column-boundary signal S2-A64's
  own module doc named as the real gap (a fresh context's first few bytes
  after a column boundary, before order-1 adjacency has re-adapted) is real
  but narrow — one boundary per column, a few dozen columns per case here
  — and discarding the other five experts entirely to get it costs far
  more than that narrow boundary is worth. This does not fully retire
  S1-P5: it falsifies "column identity, alone, beats the shipped mixer,"
  not "column identity, blended in as a seventh expert alongside the
  other six, ever helps at a boundary" — S2-R6 hit the same
  narrower-than-hoped-for shape for S1-P3's escape fallback and drew the
  same distinction. Candidate code (`codec::
  ideal_cost_bits_column_bank_experiment`, its four unit tests, and the
  scratch driver `bench/src/bin/scratch_column_bank_experiment.rs`)
  reverted in full, same as S2-R6; `column::column_of`/`column_bank`
  (S2-A64/S2-A66) are unaffected, standalone primitives outside this
  slice's scope. `research/progress.jsonl` it114. Remaining S1-P5 scope:
  see the updated S1-P5 entry above.
- S2-A67 | ACCEPTED | ROADMAP SPEED scorecard (issue #364): unmeasurable
  on two weekly scorecards because neither `docs/benchmarks/silesia.md`
  nor `canterbury.md` carried a throughput column and nothing measured
  decode at all. `bench::finals::FileMeasurement` gained `encode_secs`/
  `decode_secs`, timed with `std::time::Instant` around
  `mothergod::compress`/`mothergod::decompress` inside
  `reference::measure_one` — single-thread, the same measurement thread
  `measure_all` already spawns one-per-file, not a new source of
  parallelism. `mothergod::decompress` is now called on this path for the
  first time (previously only `mothergod_len` was read off the compressed
  `Vec`); its output is compared against the original bytes, so a corpus
  round-trip failure now surfaces as a measurement error instead of an
  unverified compressed length silently entering a report. `format_report`
  gained two decimal-MB/s columns (`mothergod encode MB/s`, `mothergod
  decode MB/s`), per-file and aggregate — the aggregate is total original
  bytes over total wall-clock seconds, the same byte-weighted-not-averaged
  shape `aggregate_bpb` already uses (CLAUDE.md rule 4). `canterbury.md`
  regenerated with real numbers (11 files, 11.5s wall). `silesia.md`'s
  regeneration is a fast-follow: the full ~200 MB corpus is on the order
  of half an hour even parallelized across cores (S2-A54), bounded below
  by its single largest file — too slow for one agent turn, the same call
  S2-A52 already made for Silesia. | `cargo x check`: 4 stages green (129
  `mothergod-bench` tests under `--features corpus-fetch
  --include-ignored`, up from 108 default-feature, including the
  real-network `fetch_and_cache_smoke_tests_the_real_pins`); `cargo
  clippy -p mothergod-bench --all-targets --features corpus-fetch --
  --deny warnings` clean; `baseline_gate check`: 11 cases, no regression,
  finals reports fresh — no codec code changed. | Finding, not fixed
  here: Canterbury's smallest file, `xargs.1` (4227 bytes), decodes at
  0.775 MB/s, under the ROADMAP SPEED floor (`>=1 MB/s`) — consistent
  with S1-P6's already-recorded `Literal::decode` worst case (~854 KB/s),
  amplified on a small file where fixed per-call overhead dominates. |
  No bpb measurement: measurement-capability patch, not a ratio
  experiment; `research/progress.jsonl` records this as `kind: "patch"`
  with null deltas, it115. Remaining scope: run `silesia_report` and
  commit `silesia.md`'s regeneration (issue to file).
- S2-A68 | ACCEPTED | Issue #366: S2-A67's fast-follow closed. Ran
  `cargo run -p mothergod-bench --release --features corpus-fetch --bin
  silesia_report`, the same S2-A54-parallelized (`measure_all`, one OS
  thread per file) command that produced `silesia.md`'s existing numbers,
  now exercising the `encode_secs`/`decode_secs` timing S2-A67 added. No
  code changed; this is a report regeneration only. | This entry originally
  claimed "well under 10 minutes wall clock on 4 cores," copied from
  S2-A54's 8m20s without a fresh stopwatch. Review (PR #367) caught the
  claim as arithmetically impossible against this same run's own numbers:
  211,938,580 bytes at the reported 0.062 MB/s aggregate encode alone is
  ~3418s of work, ~880s best case spread over 4 cores, before fetch or
  reference-compressor time is counted. A same-session re-run attempt
  confirmed it empirically: `fetch_silesia_files` fetches one file at a
  time (serial, network-bound), and 10 of 12 files alone took 6m48s before
  a connection reset, with `measure_all`'s compute not yet started.
  S2-A54's 8m20s measured compress-only, pre-dating both S2-A67's decode
  timing and this fetch instrumentation, so it is not a valid stand-in for
  this run's total; S2-A52's original "half an hour" estimate is the
  right order of magnitude, not the stale number this entry accused it of
  being. Corrected: no wall-clock number is asserted for this run. |
  bits/byte unchanged
  within measurement (aggregate 2.060705, identical to the pre-existing
  report): confirms the new timing instrumentation reads but does not
  perturb the compressed bytes. New columns: aggregate 0.062 MB/s encode,
  2.084 MB/s decode; slowest decode `x-ray` at 0.392 MB/s and `sao` at
  0.428 MB/s, both under the ROADMAP SPEED floor (`>=1 MB/s`), same
  small/dense-file amplification pattern S2-A67 found on Canterbury's
  `xargs.1`. Finding, not fixed here. No bpb measurement:
  `research/progress.jsonl` records this as `kind: "patch"` with null
  deltas, it116.
- S2-R9 | REJECTED | S1-P4's own remaining scope after S2-A89 (issue-less
  standing lead): wire `lz::likely_benefits_from_larger_window` as a gate
  on whether `parse_optimal` grows its window from `lz::WINDOW`
  (1,048,576) to the `2^21 - 1` (2,097,151) ceiling S2-A63 proved free of
  format cost, so S2-R7's blanket-bump sealed-set regression is paid only
  where a real recurrence past `WINDOW` exists. Measured with a throwaway
  (uncommitted) scratch binary, `bench/src/bin/window_detector_experiment.rs`
  (deleted after this measurement, per S2-R6/S2-R7's own convention),
  `codec::ideal_cost_bits_with_window` (left main in #1584) at `old_window = lz::WINDOW` vs
  `new_window = 2,097,151`, gated per-case by
  `likely_benefits_from_larger_window(data, old_window)`, release build:
  S2-R7's own four train-eligible non-ladder kinds at 4,000,000 bytes,
  train seed `0xC0FFEE123456789A`, plus both sealed-only kinds at
  `sealed_seed` of the same key, plus S2-A63's own planted
  `long_range_repeat` case (len 1,222,672, distance 1,198,576) at both
  seeds. Every non-gated number reproduces S2-R7/S2-A63 exactly to six
  decimal places (cross-check that this harness measures the same thing
  they did): `markov_h8_2_trap` -0.025424, `sqlite_like_records` -0.006542,
  `x86_dense_code` +0.000505, `json_records` +0.000273, `access_log`
  +0.000189, `gradient_image` +0.000092, `long_range_repeat` -0.021443
  (train) / -0.021401 (sealed). | **Rejected**, two independent failure
  modes, either one sufficient on its own: (1) the detector fires `false`
  on both `long_range_repeat` seeds — the exact scenario this lead
  targets — missing a real -0.0214 b/B win entirely, and (2) it fires
  `true` on the sealed-only `access_log`, letting through +0.000189 b/B of
  exactly the regression this trigger exists to prevent (`gradient_image`
  is the one sealed kind it correctly gates away). Mechanism, confirmed by
  a direct manipulation, not just inferred from the miss: `long_range_repeat`'s
  distance (1,198,576) is not a multiple of `DETECTOR_STRIDE` (64) —
  `1,198,576 mod 64 = 48` — so no two of the detector's fixed
  absolute-position samples (`0, 64, 128, ...`) ever land on matching
  offsets into the planted 4,096-byte repeat; re-running the identical
  case with the distance rounded down to the nearest multiple of 64
  (1,198,528) flips the detector to `true` and recovers the win
  (-0.021446 b/B, matching the -0.021443 unrounded number to three
  decimal places). `likely_benefits_from_larger_window` can therefore
  only ever see a repeat whose distance happens to be a multiple of
  `DETECTOR_STRIDE` — a ~1/64 chance for a real-world repeat's distance,
  not a property any actual recurrence has reason to satisfy — while
  `access_log`'s false-positive comes from the opposite direction:
  sampling ~62,500 positions over 4,000,000 bytes makes an incidental
  8-byte anchor collision likely by the birthday bound even with no
  exploitable long-range structure at all (S2-R7 already named this shape
  for `markov_h8_2_trap`'s real win; here the same sampling-volume effect
  fires without a matching win behind it). Both S2-A89's own unit tests
  and this rejection's own `long_range_repeat` case used a
  stride-aligned or unaligned offset respectively by construction, which
  is why S2-A89's tests never exposed this: `planted_repeat`
  (`src/lz.rs`) deliberately rounds `far_offset` to a `DETECTOR_STRIDE`
  multiple before asserting `true`, so the detector's contract was tested
  exactly on the one alignment case it handles and never on the general
  one. S2-A89 itself is not wrong: its doc comment never claimed anchor
  selection is alignment-invariant, and the primitive still does exactly
  what it says. This slice found the assumption that would have made it
  useful for this wiring, and falsified it, before any code reached
  `parse_optimal`. No source under `src/` changed; the scratch binary
  is not committed. `research/progress.jsonl` it139. Remaining S1-P4
  scope: a content-defined anchor selection (Rabin-fingerprint-style,
  choosing sample positions by a rolling hash of local content instead of
  fixed absolute offsets, the way rsync/content-defined chunking picks
  chunk boundaries) would make detection distance-invariant and is the
  next concrete idea; a fixed-stride detector is not salvageable by
  tuning `DETECTOR_STRIDE` alone, since any fixed stride has the same
  alignment blind spot at a different period. The large-file-mode
  alternative (ROADMAP M5 SPEED territory) remains the other untried
  branch.
- S2-R10 | REJECTED | S1-P2's own closing note (S2-R5's entry, restated in
  the lead's own summary): "a differently-shaped idea, not a
  pricing-cadence or observation-rule tweak, is owed before spending
  another slice here." Hypothesis: the binary-tree match finder's *search
  quality*, not its pricing, was the untried lever — `dp_round` has passed
  `NICE_LEN_OPTIMAL` (128) and `MAX_TREE_DEPTH_OPTIMAL` (640) to
  `BinaryTreeMatchFinder::insert_and_find` unchanged since S2-A46/S2-A48
  wired them, and both were tuned there purely to satisfy the issue #179
  speed guard and a near-duplicate-block micro-benchmark (S2-A44/S2-A46),
  never independently measured as a bits/byte lever on S1-P2's own named
  target (sqlite/json/jsonl-shaped structured records, unmoved by every
  pricing-cadence slice so far, S2-A47 through S2-R5). Raising either
  constant — more candidates considered (`MAX_TREE_DEPTH_OPTIMAL`) or a
  longer match reportable/scannable before the early exit
  (`NICE_LEN_OPTIMAL`) — is a match-quality change, not a pricing one, so
  it is a genuinely different shape. Measured directly (constants edited
  locally, never committed) rather than assumed: at `bench::baseline`'s
  own `CASE_LEN` (50,000), `NICE_LEN_OPTIMAL` 128→273 (LZMA's own
  `nice_len` ceiling, `MAX_TREE_DEPTH_OPTIMAL` held at 640) changed zero
  of the 11 train cases' compressed bytes and zero of the two sealed-only
  kinds' (`access_log`, `gradient_image`, measured the way S2-A48's
  `measure_sealed_tmp.rs` did), byte-for-byte; separately,
  `MAX_TREE_DEPTH_OPTIMAL` 640→5,000 (`NICE_LEN_OPTIMAL` held at 128)
  changed zero of the same 13 cases too. Recognized the same trap S2-R7's
  own text names ("`CASE_LEN` 50,000... cannot show any window effect at
  all... needed its own, much larger, ad hoc length") could apply here as
  well, so re-measured `json_records`/`sqlite_like_records` directly (S1-P2's
  own named target, train seed `0xC0FFEE123456789A`, no sealed-set peeking
  since this is feasibility exploration) at an ad hoc 4,000,000 bytes: at
  that scale, `NICE_LEN_OPTIMAL` 273 alone left both cases' compressed
  length byte-for-byte unchanged (284,234 and 1,678,319 bytes) and wall
  clock unchanged (47.4s vs 47.5s baseline, both release builds, `dp_round`
  called through `mothergod::compress`); `MAX_TREE_DEPTH_OPTIMAL` 5,000
  alone left `sqlite_like_records` byte-for-byte unchanged and moved
  `json_records` by exactly one byte (284,234 → 284,233, ~3.5e-6
  relative), at roughly double the wall clock (96.9s). The two issue #179
  speed-guard tests
  (`optimal_roundtrip_long_run_of_one_repeated_byte_stays_linear`,
  `binary_tree_near_duplicate_blocks_benefit_from_prefix_reuse`) stayed
  well inside their budgets at every combination tried (debug build, both
  together: 1.73s baseline, 2.03s at `nice_len` 273, 1.72s at `max_depth`
  5,000; budgets 15s and 3s respectively) — the speed side of this
  hypothesis was never in doubt, only the ratio side. **Rejected**:
  neither constant binds on this target's own structure at either scale,
  so there is nothing for a higher bound to find. Mechanism:
  `sqlite_like_records`' fixed 8+4+8-byte rows and `json_records`'
  literal-text-between-incrementing-digits shape both produce match runs
  far shorter than even the current 128-byte `nice_len`, let alone 273 —
  the record layout itself caps match length, not the search bound, so
  raising the cap changes nothing regardless of scale. `HASH_BITS` (17,
  131,072 buckets) keeps average per-bucket candidate counts (≈30 at
  4,000,000 bytes) far under even the *current* 640-deep budget, so a
  5,000-deep budget has essentially nothing extra, in-window, to visit;
  the one-byte `json_records` change is consistent with a single
  unusually deep bucket's tie-break flipping, not a systematic quality
  gain, and does not begin to pay for the ~2x encode-time cost measured
  alongside it. This falsifies the search-quality hypothesis cleanly: the
  parse already sees every candidate worth seeing at today's constants,
  on today's target data, at both the CI-gate scale and a realistic
  multi-megabyte scale. Candidate code: none committed. Two scratch
  binaries used for measurement, `bench/src/bin/measure_sealed_tmp.rs`
  (S2-A48's own naming convention, re-created and re-deleted here) and
  `bench/src/bin/nice_len_depth_scale_tmp.rs`, both deleted after
  measurement per S2-R6/S2-R7/S2-R9's convention; `src/lz.rs`'s constants
  reverted to their committed values (128/640) in every case.
  `research/progress.jsonl` it141. Remaining S1-P2 scope: see the lead's
  own entry above, updated — both the intra-round pricing angle and now
  the match-finder search-quality angle are closed on the evidence
  gathered so far; a modeling primitive that reaches structure a
  binary-tree parse cannot see at all (schema-aware/typed-field literal
  contexts, or accepting the residue as near this architecture's ceiling)
  is what is owed next, not another parse-level lever.
- S2-A91 | ACCEPTED | S1-P4's own remaining scope after S2-R9: "the
  detector's fixed-position sampling needs replacing with content-defined
  anchor selection before this trigger is trustworthy." Built that
  replacement as a standalone primitive, same first-slice shape S2-A89
  itself took, not yet wired to any parse call site.
  `lz::likely_benefits_from_larger_window_content_defined(data,
  base_window)` answers the identical question S2-A89's detector does
  (does an exact-byte recurrence past `base_window` exist) but selects
  candidate anchor positions with `is_content_defined_anchor`, a
  polynomial hash (`CONTENT_HASH_BASE`, wrapping `u64` arithmetic) over
  each `DETECTOR_ANCHOR_LEN`-byte window, firing on low
  `DETECTOR_STRIDE`-1 bits of the hash — a pure function of a window's own
  bytes, so two identical windows anywhere in `data` always agree on
  whether they are sampled, unlike S2-A89's fixed absolute-position grid.
  Directly demonstrates the fix S2-R9 called for: a repeat planted at
  `5 * DETECTOR_STRIDE + 7` (deliberately off the fixed-stride grid) is
  missed by `likely_benefits_from_larger_window` and found by the new
  function, both assertions in the same test
  (`content_defined_detector_finds_a_repeat_the_fixed_stride_detector_misses`),
  the same "a direct manipulation, not just inferred" standard S2-R9's own
  rejection used. Does not address S2-R9's other, independent finding
  (false positives from incidental anchor collisions on data sampled
  densely enough to hit the birthday bound, e.g. `access_log`):
  content-defined selection changes *where* anchors fall, not how many,
  so that failure mode is untested by this slice and stays open — this
  closes only the alignment blind spot, not the whole wiring question.
  Recomputes the rolling hash from scratch per position rather than
  incrementally (documented as a known follow-up, not a rolling-hash
  bug): correctness over cost for a detector-only primitive not yet on
  any wired path. Review round (PR #634) caught the public function
  underflowing on `base_window < data.len() < DETECTOR_ANCHOR_LEN`: the
  `for i in 0..=data.len() - DETECTOR_ANCHOR_LEN` loop assumed a length
  the early return did not guarantee, panicking on ordinary short input
  the sibling detector's `while i + DETECTOR_ANCHOR_LEN <= data.len()`
  shape handles by degrading to zero iterations. Fixed to match the
  sibling's loop-condition shape; the "rolling polynomial hash" language
  above was also imprecise (it recomputes from scratch, as the next
  paragraph already said correctly) and is now just "polynomial hash". |
  6 new unit tests (367 lib tests total, up from 361):
  early-return at/under `base_window` (mirroring S2-A89's own), the
  underflow regression at `data.len() = 3 < DETECTOR_ANCHOR_LEN`, false on
  a splitmix64 pseudorandom stream with no accidental 8-byte collision
  (the zero-padded counter pattern S2-A89's own noise test used is not
  noise enough here — this detector examines every position, not just
  `DETECTOR_STRIDE`-aligned ones, and a zero-heavy window recurs
  legitimately across the padding; verified by direct construction before
  concluding it was a real recurrence and not a bug, then replaced with
  data that has none), true on a stride-aligned planted repeat, false when
  the same repeat sits inside `base_window`, and the off-grid
  find/miss contrast above. `cargo x check`: 4 stages green.
  `baseline_gate check`: 11 cases, no regression (nothing wired,
  unaffected). | No bpb measurement: this is a detector, not a parse
  change, so there is no champion to diff against — `progress.jsonl`
  records this as `kind: "patch"` with null bpb deltas, same reason
  S2-A89 did for its own first slice. Remaining S1-P4 scope: the
  birthday-bound false-positive question S2-R9 raised is still
  unaddressed by either detector; wiring either one into `parse_optimal`'s
  window choice still needs that answered (a longer anchor, or requiring
  agreement past `DETECTOR_ANCHOR_LEN` before reporting `true`, are the
  two untried ideas) before a gated window bump is worth re-measuring
  against `bench::baseline`'s sealed set the way S2-R9 did. `research/
  progress.jsonl` it142.
- S2-A92 | ACCEPTED | S1-P4's own remaining scope after S2-A91: S2-R9's
  second, still-open failure mode — an incidental `DETECTOR_ANCHOR_LEN`-byte
  agreement (a real 8-byte recurrence, not a hash collision) firing `true`
  with no exploitable long match behind it, measured on `access_log` — and
  S2-A91's own closing note naming "requiring agreement past
  `DETECTOR_ANCHOR_LEN` before reporting `true`" as one of two untried
  fixes (the other, a longer anchor, only lowers the incidence without
  changing the mechanism). Built that fix as
  `lz::likely_benefits_from_larger_window_content_defined_confirmed`, a
  third sibling alongside the fixed-stride and content-defined-only
  detectors (same first-slice, not-yet-wired shape). It runs the identical
  content-defined sampling S2-A91 built, then additionally requires
  `DETECTOR_CONFIRM_LEN` (24, a 32-byte total confirmed run, chosen as a
  starting value pending the wiring slice's own measurement, not tuned
  against any corpus) bytes past each anchor to also agree byte-for-byte
  before reporting `true` (`confirms_past_anchor`), the same
  agrees-past-the-anchor test a real long-range recurrence passes almost
  for free and a merely-common short substring usually does not.
  Deliberately still just a bounds-checked byte comparison, not a match-
  length measurement: `dp_round`'s job stays `dp_round`'s. A confirmation
  window that would run past `data`'s end reports `false` for that
  candidate rather than panicking, symmetric with the anchor step's own
  end-of-data handling. | 3 new unit tests (370 lib tests total, up from
  367): a real extending recurrence (same anchor and same confirmation
  tail at both occurrences) stays `true`, the exact S2-R9 failure shape —
  same anchor, deliberately divergent confirmation tail — is `true` on the
  unconfirmed content-defined detector and `false` on this one (the direct
  A/B proof S2-A91's own off-grid test used, applied to this failure mode
  instead), and a candidate whose confirmation window runs past `data`'s
  end returns `false` without panicking. `cargo x check`: 4 stages green.
  `baseline_gate check`: 11 cases, no regression (nothing wired,
  unaffected). | No bpb measurement, same reason as S2-A89/S2-A91: not yet
  wired to any parse call site, so there is no champion to diff against —
  `progress.jsonl` records this as `kind: "patch"` with null bpb deltas.
  Remaining S1-P4 scope: both of S2-R9's failure modes now have a
  candidate fix (S2-A91 for the alignment blind spot, this entry for the
  incidental-agreement false positive); wiring
  `likely_benefits_from_larger_window_content_defined_confirmed` into
  `parse_optimal`'s window choice and re-measuring against
  `bench::baseline`'s sealed set the way S2-R9 did — including whether
  `DETECTOR_CONFIRM_LEN`'s starting value of 24 is the right one, untested
  here — is the next slice; a large-file-mode alternative (ROADMAP M5
  SPEED territory) remains the other untried branch, unaffected by this
  entry either way. `research/progress.jsonl` it143.
- S2-A93 | ACCEPTED | S1-P4's own remaining scope after S2-A92: wire
  `likely_benefits_from_larger_window_content_defined_confirmed` into
  `parse_optimal`'s window choice and re-measure against
  `bench::baseline`'s sealed set the way S2-R9 did. Built
  `lz::parse_optimal_adaptive_window(data)`: `WINDOW` unless the confirmed
  detector finds a real recurrence past it, in which case
  `lz::ADAPTIVE_WINDOW` (`2^21 - 1`, S2-A63's proven-free-of-format-cost
  ceiling); `codec::ideal_cost_bits_adaptive_window` measures it through
  the real adaptive models the way `ideal_cost_bits_with_window` (left main in #1584) measures
  a fixed window. First measurement reproduced S2-R9's own rejection
  almost exactly: `access_log` (sealed) still regressed (+0.000189 b/B)
  even gated on the confirmed detector, and tracing the exact anchor pair
  it fired on found a genuine, if narrow, 41-byte recurrence (a repeated
  IP address plus fixed log-line preamble recurring at a rare joint
  distance past `WINDOW`, not a birthday-bound collision as S2-R9's
  framing assumed) — the detector was *right*, and gating on it still
  cost bits. Falsified the working hypothesis (S2-A92's framing: "an
  incidental agreement... with no exploitable long match behind it")
  before accepting or rejecting: the confirmed detector already finds
  only real recurrences, so a still-regressing gated case meant the
  regression's cause was elsewhere. Traced it to
  `parse_optimal_with_window`'s own documented contract: `parse_greedy`'s
  seed pass stays bound to the wired `WINDOW` regardless of the `dp_round`
  rounds' window (S2-A61's original design, never load-bearing-tested
  until now), so growing only the search window leaves the DP's first
  price table blind to the far match it is about to reconsider, a worse
  initial guess the iterative reseeding never fully recovers from.
  Confirmed by direct manipulation, not inference: binding both the seed
  pass (via `parse_greedy_with_window`, S2-A65's own primitive) and every
  `dp_round` to the SAME chosen window flipped `access_log` from +0.000189
  to **-0.001109** and `json_records` from +0.000273 to **-0.000383**,
  the exact two cases S2-R9 and this slice's first pass both regressed on.
  Every detector=`true` case improved (`long_range_repeat`: train
  -0.021482, sealed -0.021422, both slightly past even S2-A63's
  unconditional-window numbers; `json_records` -0.000383; `access_log`
  sealed -0.001109); every detector=`false` case stayed exactly at zero
  (`markov_h8_2_trap`, `sqlite_like_records`, `x86_dense_code`,
  `gradient_image` sealed), correctly declining the diffuse,
  no-single-exact-recurrence wins S2-R7 traced to incidental
  multi-megabyte-scale structure rather than a real long-range repeat —
  this gate is deliberately narrower than "any window growth helps," and
  that narrowness is why it never regresses. `DETECTOR_CONFIRM_LEN`'s
  starting value of 24 needed no change: nothing in this measurement
  motivated one. | 3 new unit tests (373 lib tests total, up from 370):
  two in `src/lz.rs` (`parse_optimal_adaptive_window` reproduces
  `parse_optimal`'s output byte-for-byte for `data.len() <= WINDOW`, the
  gate's own early return making this unconditional; a planted confirmed
  repeat just past `WINDOW` round-trips through the real three-round DP
  with at least one token carrying a distance beyond `WINDOW`, the first
  round-trip test in this crate to exercise `bucket()`/`dp_round` against
  a real out-of-`WINDOW` distance end-to-end rather than `dp_round`
  called directly with a wider window parameter), one in `src/codec.rs`
  (the adaptive and wired ideal-cost entry points agree exactly within
  `WINDOW`). `cargo x check`:
  4 stages green. `baseline_gate check`: 11 cases, no regression (nothing
  wired to `compress`/`encode`, unaffected). | Measured with a throwaway
  (uncommitted) scratch binary, `bench/src/bin/
  window_wiring_confirmed_experiment.rs` (deleted after this measurement,
  per S2-R6/S2-R7/S2-R9's convention), on the same cases S2-R9 used so
  the numbers are directly comparable: S2-R9's own four train-eligible
  non-ladder kinds at 4,000,000 bytes (train seed
  `0xC0FFEE123456789A`), both sealed-only kinds at the same length
  (`sealed_seed` of that key), plus S2-A63's own planted
  `long_range_repeat` (len 1,222,672, distance 1,198,576) at both seeds;
  every unconditional-window number reproduced S2-R9's own cross-check
  values to six decimal places. `research/progress.jsonl` it144.
  Remaining S1-P4 scope: this closes the standalone-primitive arc S2-A61
  opened — every slice from here needs to touch `compress`/`encode`
  itself. Wiring `parse_optimal_adaptive_window` into the real codec
  (`encode`'s `Method::Lz` path) and re-measuring through a real
  bitstream against `bench::baseline`'s sealed set (not just ideal cost)
  is the next slice; that wiring is encoder-only (`dp_round`'s
  `Token`/`Move` shape (`Move` left main in #1745) and `bucket()`'s ceiling are unchanged, so decode
  needs no new case and no `FORMAT_VERSION` bump, CLAUDE.md hard rule 5's
  encoder-only carve-out) but regenerates the current-version golden
  fixture per `tests/golden.rs` (issue #290's ruling) and updates
  `bench/baseline.json` for whichever gate cases the detector newly
  fires true on. The several-10s-of-MiB Silesia finals this lead targets
  (`mozilla`, `nci`, `samba`, `sao`, `webster`) stay out of reach either
  way: `ADAPTIVE_WINDOW` is still under 2 MiB.
- S2-A94 | ACCEPTED | S1-P4's own remaining scope after S2-A93: before
  wiring `parse_optimal_adaptive_window` into `encode`'s real
  `Method::Lz` path, built the real-bitstream counterpart to
  `ideal_cost_bits_with_window` (left main in #1584)/`ideal_cost_bits_adaptive_window`, so
  the next slice's measurement would not be flying blind on the
  ideal-vs-real coder gap ADR-0038 documents. `codec::
  encode_tokens` factored into a thin wrapper over a new
  `encode_tokens_with(data, columns, tokens)` taking already-parsed
  tokens, letting two new `pub` entry points reuse its real `Encoder`
  body: `compressed_len_with_window(data, window)` (parses with
  `lz::parse_optimal_with_window`) and `compressed_len_adaptive_window(data)`
  (parses with `lz::parse_optimal_adaptive_window`), returning the real
  payload byte length rather than a modeled cost sum. `encode_tokens`
  itself is untouched — still `lz::parse_optimal(data)` unconditionally
  — so this is purely additive: `compress`/`decompress` behavior does
  not change. Standalone primitive, same shape every earlier S1-P4 slice
  took. | 1 new unit test (374 lib tests, up from 373):
  `compressed_len_adaptive_window` matches `encode_tokens`'s own wired
  length exactly for data at or under `WINDOW`, the gate being
  unconditionally false there (same reason
  `ideal_cost_bits_adaptive_window_matches_wired_window_within_window`
  holds at the ideal-cost layer). `cargo x check`: 4 stages green.
  `baseline_gate check`: 11 cases, no regression (nothing wired to
  `compress`/`encode`, unaffected). | No bpb measurement of its own:
  this is infra enabling the next slice's real-bitstream measurement,
  same as S2-A1/S2-A50/S2-A61 before it; `research/progress.jsonl`
  records it as `kind: "patch"` with null bpb deltas.
- S2-R11 | REJECTED | S1-P4's own remaining scope after S2-A94: used
  `compressed_len_with_window` (left main in #1584)/`compressed_len_adaptive_window` to
  re-measure S2-A93's wiring decision through a real bitstream, not
  just ideal cost, at S2-R9/S2-A93's exact scale (4,000,000 bytes, train
  seed `0xC0FFEE123456789A`) but across every train-eligible non-ladder
  `DatasetKind` this crate currently defines — five, not the four S2-R9
  happened to test: `JsonRecords`, `Base64Wrapped`, `InterleavedAudio16`,
  `SqliteLikeRecords`, `X86DenseCode` — plus both sealed-only kinds and
  `long_range_repeat` at both seeds. Every case S2-A93 already tested
  reproduced its ideal-cost numbers closely through the real coder too
  (`access_log` sealed -0.001108 vs S2-A93's -0.001109; `json_records`
  -0.000384 vs -0.000383; `long_range_repeat` train -0.021481/sealed
  -0.021422, both matching to five decimal places), confirming the
  ideal-vs-real gap never flips an accept/reject verdict on any of them.
  But `Base64Wrapped(train)`, outside S2-R9's own four-kind sweep,
  regressed: 0.470048 -> 0.475922 b/B, **+0.005874**, a third distinct
  confirmed-detector failure mode after S2-R9's alignment blind spot
  (fixed by S2-A91) and incidental-collision false positive (fixed by
  S2-A92). Traced by direct manipulation, not inference: the detector
  fires `true` on this data, and the 1,529 resulting match tokens
  landing past `WINDOW` (lengths 60-81 bytes) are confirmed genuine
  recurrences, not hash collisions — the same "detector right, gate
  still costs bits" shape S2-A93 diagnosed for `access_log`, but this
  time not explained by the seed/search window mismatch S2-A93 fixed
  (both are already bound to the same window here). Mechanism not
  isolated further: whether these far matches displace cheaper local
  matches/reps outright, or just carry bucket 20's flat 20-raw-bits
  price (paid identically whether the match lands 1 byte or 1 MiB past
  `WINDOW`) for too little length to earn it, needs a slice of its own.
  `research/corpus/POLICY.md`'s accept bar is per-case by this lead's
  own precedent (S2-A93: "every detector=false case stayed exactly at
  zero"); a new real regression on a previously-untested train kind
  fails it regardless of the aggregate direction. `encode_tokens` stays
  unwired from the adaptive gate. Remaining S1-P4 scope: isolate why
  `Base64Wrapped`'s confirmed far matches net-lose before either adding
  a fourth detector condition or accepting that closing this lead needs
  gating on a kind's own local-match density, not just a byte-content
  anchor. | Measured with a throwaway, uncommitted scratch binary
  (`bench/src/bin/adaptive_window_wiring_experiment.rs`, deleted after
  this measurement, same convention as S2-A93's own).
  `research/progress.jsonl` it146.
- S2-A95 | ACCEPTED | S1-P4's own remaining scope after S2-R11: isolate
  why `Base64Wrapped(train)`'s confirmed far matches net-lose, left open
  as "mechanism not isolated further" by S2-R11. Standalone token-level
  diagnostic, no wiring change: ran both `lz::parse_optimal_with_window(data,
  WINDOW)` and `lz::parse_optimal_adaptive_window(data)` on S2-R11's own
  case (`base64_wrapped`, 4,000,000 bytes, train seed
  `0xC0FFEE123456789A`), then classified each of the adaptive parse's
  1,529 far-distance `Match` tokens (`distance > WINDOW`) by what the
  `WINDOW`-capped parse chose at the identical byte position: 484 (32%)
  displaced an active `Token::Rep`, 581 (38%) displaced an in-window
  `Token::Match`, 464 (30%) displaced a literal run. Of the 484
  rep-displacements, 463 (96%) are a real length win over the rep they
  replaced (median far length 60 bytes vs median displaced-rep length
  30), not a tie or a shorter trade — ruling out "same length, needlessly
  pricier" as the mechanism, and S2-R11 already ruled out detector error
  (the far matches are real, non-colliding recurrences). Traced instead
  to `relax_match_candidate`'s own fixed distance-bucket tax: any
  `distance > WINDOW` lands in `bucket` 20 (`ADAPTIVE_WINDOW` is
  `2^21 - 1`, one bucket wide), so `offset_cost` pays `extra_bits(20)`
  (20 raw bits) plus `EXTRA_HEADER_BITS_PRICE` (1.6) on top of the
  modeled offset-symbol price — a tax paid identically whether the match
  lands 1 byte or 1 MiB past `WINDOW` — while `relax_rep_candidates`
  prices the same-slot continuation with no distance cost at all. The DP
  is optimal against its own reseeded ideal price table; the real coder
  still nets a loss because that fixed tax, amortized over roughly 2x
  more literal-equivalent bytes at base64's near-uniform alphabet, does
  not out-earn a rep's near-zero marginal cost 484 times over. Confirms
  a pricing/gating mechanism, not a detector one: rules out a fourth
  detector-confirmation condition as this lead's next move and points at
  gating or pricing that accounts for what a far match displaces, not
  just whether it is a real recurrence. | Measured with a throwaway,
  uncommitted scratch binary (`bench/src/bin/adaptive_window_base64_diag.rs`,
  deleted after this measurement, same convention as
  S2-A93/S2-A94/S2-R11's own). No new bpb number: this diagnostic
  classifies S2-R11's already-recorded regression rather than measuring a
  new candidate; `research/progress.jsonl` records it as `kind: "patch"`
  with null bpb deltas, the same shape as S2-A89/S2-A91/S2-A92/S2-A94
  (standalone, not wired, no champion to diff against). Full record:
  `research/progress.jsonl` it147.
- S2-A96 | ACCEPTED | S1-P4's own remaining scope after S2-A95: before
  re-testing S2-R9's own rejected seed/search window mismatch on
  `base64_wrapped`, exposed
  `lz::parse_optimal_with_seed_and_search_window` as `pub(crate)` (was
  private to `lz.rs`) and added `codec::
  compressed_len_with_seed_and_search_window(data, seed_window,
  search_window)` (left main in #1584, as was
  `lz::parse_optimal_with_seed_and_search_window`), the real-`Encoder` counterpart to
  `compressed_len_with_window`/`compressed_len_adaptive_window` that
  exposes both windows as independent parameters instead of only the two
  matched policies those two already wire. `encode_tokens` itself is
  untouched, so `compress`/`decompress` behavior does not change.
  Standalone capability, same shape S2-A94 took for the matched-window
  case. | 1 new unit test (375 lib tests, up from 374):
  `compressed_len_with_seed_and_search_window(data, WINDOW, w)` matches
  `compressed_len_with_window(data, w)` exactly, the identity
  `parse_optimal_with_window`'s own contract guarantees. `cargo x check`:
  4 stages green. `baseline_gate check`: 11 cases, no regression (nothing
  wired). | No bpb measurement of its own: infra enabling the next
  slice's measurement, same reason as S2-A1/S2-A50/S2-A61/S2-A94;
  `research/progress.jsonl` records it as `kind: "patch"` with null bpb
  deltas. Full record: `research/progress.jsonl` it148.
- S2-R12 | REJECTED | S1-P4's own remaining scope after S2-A96: S2-A95
  traced `Base64Wrapped(train)`'s far-match net-loss to the fixed
  bucket-20 distance tax outearning a rep's near-zero marginal cost, but
  left open whether that tax is itself inflated by the price table's own
  self-reinforcement — the seed pass and every `dp_round` round share the
  SAME window under `parse_optimal_adaptive_window`'s matched-window
  contract (S2-A93), so a round-1 far match (chosen by
  `parse_greedy_with_window`, not cost-aware) cheapens bucket 20's
  reseeded price for rounds 2 and 3, entrenching more far matches whether
  or not they earn their keep. Hypothesis: decoupling the seed pass from
  the search window (S2-R9's own original, since-rejected mismatch:
  seed capped at `WINDOW`, `dp_round` searching `ADAPTIVE_WINDOW`) starves
  that reinforcement loop of its round-1 seed and should recover most, if
  not all, of `Base64Wrapped(train)`'s loss. | Measured with a
  throwaway, uncommitted scratch binary
  (`bench/src/bin/adaptive_window_seed_ablation.rs`, deleted after this
  measurement, same convention as S2-A93/S2-A94/S2-R11/S2-A95's own),
  using S2-A96's new capability (left main in #1584): `base64_wrapped(4_000_000,
  0xC0FFEE123456789A)`, baseline `compressed_len_with_window(data,
  WINDOW)` = 235,024 bytes (0.470048 b/B, reproducing S2-R11's own number
  exactly, confirming this harness measures the identical thing), matched
  (`compressed_len_with_seed_and_search_window(data, ADAPTIVE_WINDOW,
  ADAPTIVE_WINDOW)`) = 237,961 bytes (0.475922 b/B, **+0.005874**,
  reproducing S2-R11's own regression exactly), mismatched
  (`compressed_len_with_seed_and_search_window(data, WINDOW,
  ADAPTIVE_WINDOW)`) = 235,826 bytes (0.471652 b/B, **+0.001604**). Same
  capability against both sealed-only kinds at the same length and
  `sealed_seed` of the same key, as a fresh cross-check rather than a
  reference to a different slice's numbers: `access_log` mismatched
  +0.000190 (matched -0.001108, both reproducing S2-R9's +0.000189 and
  S2-A93's -0.001109 to the fifth decimal place) and `gradient_image`
  mismatched +0.000092 (exactly reproducing S2-R9's own unconditional-bump
  number, itself `ideal_cost_bits_with_window`'s seed-always-`WINDOW`
  contract — S2-R9's "unconditional bump" was already the mismatched
  policy throughout this lead, never the matched one); matched forces
  +0.056180 on `gradient_image`, far worse than either, confirming why
  `parse_optimal_adaptive_window`'s detector gate declining to fire on it
  at all (S2-A93: "every detector=false case stayed exactly at zero")
  is load-bearing, not incidental. **Rejected**: the mismatch recovers
  most of `Base64Wrapped(train)`'s loss (+0.005874 -> +0.001604, roughly
  73% smaller) but does not flip it to an improvement, and it regresses
  both sealed-only kinds versus their matched numbers (`access_log`
  +0.000190 vs -0.001108, `gradient_image` +0.000092 vs the gate's actual
  0.0) — failing this lead's own per-case accept bar on every axis
  measured. Confirms the self-reinforcement mechanism is real and
  explains most, not all, of S2-A95's diagnosed tax: a genuine residual
  (~0.0016 b/B, roughly a quarter of the original loss) survives even
  with round-1's price table blind to the far match, so bucket 20's tax
  outearning a rep's cost is not solely an artifact of adaptive
  reseeding. No single global seed-window policy serves every case:
  matched is strictly better for every previously-accepted detector=true
  case (and for the gate itself, since it is what the gate actually
  runs), mismatched is merely less-bad for `Base64Wrapped` alone. Closes
  the seed-window lever as a viable fix for this lead: the seed/search
  mismatch stays rejected globally (S2-R9 stands), and
  `parse_optimal_adaptive_window`'s matched-window contract is unchanged.
  Remaining S1-P4 scope: the residual bucket-20-tax-vs-rep-cost gap
  S2-A95 named is now quantified (~0.0016 b/B on this case) and confirmed
  independent of seed reinforcement; a pricing or gating change that
  accounts for what a far match displaces — not a fourth detector
  condition, not a seed-window policy — is what is owed next.
  `research/progress.jsonl` it149.
- S2-A97 | ACCEPTED | S1-P4's own remaining scope after S2-R12: the
  pricing/gating fix S2-R12 named — weighing a far match against the rep
  continuation it displaces — needs to know that continuation's length
  before it can price anything, and nothing in `dp_round`'s current shape
  exposes it without a fresh scan. Standalone primitive, no wiring:
  `lz::best_active_rep_len(data, i, reps, rep_carry)` factors the
  per-slot `rep_match_len` scan `relax_rep_candidates` already runs into
  a reusable query, the single longest active rep continuation at `i` (or
  `None` below `MIN_REP_LEN`), reusing the same carry so a call across
  consecutive positions on one run stays O(1) — the same issue #179
  hazard that makes `best_rep`'s plain `match_len` loop safe only for
  `parse_greedy`'s once-per-token caller, not a per-position one.
  `#[allow(dead_code)]`, justified inline: `RepCache` is `pub(crate)`, so
  this can't dodge `dead_code` the way `lib.rs`'s doc-hidden `pub`
  modules do for a whole unwired research primitive (`src/lib.rs`'s own
  comment on that pattern, S2-A2). Deliberately leaves the actual wiring
  decision open: how much of a length edge a far match needs over the rep
  it displaces to be worth bucket 20's fixed tax is exactly the kind of
  threshold S2-R3/S2-R5 warn against picking by eye rather than
  measuring. | 4 new unit tests (380 lib tests, up from 376): no cached
  distance reaches back at `i = 0`;
  the one matching cached distance on a planted 5-byte repeat; the
  longest of two matching distances at the same position (not just
  whichever slot is checked first — the losing distance's shorter length
  is independently verified); a length-1 match (below `MIN_REP_LEN`)
  filtered to `None`. `cargo x check`: 4 stages green. `baseline_gate
  check`: 11 cases, no regression (nothing wired). | No bpb measurement:
  standalone capability, not yet a priced candidate — `research/
  progress.jsonl` records this as `kind: "patch"` with null bpb deltas,
  same reason as S2-A50/S2-A89/S2-A94/S2-A96. Remaining S1-P4 scope: wire
  this into `relax_match_candidate` behind a length-edge threshold and
  measure against S2-R12's own residual (~0.0016 b/B on
  `Base64Wrapped(train)`), or accept the large-file-mode alternative if
  no threshold clears every prior slice's per-case accept bar.
  `research/progress.jsonl` it150.
- S2-R13 | REJECTED | S1-P4's own remaining scope after S2-A97: wired
  `best_active_rep_len` into `relax_match_candidate` exactly as S2-A97
  named — a beyond-`WINDOW` match distance (only reachable through
  `parse_optimal_adaptive_window`'s matched-window policy, never the
  wired `compress`/`encode` path, since the wired search never exceeds
  `WINDOW`) is skipped entirely when an active rep exists at the same
  position and the match's real length does not clear that rep's length
  by a new `FAR_MATCH_REP_LEN_EDGE` constant, gating on the exact
  displacement S2-R12 named. | Swept `FAR_MATCH_REP_LEN_EDGE` at 0, 4, 8,
  16, 24 bytes with a throwaway, uncommitted scratch binary
  (`bench/src/bin/far_match_edge_sweep.rs`, deleted after this
  measurement, per S2-R9/S2-A93/S2-R12's own convention), same corpus and
  seeds as those three (`base64_wrapped`/`markov_h8_2_trap`/
  `sqlite_like_records`/`x86_dense_code`/`json_records` at 4,000,000
  bytes, train seed `0xC0FFEE123456789A`; `access_log`/`gradient_image`
  at `sealed_seed` of that key; `long_range_repeat` at both). Sanity-
  checked the harness before sweeping by forcing `active_rep_len` to
  `None` (gate never fires): every case reproduced S2-A93/S2-R12's own
  published numbers to five decimal places
  (`base64_wrapped` +0.005874, `access_log` -0.001108, `json_records`
  -0.000384, `long_range_repeat` -0.021481/-0.021422 train/sealed, every
  detector-false case exactly 0.0). | **Rejected**: the gate does not
  discriminate S1-P4's two outcomes by length-over-displaced-rep alone.
  `Base64Wrapped(train)`'s regression barely moved across the entire
  swept range (edge 0: +0.005874, edge 4: +0.005886 — briefly *worse*,
  a DP-reachability side effect of removing an option rather than a
  mispriced one — edge 8/16: +0.005878, edge 24: +0.005800, recovering
  at most ~4.6% of S2-R12's ~0.0016 b/B residual at the largest edge
  measured), while `access_log`'s already-accepted matched-window win
  eroded well before that: unchanged at edge 0/4 (-0.001108), then
  -0.001020 at edge 8 and -0.000910 at edge 16, roughly half its win
  gone. `json_records` moved by 0.00001 b/B across the same range
  (-0.000384 to -0.000394), noise-scale and non-monotonic with edge, not
  this lead's target either way; `long_range_repeat` (both seeds) stayed
  fixed at its S2-A93 numbers through edge 16, the only tested case
  confirming the gate can leave a genuine long-range win completely
  alone. Edge 24's own `access_log`/`json_records`/`long_range_repeat`
  values were not collected: the sweep was stopped once the trend
  through edge 16 was unambiguous, an honest gap in this record rather
  than a claim about edge 24's full case set. Mechanism: `access_log`'s
  one real far-match win (S2-A93's confirmed 41-byte IP/preamble
  recurrence) and `base64_wrapped`'s bad far matches (S2-A95's classified
  rep-displacements) evidently overlap in length-over-active-rep profile
  — a single fixed edge that suppresses enough of the latter to matter
  also suppresses some of the former, faster than it recovers anything.
  Generalizes S2-R12's own "no single global policy serves every case"
  finding from the seed-window lever to this one: a length-only
  displacement gate is not the differently-shaped pricing/gating change
  this lead still owes; separating a far match worth its bucket-20 tax
  from one that is not needs a signal this DP does not yet compute
  (plausibly how many future positions the displaced rep slot would
  still have served, not just its length at the one position it is
  compared at). No source under `src/` changed: `lz::best_active_rep_len`
  was wired into `relax_match_candidate` and `dp_round` for this
  measurement, then reverted in full (`git checkout -- src/lz.rs`),
  matching S2-D4/S2-D5's own convention for an investigation that finds
  no honest slice worth keeping. `research/progress.jsonl` it151.
  Remaining S1-P4 scope: the ~0.0016 b/B residual on
  `Base64Wrapped(train)` is still open; both the seed-window lever
  (S2-R12) and a length-based displacement gate (this entry) are now
  closed, so the next idea needs a signal neither used.
- S2-A98 | ACCEPTED | S1-P4's own remaining scope after S2-R13: tested
  the signal S2-R13's own closing paragraph named — "how many future
  positions the displaced rep slot would still have served, not just
  its length at the one position it is compared at" — before wiring
  anything. Standalone token-level diagnostic, no `src/` change: for
  every far-distance (`distance > lz::WINDOW`) `Token::Match` the
  adaptive parse chose where the `WINDOW`-capped parse's token covering
  that same byte position was a `Token::Rep` (S2-A95's own
  classification, extended to cover a far match starting mid-token, not
  only at a small-parse token boundary — a boundary-only version of this
  same classification reproduced the literal bucket exactly (464) but
  undercounted match (372 of 581) and rep (196 of 484) by conflating
  "no small-parse token starts here" with "no small-parse token covers
  here"), checked whether the displaced rep's distance still
  matches at least 2 bytes starting exactly where the far match ends.
  Ran across every case this lead has measured a real accept/reject
  verdict on: `base64_wrapped` (train, the bad case), `access_log`
  (sealed, the one genuine win), `json_records` (train, also an
  accepted win), `long_range_repeat` (both seeds, the strongest genuine
  win — zero far matches displace a rep there, the repeat is reached
  from a cold cache). **Falsified**: `base64_wrapped`'s bad far matches
  leave future rep service on the table 27.7% of the time (134 of 484);
  `access_log`'s genuinely-accepted far matches do so *less* often,
  5.1% (4 of 78), and `json_records`'s own accepted win does so *more*
  often than either, 47.8% (66 of 138). A signal that tracked "far match
  is bad" would show `base64_wrapped` highest and the two accepted wins
  lowest; the actual ordering is `access_log` (accepted) <
  `base64_wrapped` (rejected) < `json_records` (accepted), no monotonic
  relationship to accept/reject status at all. Mechanism: this
  falsifies "far match is bad because it cuts off a rep that still had
  more to give" as a per-case story. S2-A95's own diagnosis stands
  unchallenged instead — the fixed bucket-20 distance tax (20 raw bits
  plus `EXTRA_HEADER_BITS_PRICE`) is an amortized-cost problem, paid
  identically whether the displaced rep was about to run dry or not, so
  whether it *would* have kept serving is the wrong axis to gate on.
  Remaining S1-P4 scope: both signals S2-R12/S2-R13/this entry tried
  (seed reinforcement, raw displaced length, future displaced service)
  are closed; what is left is either a pricing model that actually
  amortizes bucket 20's fixed tax against expected reuse of the *new*
  distance a far match introduces (an untried angle: a far match's
  price should fall the more likely its own distance is to recur, the
  same reasoning `relax_rep_candidates` already gives an existing rep,
  which nothing in `relax_match_candidate` currently does) or the
  large-file-mode alternative. | Measured with a throwaway, uncommitted
  scratch binary (`bench/src/bin/far_match_future_service_diag.rs`,
  deleted after this measurement, same convention as
  S2-A93/S2-A94/S2-R11/S2-A95/S2-R12/S2-R13's own). Harness
  cross-checked against S2-A95's own published counts before adding the
  future-service check: reproduced 1,529 total far-distance tokens,
  464/581/484 literal/match/rep displacement split, exactly. | No bpb
  measurement: this diagnostic classifies existing parses rather than
  measuring a new candidate; `research/progress.jsonl` records it as
  `kind: "patch"` with null bpb deltas, the same shape as
  S2-A89/S2-A91/S2-A92/S2-A94/S2-A95. Full record: `research/
  progress.jsonl` it152.
- S2-R14 | REJECTED | S1-P4's sole remaining pricing angle after S2-A98,
  named there as untried: amortize a fresh match's distance tax against
  the expected reuse of the *new* distance that match introduces, so a
  far match's price falls the more likely its own distance is to recur,
  "the same reasoning `relax_rep_candidates` already gives an existing
  rep, which nothing in `relax_match_candidate` currently does."
  Implemented as `lz::distance_reuse_count(data, end, distance)`, a
  bounded forward walk over the `REUSE_LOOKAHEAD` positions past a
  match's end counting how many times that distance matches again for at
  least `MIN_REP_LEN` bytes (capped at `MAX_COUNTED_REUSES`; the walk
  advances by at least one position per step and stops at the lookahead,
  so it is O(1) per DP position, not O(remaining data)), with
  `relax_match_candidate`'s `offset_cost` divided by `1 + reuses`. Taken
  once per position from the full match's end and applied to every
  `LENGTH_STEPS` breakpoint, since the quantity estimated is a property
  of the distance and its neighbourhood, not of where the DP cuts the
  match. Encoder-only by construction: prices feed `dp_round`'s ranking
  and never the token stream's own bookkeeping, so `replay`/`decode` are
  untouched and any count whatsoever still yields a round-trippable
  parse, confirmed (not assumed) by a `decompress(compress(x)) == x`
  assertion on all 13 buffers at every measured point (169 round-trips
  across the grid below, none failed).
  Measured on `bench::baseline`'s 11 train-tier cases and the two
  sealed-only kinds (`access_log`, `gradient_image` at
  `sealed_seed(CASE_SEED)`), `CASE_LEN` 50,000, real bitstreams through
  `mothergod::compress`, baseline and candidate from the same binary on
  the same host so the per-case deltas are paired. **Train mean
  +0.144495 b/B** at `REUSE_LOOKAHEAD` 64 / `MAX_COUNTED_REUSES` 3:
  `entropy_ladder_h4` +0.384960, `x86_dense_code` +0.308960,
  `markov_h8_2_trap` +0.223680, `entropy_ladder_h2` +0.223520,
  `base64_wrapped` +0.134080, `json_records` +0.123040,
  `sqlite_like_records` +0.109760, `entropy_ladder_h1` +0.080640,
  `entropy_ladder_h6` +0.000800, `entropy_ladder_h8` and
  `interleaved_audio16` exactly flat. Sealed: `access_log` +0.089760,
  `gradient_image` flat. **Not a tuning failure.** Swept the full 4x3
  grid (`REUSE_LOOKAHEAD` 8/16/64/256 x `MAX_COUNTED_REUSES` 1/2/3) on
  train only, as `research/corpus/POLICY.md` permits: no case improved
  at any of the twelve points, and the damage is monotone in the
  discount at fixed lookahead (`entropy_ladder_h1` +0.023520 / +0.051520
  / +0.080640 at lookahead 64 for cap 1 / 2 / 3). The gentlest point in
  the grid, lookahead 8 with cap 1, a discount of at most 2x looking
  8 bytes ahead, still costs **+0.085804 b/B** train mean. Dose-response
  in the wrong direction across a grid with no improving cell is the
  signature of a wrong rule, not an undertuned one.
  Mechanism, measured rather than reasoned: a token-mix diagnostic over
  `parse_optimal`'s output, same cases, baseline vs candidate. The
  discount converts rep tokens into fresh matches, which is precisely
  backwards. `json_records`: `Token::Match` 415 -> 1,208 (2.9x),
  `Token::Rep` 1,483 -> 1,003, rep-covered bytes 33,343 -> 19,621.
  `sqlite_like_records`: match 971 -> 4,955 (5.1x), rep 3,636 -> 1,363,
  rep bytes 20,178 -> 2,737. `base64_wrapped`: match 369 -> 1,120, rep
  1,316 -> 664. `access_log`: match 1,379 -> 1,921, rep 152 -> 26. The
  four cases whose distances genuinely recur, exactly the four the
  reuse signal fires hardest on, are the four that shed the most free
  rep coverage. `entropy_ladder_h1` states it most sharply: total tokens
  *fell* 5,945 -> 3,984 (literals 3,198 -> 571 absorbed into longer
  matches) while bits/byte *rose* 6.4%, so the parse got shorter in
  tokens and more expensive in bits. On `json_records` the +0.123040
  b/B is 6,152 bits over 793 extra match tokens, ~7.8 bits each, the
  same order as a fresh distance at this data's bucket range (10-12 raw
  bits plus modeled price plus `EXTRA_HEADER_BITS_PRICE`) net of the
  literals and reps those matches absorbed.
  So the rebate double-counts a saving that already exists. Every reuse
  the lookahead counts is a rep the DP *already* prices at near-zero
  where it actually occurs, via `relax_rep_candidates`. Crediting the
  introducing match for those same reps books the saving twice: once at
  the cheap rep token that really earns it, and again as a discount on a
  token that will pay the full distance on the wire. `dp_round`'s price
  then stops estimating emitted bits, so its shortest path stops being
  the shortest bitstream, and it buys that mispriced match by spending
  the very rep tokens whose existence justified the discount. This also
  corrects the framing S2-A95 bequeathed to this lead: the asymmetry it
  measured (a match pays for its distance, a following rep does not) is
  *correct accounting*, not a mispricing. The distance genuinely costs
  what it costs, once, at the token that emits it, and the reps that
  follow genuinely cost near nothing. The DP was right; four slices
  (S2-R12, S2-R13, S2-A98, this one) have now looked for a defect in a
  number that was never wrong.
  Encode time also rose, modestly and as designed-for rather than as a
  surprise (the lookahead is O(1) per position but not free):
  compress-plus-decompress wall clock at the primary point grew
  `markov_h8_2_trap` 0.235s -> 0.299s and `x86_dense_code` 0.176s ->
  0.226s; at lookahead 256, `json_records` 0.116s -> 0.181s.
  Candidate code (`distance_reuse_count`, `REUSE_LOOKAHEAD`,
  `MAX_COUNTED_REUSES`, and `relax_match_candidate`'s `data` parameter
  and divided `offset_cost`) reverted in full, per the
  `compression-experiment` skill; measured with throwaway, uncommitted
  scratch binaries (`bench/src/bin/reuse_amortization_measure.rs`,
  `bench/src/bin/reuse_token_diag.rs`, a sweep driver), deleted after
  measurement, the same convention as S2-A93 through S2-A98. One
  incidental honesty note, which is why the baseline column above is
  measured rather than read from the committed file: this host measures
  `entropy_ladder_h6` at 6.178240 against `bench/baseline.json`'s
  6.1792, a 0.00096 b/B *improvement* some past encoder change earned
  without regenerating the file. `baseline_gate check` is green on a
  clean tree, correctly: it fails on regression past `TOLERANCE_BITS`
  and has no reason to chase an improvement. But a paired comparison
  against a stale column would have credited this candidate 0.00096 b/B
  it did not earn. `research/progress.jsonl` it153. Remaining S1-P4
  scope: with reuse amortization closed, no pricing or gating signal
  proposed for this lead since S2-R11 survives contact. What is left is
  the large-file-mode alternative (ROADMAP M5 territory, a deliberate
  mode distinct from the default rather than a parse heuristic), or
  accepting that far-match residue on this data is not a pricing
  problem at all.
- S2-A99 | ACCEPTED | S1-P2's own remaining scope after S2-R10: its own
  closing paragraph named two branches once both the intra-round pricing
  angle and the match-finder search-quality angle closed — "a modeling
  primitive that reaches structure a binary-tree parse cannot (e.g. a
  schema-aware/typed-field literal model, in the spirit of S1-P5's
  per-column direction but for pre-transpose or mixed-type records)" or
  accepting the ceiling. Also weighed against S1-P8 (GLN-style
  predictors/more experts), unblocked since S1-P1's SSE resolution but a
  one-line lead with zero design decisions recorded anywhere in this
  repo about what a gated linear network should look like here: a first
  slice there would have meant inventing the gating architecture from
  scratch under this session's time budget, real risk of the "half
  understood" failure this lead's own selection criteria warn against.
  S1-P2's own named branch, by contrast, already has a worked precedent
  (S1-P5's column expert) and a concretely specified target
  (sqlite/json/jsonl), so it is the better-grounded pick. New module
  `src/fieldtype.rs`: `FieldClass` (`Whitespace`/`Structural`/`Numeric`/
  `Text`), `FieldState` (`in_quotes`, `escaped`, `class`), and
  `FieldState::advance` folding one byte at a time into the next state —
  the same "cheap rolling state, no lookahead" shape
  `literal::advance_word_hash` already uses for its own alnum-run signal,
  applied to JSON-shaped syntax instead: outside a quoted string, a byte
  classifies as `Structural` (`{ } [ ] : , "`), `Whitespace`
  (` \t\n\r`), `Numeric` (`- . 0-9`), or `Text` (everything else);
  inside a quoted string every byte is `Text` regardless of shape (a
  digit or brace inside a string is string content, not a numeric or
  structural field), with `escaped` absorbing the byte immediately after
  an unescaped `\` unconditionally so `\"` never closes the string and
  `\\` never leaves a dangling escape. `field_bank` maps a `FieldState`
  into a fixed `0..FIELD_BANKS` (8: four classes times in/out of quotes,
  so quoted-string `Text` and unclassified `Text` occupy different banks)
  the same way `column::column_bank` wraps `column_of`'s unbounded result
  — moot for overflow here since every input is already bounded by
  construction, kept as the one named constant a future bank-sizing
  caller reads instead of re-deriving `4 * 2`. Hypothesis this slice
  itself does not test: unwired, so no bits/byte claim. Standalone,
  same "first slice, not yet wired" shape as S2-A42/S2-A57/S2-A61/S2-A64:
  17 unit tests (structural/whitespace/numeric/text classification
  outside quotes, digits and braces reclassified to `Text` inside
  quotes, single and double backslash escape handling, a realistic JSON
  record classified byte-by-byte end to end, the bank-space bound, and
  that `field_bank` is a pure function of `(class, in_quotes)` alone, not
  of byte history). `cargo x check`: 4 stages green. `baseline_gate
  check`: 11 cases, no regression (nothing wired). Remaining S1-P2 scope:
  the ideal-cost pairing S2-A69's methodology used for the column
  expert's own equivalent question — blend a field-class-keyed eighth
  expert into the shipped six under `sqlite_like_records`/`json_records`
  and the sealed set, before any real wiring — still unbuilt.
  `research/progress.jsonl` it154.
- S2-R15 | REJECTED | S1-P2's own remaining scope after S2-A99: the
  ideal-cost pairing S2-A69's methodology used for S1-P5's column expert
  (`Literal::ideal_cost_bits_column_expert_pair`), applied to S2-A99's
  field-class classifier instead. Hypothesis: blending a
  `fieldtype::field_bank(field_state)`-keyed expert into `Literal`'s
  six-expert mix as a seventh, where `field_state` is the
  `fieldtype::FieldState` folded over every byte strictly before the one
  being priced (never the byte itself — folding that in would leak the
  answer being priced into its own context), reduces ideal-cost bits/byte
  on `bench::baseline`'s `sqlite_like_records`/`json_records` cases
  without regressing the sealed set. New `Literal::
  ideal_cost_bits_fieldtype_expert_pair` and `FieldExpertState`: same
  shape as S2-A69's `ideal_cost_bits_column_expert_pair`/
  `ColumnExpertState` before their own SSE field landed (deliberately
  pre-SSE, same scoping note S2-A69 gave — a separable question for a real
  wiring slice, not this one), reusing this codebase's own
  already-extracted `fixed_point_scale`/`adapt_weight`/
  `expert_estimates`/`crate::rescale_bank` helpers rather than duplicating
  their logic inline the way S2-A69's original commit had to before its
  own later deslop (#396) pulled them out. `codec::
  ideal_cost_bits_fieldtype_expert_experiment` pairs this against the
  shared flag/length/offset/slot costs the same way `CostSink` does, via a
  `FieldExpertCostSink` that folds `field_state` incrementally
  (`bank_before`): since `walk_tokens` visits literal and copy positions
  in strictly increasing `context.position` order and a copy token's
  replayed bytes are always `data`'s own bytes at that span, folding the
  span since the last position visited straight from `data` needs no
  separate per-copy-byte hook on `TokenSink`, unlike `column::column_of`'s
  pure-position formula which needed no fold at all. | Measured
  (model-cost, not real-bitstream; `bench` crate generators; via an
  uncommitted scratch driver, `bench/src/bin/
  scratch_fieldtype_expert_experiment.rs`, deleted after this measurement,
  same convention as every prior scratch driver): train, the same
  rotated-window shape S2-A69/S2-R8 used (150,000 generated bytes,
  50,000-byte window at offset 50,000, train seed
  `0xC01D_BEEF_1234_5678`) — `sqlite_like_records`: baseline 4.070786 ->
  with-field 4.069077 bpb, **-0.001709**. `json_records`: baseline
  0.604557 -> with-field 0.603621 bpb, **-0.000936**. Sealed, both
  sealed-only kinds (`DatasetKind::sealed_only`) at `CASE_LEN` 50,000,
  `sealed_seed` of the same train seed, not rotated — measured both,
  unlike S2-A69's own column expert, which measured only `gradient_image`
  because its `columns` parameter had no principled value for
  `access_log`'s line-oriented, non-fixed-width format; this classifier
  needs no such parameter, so both are equally applicable, the same
  "measure both sealed-only kinds when the mechanism applies
  unconditionally" practice S2-R6/S2-R7/S2-A63 followed: `access_log`
  baseline 0.914719 -> with-field 0.910645 bpb, **-0.004075** (an
  improvement). `gradient_image` baseline 6.059044 -> with-field
  6.060642 bpb, **+0.001598** (a regression). Train improved on both
  named targets and one sealed-only kind improved, but `gradient_image`
  regressed — corpus policy's accept rule (train improvement AND no
  validation regression) fails, the same binary reading S2-R3/S2-R4/S2-R7
  established: "no validation regression" draws no tolerance line for
  magnitude, and a carve-out here that those entries did not get would be
  tuning the accept rule against the outcome, not applying it. |
  Mechanism: `gradient_image` is raw gradient pixel data with no
  JSON-shaped syntax at all — `FieldState::advance`'s
  quote/structural/numeric/whitespace classes have nothing real to key on
  there, so the bank a given position lands in is close to arbitrary
  (occasional digit-valued bytes land in the `Numeric` bank by coincidence
  of their numeric byte value, not because the data has numeric-literal
  structure), and blending that near-noise in as a seventh expert costs a
  small but real, not-fully-suppressed mixing tax even though the mixer is
  free to downweight it — the same "the mixer is free to downweight it
  where it is not useful" framing S2-A69's own entry used to explain why
  its column expert's worst case merely broke even, not a guarantee every
  case breaks even. The two named train targets (`sqlite_like_records`,
  `json_records`) and `access_log` (log-line text with quoted path
  segments and bracketed timestamps, JSON-adjacent enough for the
  classifier to track something real) all improved, consistent with the
  signal being genuine on data that actually has the syntax this
  classifier reads — but S1-P2's own selection criteria, and this
  project's corpus policy, both require every measured sealed case to
  hold, not just the ones the hypothesis was aimed at. Candidate code
  (`FieldExpertState`, `Literal::ideal_cost_bits_fieldtype_expert_pair`,
  their four unit tests, `codec::FieldExpertCostSink`/
  `ideal_cost_bits_fieldtype_expert_experiment`, their two unit tests, the
  scratch driver) reverted in full, per the `compression-experiment`
  skill's "delete rejected candidate code"; `fieldtype::FieldState`/
  `field_bank` themselves (S2-A99) are unaffected, standalone and unwired,
  same status as `column::column_of`/`column_bank` after S2-R8
  (`fieldtype.rs` left main in #1360, ea114aa ("deslop: delete fieldtype.rs,
  a classifier no code path calls")).
  `research/progress.jsonl` it155.
- S2-R16 | REJECTED | S1-P3's own remaining scope (`src/ppm.rs`'s module
  doc, restated in S2-A57/S2-R6's own text): the third of its three named
  fallback-target candidates, "a fresh dedicated table," after S2-R6
  rejected the first (order-0's context-free global marginal) and ruled
  out the second (any of `Literal`'s other five experts, on the reasoning
  that a context-specific bank is exactly as likely to be sparse as
  whichever one is escaping). Before spending a real `Ppm`/`Method`/
  `FORMAT_VERSION` wiring slice, measured the same before-wiring ideal-cost
  pairing S2-R6/S2-A69 both used. `NibbleFallback` (`src/literal.rs`): a
  new, dedicated 16-context table keyed only by the previous byte's high
  nibble — deliberately coarser than every one of `Literal`'s six banks
  (the sparsest, the alignment expert, still has 64), so it converges on
  real local structure faster than any of them while still respecting
  *some* context, unlike order-0's total blindness.
  `Literal::ideal_cost_bits_nibble_fallback_pair` prices a literal byte
  twice from the same pre-update six-expert state — once as
  `Self::ideal_cost_bits` exactly, once with any expert whose own bank has
  never observed this symbol beyond its initial Laplace floor (`freq ==
  1`) substituting an *effective frequency* rescaled from
  `NibbleFallback`'s own estimate onto that expert's own bank total —
  updating `self` from the real frequencies exactly once (the shared-
  trajectory principle S2-A69/S2-R6 both used) and `NibbleFallback`
  unconditionally, every literal byte. Deliberately reuses `Literal::mix`'s
  exact two-pass fixed-point arithmetic rather than a hand-rolled
  probability-space recomputation the way an earlier draft of this slice
  first tried: `mix` adds its own `+1`-per-symbol fixed-point floor on top
  of every bank's already-Laplace-smoothed counts, and a separate
  floating-point reimplementation did not reproduce that second floor,
  making a "nothing is sparse, so nothing should differ from baseline"
  unit test fail by construction on a real difference of about 0.08 bits
  even with no substitution firing on the priced symbol — caught by that
  test itself before landing, not by the corpus measurement below, fixed
  by rebuilding the candidate distribution through `mix`'s own scale/`+1`-
  floor code path with only the effective-frequency source changed per
  expert, after which the same test's tolerance tightened from 1e-3 back
  to 1e-9 and passed. A whole-file `TokenSink` (`codec::
  NibbleFallbackCostSink`/`ideal_cost_bits_nibble_fallback_experiment`)
  accumulates both totals over one `lz::parse_optimal` token walk, sharing
  the identical flag/length/offset/slot costs on both sides so only the
  literal term can differ, run via an uncommitted scratch binary
  (`bench/src/bin/scratch_nibble_fallback_experiment.rs`, deleted after
  this measurement, same convention as every prior scratch driver).
  Deliberately pre-SSE, matching S2-R6's own methodology exactly (a
  separable question for a real wiring slice, not this one, per S2-A69's
  own scoping note) — `codec::ideal_cost_bits`'s own `CostSink` already
  prices literals through the SSE-calibrated `ideal_cost_bits_sse` today,
  so this measurement's absolute bits/byte run below the real shipped
  path's, the same gap S2-A69's own pre-SSE numbers had against S2-A76's
  post-SSE follow-up; only the *train/sealed accept-rule verdict* is
  claimed here, not an absolute-bpb comparison to `bench/baseline.json`.
  | Measured on `bench::baseline`'s 11 train-tier cases (`CASE_LEN`
  50,000, `CASE_SEED` 0xBA5E11E5BA5E11E5) and the two sealed-only kinds at
  `sealed_seed(CASE_SEED)`: train net **+0.034795 b/B** (5 improved, 6
  regressed) — `entropy_ladder_h1` −0.002681, `h2` −0.001457, `h6`
  −0.000639, `markov_h8_2_trap` −0.067481, `json_records` −0.002422
  improved; `entropy_ladder_h4` +0.000854, `h8` +0.080206, `base64_wrapped`
  +0.008129, `interleaved_audio16` +0.166017, `sqlite_like_records`
  +0.095198, `x86_dense_code` +0.107023 regressed. S1-P3's own named
  target, `sqlite_like_records`, moved the wrong direction again, further
  than order-0's own +0.039703 (S2-R6). Sealed: `access_log` **−0.002250**,
  `gradient_image` **−0.151653** — both improved, `gradient_image` by a
  wide margin (the same case order-0's own substitution regressed worst,
  +0.541159, S2-R6). **Rejected**: corpus policy's accept rule needs train
  improvement AND no validation regression; train net regressed, so this
  fails on the train side even though both sealed-only kinds improved — a
  different failure shape than every prior S1-P2/S1-P3/S1-P4 rejection in
  this journal, which failed on a sealed regression despite an improving
  train mean. Mechanism, traced rather than assumed: this fallback target
  does fix order-0's own specific failure (`markov_h8_2_trap` and
  `gradient_image`, S2-R6's two worst regressions, are this candidate's
  best improvements — both are cases where the global/coarse structure a
  16-bucket table can see genuinely helps over order-0's total blindness).
  But the "rescale onto this bank's own total" step needed to combine a
  differently-normalized fallback source with a sparse expert's own bank
  introduces its own bias whenever the two totals diverge, which they do
  by ordinary training, not just by substitution: the fast-rate expert's
  `FAST_INCREMENT` (32) grows its own bank total roughly 2.7x faster than
  `NibbleFallback`'s `DEFAULT_INCREMENT` (12)-driven one, so a genuinely
  never-observed symbol's rescaled "floor" drifts away from a true count
  of 1 in that expert specifically, the moment *any* other symbol has been
  observed there — confirmed directly in this slice's own unit tests (a
  50-repeat same-context fixture left every relevant bank's own total
  diverged from `NibbleFallback`'s, and a naive rescale reproduced a
  floor of 2, not 1, in the fast-rate bank alone). That drift is exactly
  the mechanism behind the regressions: `interleaved_audio16`,
  `sqlite_like_records`, and `x86_dense_code` are this project's three
  fixed-record/short-period generators, precisely the data the fast-rate
  expert is best placed to track well once trained, and precisely where a
  silently-inflated floor costs the most. Candidate code
  (`literal::NibbleFallback`, `Literal::ideal_cost_bits_nibble_fallback_pair`,
  `Literal::substituted_cost_bits`, their nine unit tests,
  `codec::NibbleFallbackCostSink`/`ideal_cost_bits_nibble_fallback_experiment`,
  the scratch driver) reverted in full, per the `compression-experiment`
  skill's "delete rejected candidate code"; `Ppm` itself (S2-A57) is
  unaffected, same basis as S2-R6. `research/progress.jsonl` it156.
  Remaining S1-P3 scope: all three of `src/ppm.rs`'s own named fallback
  candidates (order-0, another of `Literal`'s six experts, a fresh
  dedicated table) are now tried and rejected. What is left is either a
  substitution rule that does not need cross-table rescaling (so it cannot
  reintroduce this slice's own drift mechanism) or accepting that this
  lead's ceiling, absent one, sits at the same "unclear, no further named
  branch" shape S1-P2 reached after its own repeated rejections.
- S2-R17 | REJECTED | S1-P3's own remaining scope after S2-R16: a
  substitution rule that never rescales one table's estimate onto
  another's total. Revived S2-R16's own `NibbleFallback` (16 contexts
  keyed on the previous byte's high nibble) but replaced its substitution
  mechanism entirely: instead of converting `NibbleFallback`'s estimate
  into an integer "effective frequency" against the target expert's own
  bank total (S2-R16's own rounding step, diagnosed there as the drift
  source), a new `fixed_point_contribution_from_probability` plugs
  `NibbleFallback`'s own probability directly into the exact fixed-point
  unit `fixed_point_scale` already lands every real contribution in
  (`weight_fraction * probability * FIXED_POINT_SCALE`), no bank total
  of any kind entering this formula, so there is nothing for two tables'
  totals to disagree about. `Literal::ideal_cost_bits_nibble_fallback_direct_pair`
  prices a literal twice from the same pre-update state: the baseline
  side reuses `Self::mix` directly (unlike S2-R16's own first, rejected
  draft, a hand-rolled float recomputation that missed `mix`'s own
  per-symbol `+1` fixed-point floor and diverged from the true baseline
  by about 0.08 bits even with nothing substituted; this slice avoids
  that specific bug by construction, calling `mix` verbatim for one side
  of the pair); the substituted side rebuilds the identical two-pass
  `u64` scale/`+1`-floor structure, branching per `(expert, symbol)` only
  where that expert's own bank has never observed that symbol
  (`freq == 1`). Two unit tests exercise this pairing method's own
  control cases before any corpus measurement: a fresh model paired with
  a fresh, equally-uniform `NibbleFallback` must match baseline exactly
  on the very first call (both tables start in genuine agreement, so
  even though the substitution branch fires everywhere, the value it
  computes is the same number the floor already gave); a `NibbleFallback`
  trained to favor one symbol must make that symbol strictly cheaper than
  the unsubstituted floor. Both held. | Measured the same way S2-R16 did:
  `mothergod_bench::baseline`'s 11 train cases (`CASE_LEN` 50,000,
  `CASE_SEED` 0xBA5E11E5BA5E11E5) plus `access_log`/`gradient_image` at
  `sealed_seed(CASE_SEED)`, via an uncommitted scratch binary
  (`bench/src/bin/scratch_nibble_fallback_direct_experiment.rs`, deleted
  after this measurement). Train net **+0.027803 b/B** (5 improved:
  `entropy_ladder_h1` -0.002353, `h2` -0.001276, `h6` -0.000612,
  `markov_h8_2_trap` -0.053073, `json_records` -0.001710; 6 regressed:
  `entropy_ladder_h4` +0.000850, `h8` +0.057303, `base64_wrapped`
  +0.009312, `interleaved_audio16` +0.147638, `sqlite_like_records`
  +0.068857, `x86_dense_code` +0.080897). Sealed: `access_log`
  **-0.001629**, `gradient_image` **-0.155227**, both improved. **Rejected**:
  corpus policy's accept rule needs train improvement AND no validation
  regression; train net regressed, the same failure side S2-R16 fell on,
  even though the specific rounding bug S2-R16 named is provably absent
  here (the unit tests above rule it out directly, and this slice's
  formula never computes an integer frequency against a foreign total at
  all). Mechanism: the near-identical shape of this rejection to
  S2-R16's own (same 5/6 train split, same three worst regressions
  `interleaved_audio16`/`sqlite_like_records`/`x86_dense_code`, same two
  sealed-only kinds improving) despite a genuinely different substitution
  formula falsifies the hypothesis this slice was built to test: the
  drift S2-R16 diagnosed was not the real cause of those regressions, or
  at best only a minor contributor. The more likely mechanism, untested
  as its own claim: `Literal`'s six mixing weights adapt per
  weight-context assuming each expert reports its *own* honest estimate,
  including an honest Laplace floor when it has nothing to say; a
  foreign substitute in that slot, however it is computed, is a
  different number than the one the weight was calibrated against,
  and the fixed-record generators this project probes are exactly the
  data where the fast-rate expert (bank 0) most reliably earns a high
  weight once trained, making its floor entries the ones a substitute
  most disrupts. Candidate code (`literal::NibbleFallback`,
  `fixed_point_contribution_from_probability`,
  `Literal::ideal_cost_bits_nibble_fallback_direct_pair`, their seven
  unit tests, `codec::NibbleFallbackDirectCostSink`/
  `ideal_cost_bits_nibble_fallback_direct_experiment`, the scratch
  binary) reverted in full, per the `compression-experiment` skill's
  "delete rejected candidate code"; `Ppm` itself (S2-A57) is unaffected,
  same basis as S2-R6/S2-R16. `research/progress.jsonl` it157. Remaining
  S1-P3 scope: every substitution mechanism named or attempted so far
  fails on the same data regardless of its rescale arithmetic, pointing
  at the six-expert mix's own weight calibration rather than any one
  formula; what is left, if anything, is an escape signal that never
  enters a real expert's own floor at all (a separate, additive
  eighth-expert-style blend, S1-P5's own architectural shape) or
  accepting the ceiling.
- S2-A100 | ACCEPTED | Fifth slice of ROADMAP M3's third standing lead
  (S1-P3, PPM-style escape for literal contexts), S2-R17's own closing
  note: build the one untried shape, an escape signal blended as a
  genuinely additive expert rather than substituted into any of
  `Literal`'s six real experts' own banks. Hypothesis: `src/ppm.rs`'s
  `Ppm` primitive (S2-A57, accepted but unwired since), given its own
  bank space and its own adaptive mixing weight and blended into
  `Literal`'s mix as one more additive term — never touching the six
  real experts' own banks or totals — reduces ideal-cost bits/byte on
  data with genuine local structure without regressing the sealed set,
  because an additive slot's own weight can fall toward zero wherever it
  is unhelpful (the mechanism `JOURNAL` S2-A69's column expert already
  relies on), unlike a substitute that overwrites an existing,
  already-calibrated expert's own floor value (S2-R17's own diagnosed
  failure mode). New `Literal::PpmExpertState` (`src/literal.rs`): one
  `Ppm` table per bank, `PPM_EXPERT_BANKS` (16) of them, keyed by
  `PpmExpertState::bank_of` on the previous byte's high nibble alone —
  deliberately the same coarse key S2-R16/S2-R17's `NibbleFallback` used,
  reused on purpose so this slice isolates the mechanism question
  (additive vs. substitutive) from the keying question those two entries
  already answered — plus one mixing weight per `WEIGHT_CONTEXTS` key,
  same shape `ColumnExpertState` (S1-P5) uses. `Literal::mix_ppm` is
  `Self::mix7`'s own shape, but `ppm_probability` (new, private) reads a
  bank's per-symbol contribution as `0.0` when `Ppm::is_escape` is `true`
  and as the linear-space inverse of `Ppm::price_symbol`'s `-log2(p)`
  bits otherwise (`probability_from_price_bits`, the one place a caller
  outside `ppm.rs` undoes that log, since `Ppm` exposes no raw
  frequency/total pair): unlike every real expert's own bank, which
  starts Laplace-smoothed to a floor of 1, a `Ppm` bank starts every
  symbol at frequency 0, so a genuinely unobserved symbol contributes
  exactly zero mass here, never a false floor. `Literal::update_ppm_expert`
  adapts `PpmExpertState`'s own weight via the same `adapt_weight` rule
  `Self::update`'s six real weights use, restricted to this one
  component, and advances its own bank via `Ppm::observe` (Method C's own
  bookkeeping, not `crate::rescale_bank` — this bank is a `Ppm` table,
  never a plain frequency array). `Literal::ideal_cost_bits_ppm_expert_pair`
  prices a literal twice from the same pre-update six-expert state, the
  identical paired methodology S2-A69/S2-R15 both used: once as
  `Self::ideal_cost_bits` exactly (so the six real experts adapt on
  their one real trajectory regardless of this method running), once
  with `PpmExpertState` blended in via `mix_ppm`. `codec::
  ideal_cost_bits_ppm_expert_experiment` pairs this against the shared
  flag/length/offset/slot costs the same way `CostSink` does, via a new
  `PpmExpertCostSink`, run from an uncommitted scratch binary
  (`bench/src/bin/scratch_ppm_expert_experiment.rs`, deleted after this
  measurement, same convention as every prior scratch driver). 6 new unit
  tests in `literal.rs` (paired baseline matches plain `ideal_cost_bits`
  exactly; a `PpmExpertState` update touches only its own keyed bank,
  every other bank stays untouched; costs stay finite and positive over a
  mixed byte stream), 2 in `codec.rs` (zero on empty input, finite and
  positive on a real file). Deliberately pre-SSE, matching S2-A69's own
  methodology exactly (a separable question for a real wiring slice, not
  this one, per that entry's own scoping note). | Measured on
  `bench::baseline`'s 11 train-tier cases (`CASE_LEN` 50,000, `CASE_SEED`
  0xBA5E11E5BA5E11E5) and both sealed-only kinds at
  `sealed_seed(CASE_SEED)`, matching S2-R16/S2-R17's own convention: train
  net **-0.005530 b/B** (8 of 11 improved: `entropy_ladder_h1` -0.001557,
  `h2` -0.002289, `h4` -0.003062, `h6` -0.000473, `markov_h8_2_trap`
  -0.038598, `json_records` -0.003686, `interleaved_audio16` -0.007128,
  `x86_dense_code` -0.005872; 3 regressed: `entropy_ladder_h8` +0.000861,
  `base64_wrapped` +0.000031, and S1-P3's own named target
  `sqlite_like_records` +0.000944 — all roughly two orders of magnitude
  smaller than any train regression S2-R6/S2-R16/S2-R17 measured on the
  same cases). Sealed: `access_log` **-0.006145**, `gradient_image`
  **-0.176711** — both improved, `gradient_image` by the widest margin any
  S1-P3 slice has measured, the same case every rejected substitution
  mechanism also improved most when it improved at all (S2-R6's order-0
  -inapplicable there, it regressed +0.541159; S2-R16/S2-R17's
  `NibbleFallback` improved it -0.1517/-0.1552). Corpus policy's accept
  rule (train improvement AND no validation regression) passes outright,
  the first S1-P3 slice to clear it. **Accepted.** | Mechanism: a `Ppm`
  bank's frequency-0 start means it contributes nothing on data where its
  16-context key carries no real signal (`entropy_ladder_h8`'s iid noise)
  rather than a confidently wrong value the way a Laplace-smoothed or
  rescaled substitute could — the residual +0.000861 there is the
  bounded cost of one more mixing weight adapting away from an unhelpful
  signal, not a corrupted floor. More fundamentally, this slice never
  writes into any of the six real experts' own reported estimates: `Self::update`
  still calibrates their weights against their own honest numbers exactly
  as before, untouched, and `PpmExpertState`'s own weight is free to fall
  toward zero wherever it is unhelpful, the same "the mixer is free to
  downweight it where it is not useful" mechanism `JOURNAL` S2-A69's
  column expert's own entry used to explain its own worst case merely
  breaking even. That is the structural difference from S2-R6/S2-R16/
  S2-R17: S2-R17's own diagnosis named the six-expert mixer's weights as
  "tuned to expect an honest Laplace floor from a sparse expert,
  mishandling whatever a foreign substitute reports in its place
  instead" — an additive slot never puts a foreign number in another
  expert's place, so that mishandling has nothing to act on here.
  `sqlite_like_records`'s tiny regression (S1-P3's own named target,
  again moving the wrong direction, but by 0.000944 against S2-R16's
  +0.095198 and S2-R17's +0.068857 in the same case) is consistent with
  this reading: whatever residual cost an additive expert imposes on
  already-well-modeled fixed-record data is the bounded cost of adapting
  one more weight, not the unbounded cost of corrupting an existing,
  load-bearing expert's own calibration. Candidate code
  (`literal::PpmExpertState`, `literal::PPM_EXPERT_BANKS`,
  `literal::probability_from_price_bits`, `literal::ppm_probability`,
  `literal::fixed_point_contribution_from_probability`,
  `Literal::mix_ppm`/`update_ppm_expert`/`ideal_cost_bits_ppm_expert_pair`,
  their six unit tests, `codec::PpmExpertCostSink`/
  `ideal_cost_bits_ppm_expert_experiment`, their two unit tests) kept:
  this is an accepted step at the ideal-cost-pairing layer, the same
  status S2-A69's own candidate code held before its real wiring landed.
  The scratch binary that ran this measurement is not: deleted after
  recording these numbers, same as every prior scratch driver regardless
  of verdict. `src/ppm.rs`'s own module doc updated to record this
  outcome. `research/progress.jsonl` it158. Remaining S1-P3 scope: see
  the updated S1-P3 entry above (the real `Method`/`FORMAT_VERSION`
  wiring slice, an ADR, and the still-open SSE-interaction question
  S2-A76 answered for the column expert but this expert has not yet been
  asked).
- S2-R18 | REJECTED | S1-P3's own remaining scope after S2-A100: the
  still-open SSE-interaction question S2-A76 answered for S1-P5's column
  expert, applied to the additive PPM expert instead. Hypothesis:
  blending `PpmExpertState`'s bank into the mix via `Literal::mix_ppm` and
  calibrating the result through the same bittree/SSE decomposition
  `Literal::encode_sse` uses reduces ideal-cost bits/byte on
  `bench::baseline`'s train cases without regressing the sealed set, the
  same accept bar S2-A100 cleared pre-SSE. New (all reverted, see below)
  `Literal::ideal_cost_bits_ppm_expert_pair_sse`, S2-A76's own shape
  applied to the PPM expert: prices `byte` twice through the SSE-calibrated
  path — once as `Self::ideal_cost_bits_sse` exactly (so `self.sse`'s one
  real trajectory adapts identically to production regardless of this
  method running), once with `Self::mix_ppm`'s eight-expert `cum` table
  calibrated through `bittree::ideal_cost_bits_sse` against a new
  independent `Sse` field added to `PpmExpertState` — its own trajectory,
  never `self.sse`'s, so probing the with-PPM path never perturbs the
  six-expert model's real calibration state. Update order matches
  S2-A100's own pair and S2-A76's own before-wiring measurement:
  `update_ppm_expert` first (reading the six real experts' pre-update
  state), then the six-expert update inside `ideal_cost_bits_sse`.
  `codec::PpmExpertSseCostSink`/`ideal_cost_bits_ppm_expert_experiment_sse`
  mirrored `PpmExpertCostSink`'s flag/length/offset/slot pass-through,
  differing only in routing the literal price through the SSE-paired
  method. Measured through an uncommitted scratch binary
  (`bench/src/bin/scratch_ppm_expert_sse_experiment.rs`), the same
  `bench::baseline` train cases (`CASE_LEN` 50,000, `CASE_SEED`
  0xBA5E11E5BA5E11E5) and both sealed-only kinds at
  `sealed_seed(CASE_SEED)` S2-A100 itself used. | Measured: train net
  **+0.002604 b/B** (3 of 11 improved: `entropy_ladder_h1` -0.000251, `h2`
  -0.000593, `markov_h8_2_trap` -0.000467; 8 regressed: `h4` +0.000097,
  `h6` +0.000851, `h8` +0.000576, `json_records` +0.000317,
  `base64_wrapped` +0.000873, `interleaved_audio16` **+0.026353** (the
  single largest swing in either direction, roughly 30x every other
  case), `sqlite_like_records` +0.000580, `x86_dense_code` +0.000302).
  Sealed: `access_log` -0.001461, `gradient_image` -0.090821 — both still
  improved, but each shrunk to roughly a quarter to a half of S2-A100's
  own pre-SSE size (-0.006145 and -0.176711 respectively). Corpus
  policy's accept rule (train improvement AND no validation regression)
  fails outright on the train side, independent of sealed staying in the
  improving direction (the same "either side alone is sufficient to
  reject" reading `JOURNAL` S2-R7 applied). **Rejected.** | Mechanism: the
  opposite interaction from S2-A76's own finding for the column expert.
  There, SSE calibration held or grew the win, because the column
  signal's own bias is systematic and dense (every byte carries a column
  identity), the kind of regularity `bittree::sse_context`'s
  tree-position-only key can partially reconstruct even without seeing
  the column index directly (S2-A76's own reading). The PPM expert's own
  signal is the opposite shape: sparse and intermittent by construction
  (`ppm_probability` reports exactly `0.0` whenever a bank has not yet
  observed the symbol, S2-A100's own accepted mechanism for why the
  additive slot costs nothing where it has no signal). Once that
  same intermittent contribution is folded into `cum7` and pushed through
  a calibration keyed only by tree position, not by whether the PPM
  bank had anything to say this byte, the same coarse key that helped a
  dense signal now blends two very different `cum7` shapes — "PPM
  silent, cum7 close to the six-expert baseline" and "PPM active, cum7
  meaningfully shifted" — into one calibration trajectory per node,
  diluting exactly the differentiated signal the additive expert exists
  to contribute. `interleaved_audio16`'s outsized regression (2-3 orders
  of magnitude above every other train case) is consistent with this
  reading: its periodic 2-byte structure means the PPM bank's own
  on/off pattern is itself highly periodic, the worst case for a
  position-keyed calibration to average over. Not confirmed by a
  dedicated mechanism test here, same evidentiary limit S2-A76's own
  entry accepted for its own converse finding. Per the
  `compression-experiment` skill's "delete rejected candidate code":
  every added artifact reverted in full in this same PR —
  `Literal::ideal_cost_bits_ppm_expert_pair_sse`, the `sse` field added to
  `PpmExpertState`, their unit tests, `codec::PpmExpertSseCostSink`/
  `ideal_cost_bits_ppm_expert_experiment_sse` and their unit tests, and
  the scratch binary; `PpmExpertState`/`Literal::mix_ppm`/
  `ideal_cost_bits_ppm_expert_pair` (S2-A100, still accepted and unwired)
  are unaffected. `src/ppm.rs`'s own module doc updated to record this
  outcome. `research/progress.jsonl` it159. Remaining S1-P3 scope: the
  real wiring slice — a `Method`/`FORMAT_VERSION` bump and an ADR (hard
  rule 5), decode support for every earlier version, and a real-bitstream
  measurement through `mothergod::compress`/`decode` — with the
  SSE-interaction question now closed (negative: the pre-SSE pairing's
  own gain is what a real wiring slice should expect to measure, not a
  larger one).
- S2-R19 | REJECTED | S1-P3's own remaining scope after S2-R18: the real
  wiring slice itself, coding a `Candidate::Transpose`-excluded literal
  through `Literal::encode_ppm`/`decode_ppm` — `Literal::mix_ppm`'s cum
  table (six real experts plus `PpmExpertState`'s additive bank) coded
  through the plain, non-SSE-calibrated bittree decomposition
  (`bittree::encode_symbol`/`decode_symbol`), exactly the configuration
  S2-A100's own ideal-cost pairing measured and S2-R18's own closing note
  named as the untested real-wiring shape. Hypothesis: a real wiring
  slice built this way should measure roughly S2-A100's own pre-SSE
  margin (train net -0.005530 b/B), per that entry's own prediction, since
  the SSE-interaction question S2-R18 asked was independently closed
  (negative) and this configuration never adds a new SSE stage at all.
  `FORMAT_VERSION` bumped to 5 (`codec::PPM_EXPERT_MIN_VERSION`), gated the
  same way `COLUMN_EXPERT_MIN_VERSION` gates the column expert but on the
  opposite candidate set (every candidate except `Candidate::Transpose`,
  the two paths mutually exclusive); decode support added for the
  version-4 and version-3 paths unchanged; a new golden fixture pinned the
  version-5 path; an ADR drafted. | Measured two ways, both real
  `Encoder`/`Decoder` runs, no ideal-cost accounting: (1)
  `cargo run -p mothergod-bench --release --bin baseline_gate -- check`
  against the wired `encode()`/`decode()` (full LZ + literal pipeline,
  same 11 `bench/baseline.json` train cases) found one case outside
  `TOLERANCE_BITS` (0.02): `interleaved_audio16` 5.839680 -> 6.196320 b/B
  (**+0.356640**), every other case within tolerance. (2) A dedicated
  literal-only isolation (an uncommitted scratch binary,
  `bench/src/bin/scratch_ppm_real_wiring.rs`, and a scratch
  `Literal::encode_ppm_scratch` method, both reverted in full after
  measurement) compared `Literal::encode_sse` (production) against the
  exact real-wiring path over `bench::baseline`'s 11 train cases plus
  `access_log`/`gradient_image` at `sealed_seed(CASE_SEED)`, isolating the
  literal sub-stream alone from LZ parse variance: train net
  **+0.140771 b/B** (five improved, every `entropy_ladder` target,
  -0.0144 to -0.0317; six regressed, every structured generator,
  `entropy_ladder`'s iid neighbors aside — `markov_h8_2_trap` +0.197280,
  `json_records` +0.263840, `base64_wrapped` +0.336960,
  `interleaved_audio16` +0.383680, `sqlite_like_records` +0.240000,
  `x86_dense_code` +0.252480). Sealed: `access_log` **+0.317760**
  (regressed), `gradient_image` **-0.036000** (improved). Corpus policy's
  accept rule fails outright on the train side, independent of the mixed
  sealed result. **Rejected.** | Mechanism: isolated directly by adding a
  third measurement to the same scratch binary, six real experts only (no
  PPM at all) coded through the identical plain bittree decomposition —
  on a representative 50,000-byte interleaved-audio-like fixture,
  `encode_sse` (production) cost 27,377 bytes, the same six experts alone
  through plain bittree cost 36,943 bytes (+34.9%), and six experts plus
  PPM through plain bittree cost 36,825 bytes — PPM's own marginal
  contribution is small and genuinely net-positive (36,825 < 36,943,
  consistent with S2-A100's own accepted mechanism), but it is dwarfed by
  the cost of losing `encode_sse`'s SSE calibration on the six real
  experts themselves, unrelated to PPM. S2-A100's own "pre-SSE margin"
  prediction was never comparable to a real coding path in the first
  place: its `baseline_bits` side was `Self::ideal_cost_bits`, a direct
  256-way division with no bittree decomposition and no quantization at
  all — a theoretical accounting mode this format's decoder never
  actually drives for a 256-symbol literal (`FORMAT_VERSION` 2 coded
  literals that way and was retired at ADR-0050, specifically because
  bittree+SSE beat it). Every version 3 and later literal byte is coded
  through bittree's binary decomposition, calibrated by SSE; skipping SSE
  is the only real coding path this project can build without a new
  primitive, and the isolation above shows that path's own quantization
  and lost-calibration cost swamps a sparse additive expert's gain on
  precisely the structured data (`markov_h8_2_trap`, `json_records`,
  `interleaved_audio16`, `sqlite_like_records`, `x86_dense_code`,
  `access_log`) this whole lead line (S1-P1 through S1-P5) exists to
  help; only genuinely iid data (`entropy_ladder`, where SSE has little
  to calibrate and losing it costs little) and one sealed-only outlier
  (`gradient_image`) improved. Every candidate artifact this slice added
  (`Literal::encode_ppm`/`decode_ppm`, `Ppm::try_new`/
  `PpmExpertState::try_new`, `codec::PPM_EXPERT_MIN_VERSION` and its
  `EncodeSink`/`VecSink`/`StreamingSink` dispatch, the `FORMAT_VERSION`
  bump and every doc/spec/fixture that restated it, the diagnostic
  scratch binary and scratch method) reverted in full, per the
  `compression-experiment` skill's rejected-candidate rule;
  `PpmExpertState`/`Literal::mix_ppm`/`update_ppm_expert`/
  `ideal_cost_bits_ppm_expert_pair` (S2-A100, still accepted and unwired)
  are unaffected. `research/progress.jsonl` it160. Remaining S1-P3 scope:
  none named — see the updated S1-P3 lead entry above.
- S2-R20 | REJECTED | First slice of ROADMAP M3's eighth standing lead
  (S1-P8, GLN-style predictors / more experts, gated "only after SSE"):
  deliberately not a from-scratch GLN gating architecture (this lead's
  own prior scoping note, near S2-A99, declined that under a single
  session's time budget, "real risk of the half-understood failure this
  lead's own selection criteria warn against"); instead, the one untried
  signal this project's own additive-expert recipe (S1-P5's column
  expert, S1-P3's PPM expert) had not yet tried: LZMA's own "matched
  literal" byte (LZMA SDK/xz format docs, Igor Pavlov), the byte at the
  current rep0 distance back from the position being coded, generalized
  here as a plain additive context expert instead of LZMA's own bit-tree
  special coding mode. Hypothesis: blending a Laplace-smoothed frequency
  bank keyed by this matched byte into `Literal`'s mix as a ninth,
  genuinely additive term (never substituted into any of the six real
  experts' own banks, the same "own bank space, own adaptive weight"
  shape S2-A69/S2-A100 both used) reduces ideal-cost bits/byte on
  record-structured, LZ-repeat-heavy data (`sqlite_like_records`,
  `json_records`, `access_log`, `x86_dense_code`, S1-P2/S1-P3's own named
  targets) by capturing systematic small differences between a record's
  field and the corresponding field the most recent repeat pointed at,
  without regressing the sealed set. New `lz::match_byte_at(data,
  position, distance)`: the byte `distance` positions back from
  `position`, `0` only when not enough history exists yet (`position ==
  0`, since `RepCache::initial`'s smallest distance is `1`). New
  `literal::MatchByteExpertState` (`MATCH_BYTE_EXPERT_BANKS` = 256, one
  bank per possible matched-byte value, `MatchByteExpertState::bank_of`
  trivial): same plain freq/total/weight shape as `ColumnExpertState`,
  unlike `PpmExpertState`'s zero-floor `Ppm` table, since the matched
  byte is always defined past position 0 (no "silent" case to model).
  `Literal::mix_matchbyte`/`update_matchbyte_expert`/
  `ideal_cost_bits_matchbyte_expert_pair` reuse the exact shared helpers
  `mix7`/`mix_ppm` already factored out (`weights6_and_sum`, `scale6`,
  `six_expert_mixed`, `adapt_seventh_weight`; `six_expert_mixed` left
  main in #1415, `adapt_seventh_weight` in #1713), the same paired
  before-wiring methodology S2-A69/S2-A100 both used (baseline via
  `Self::ideal_cost_bits` exactly, candidate via the ninth-expert blend).
  Unlike every prior additive expert, this one's own bank cannot be
  derived from `Context` alone (it needs the data buffer and the current
  rep-cache state, both outside `Context`), so `codec::
  MatchByteExpertCostSink` tracks its own `RepCache` across `walk_tokens`:
  `offset` folds a fresh `Token::Match`'s distance in via
  `RepCache::push_front`, `slot` folds a `Token::Rep`'s reused slot in via
  `RepCache::promote`, the identical update rule `replay`/`decode`'s own
  rep-cache bookkeeping use, never a second, independently-derived copy.
  12 new unit tests (3 for `match_byte_at`'s own boundary/correctness in
  `lz.rs`; 4 for the expert pair's own baseline-matches-plain/bank-
  isolation/finite-positive/mix-accumulation claims in `literal.rs`,
  mirroring `S2-A100`'s own PPM-expert suite; 7 for `MatchByteExpertCostSink`'s
  own per-`TokenSink`-method cost pass-through and rep-cache bookkeeping in
  `codec.rs`, including one that recomputes the expected bank from
  `offset`-set state and compares emitted cost against the same pairing
  method called directly, since this type's own fields are private the
  same way `PpmExpertState`'s are). Measured on `bench::baseline`'s 11
  train-tier cases (`CASE_LEN` 50,000, `CASE_SEED` 0xBA5E11E5BA5E11E5) and
  both sealed-only kinds at `sealed_seed(CASE_SEED)`, matching S2-A100's
  own convention, via an uncommitted scratch binary
  (`bench/src/bin/scratch_matchbyte_expert_experiment.rs`, deleted after
  this measurement). | Train net **-0.007642 b/B** (7 of 11 improved:
  `entropy_ladder_h1` -0.000772, `h2` -0.001023, `markov_h8_2_trap`
  -0.006532, `json_records` -0.016810, `base64_wrapped` -0.005311,
  `interleaved_audio16` -0.014384, `sqlite_like_records` **-0.046757**,
  the single largest train move any S1-P2/S1-P3/S1-P8 additive-expert
  slice has measured on this project's own named sqlite/json/jsonl
  residue target; 4 regressed, all roughly one to two orders of magnitude
  smaller: `entropy_ladder_h4` +0.000128, `h6` +0.002246, `h8` +0.001373,
  `x86_dense_code` +0.003781). Sealed: `access_log` **-0.003024**
  (improved), `gradient_image` **+0.003002** (regressed). **Rejected**:
  corpus policy's accept rule needs train improvement AND no validation
  regression; `gradient_image`'s real, if small, regression fails that
  rule outright regardless of the strongest train net any additive-expert
  slice in this lead line has measured, the same "either side alone is
  sufficient to reject" reading S2-R7/S2-R18 both applied. Mechanism, not
  confirmed by a dedicated test here (same evidentiary limit S2-A76's own
  entry accepted for its converse finding): `gradient_image` is a smooth
  sine-plus-gaussian-noise surface (`bench::gradient_image`'s own module
  doc), not a record-repeated format, so whatever short matches/reps its
  optimal parse does find are largely incidental byte coincidences on a
  noisy continuous signal rather than the genuine structural repeats this
  expert's hypothesis targets; keying a bank on an incidental match's
  "predicted" byte blends real signal (where a rep-cache distance really
  is meaningful) with near-noise (where it is not) into one 256-way table,
  costing a small but real, not-fully-suppressed mixing tax, the same
  "the mixer downweights, but not fully" shape S2-A69/S2-R15 both
  documented for their own additive experts' own worst cases. Candidate
  code (`lz::match_byte_at`, its three unit tests, `literal::
  MatchByteExpertState`/`MATCH_BYTE_EXPERT_BANKS`, `Literal::
  mix_matchbyte`/`update_matchbyte_expert`/
  `ideal_cost_bits_matchbyte_expert_pair`, their four unit tests, `codec::
  MatchByteExpertCostSink`/`ideal_cost_bits_matchbyte_expert_experiment`,
  their seven unit tests, the scratch binary) reverted in full, per the
  `compression-experiment` skill's "delete rejected candidate code"; this
  slice never touched `PpmExpertState`/`ColumnExpertState`/`Ppm` or
  anything else already on `main`. `research/progress.jsonl` it161.
  Remaining S1-P8 scope: LZMA's own matched-literal signal, tried via this
  project's proven additive-expert recipe, does not clear the accept bar
  on this corpus; what is left is either a genuinely different "more
  experts" signal or the from-scratch GLN gating architecture this
  lead's own name still names and this slice deliberately avoided.
- S2-R21 | REJECTED | S1-P3's own remaining scope after S2-R18/S2-A100:
  give SSE calibration the "is this expert active" axis a single
  tree-position-only key cannot express, since S2-R18's rejection traced
  its own regression to exactly that missing axis, S2-L1 itself naming
  this as this lead's own remaining scope. Hypothesis: two fully
  independent `Sse` tables, selected per byte by whether `PpmExpertState`'s
  selected bank has observed anything yet (`Ppm::distinct() > 0`, known to
  encoder and decoder alike before either has to guess the coming byte,
  since it depends only on prior bytes, never on the outcome being coded)
  — a "warm" table for an active bank, a "cold" table for a bank
  guaranteed to contribute zero PPM mass to `cum7` — lets the additive PPM
  expert's pre-SSE win (S2-A100) survive calibration, since the coarse key
  S2-R18 used never got to see this distinction at all. New
  `Literal::ideal_cost_bits_ppm_expert_pair_active_sse`/
  `PpmExpertSseState` (`warm`/`cold`, two independent `Sse` tables) and
  `codec::PpmExpertActiveSseCostSink`/
  `ideal_cost_bits_ppm_expert_active_sse_experiment` mirrored S2-R18's own
  shapes, differing only in routing `cum7` through whichever table
  `bank_is_warm` selects instead of one shared table. Measured the same
  way S2-R18 did: `bench::baseline`'s 11 train cases (`CASE_LEN` 50,000,
  `CASE_SEED` 0xBA5E11E5BA5E11E5) and both sealed-only kinds at
  `sealed_seed(CASE_SEED)`, via an uncommitted scratch binary
  (`bench/src/bin/scratch_ppm_active_sse_experiment.rs`, deleted after this
  measurement). | Train net **+0.002608 b/B** (3 of 11 improved:
  `entropy_ladder_h1` -0.000249, `h2` -0.000593, `markov_h8_2_trap`
  -0.000385; 8 regressed: `h4` +0.000116, `h6` +0.000912, `h8` +0.000572,
  `json_records` +0.000322, `base64_wrapped` +0.000849,
  `interleaved_audio16` +0.026322, `sqlite_like_records` +0.000540,
  `x86_dense_code` +0.000279). Sealed: `access_log` -0.001477,
  `gradient_image` -0.090913 — both still improved. Every one of these
  numbers matches S2-R18's own to within measurement noise
  (`interleaved_audio16` +0.026322 here vs +0.026353 there, train net
  +0.002608 vs +0.002604): this design's own accept/reject verdict is
  identical to S2-R18's. **Rejected**, on the same train-side failure of
  corpus policy's accept rule. Mechanism: `Ppm::distinct`
  (`src/ppm.rs:185`) has exactly one write site in the whole crate,
  `self.distinct += 1` inside `observe` (`src/ppm.rs:228`), guarded by `if
  self.freq[symbol] == 0` (`src/ppm.rs:227`); grepped every
  `self.distinct` occurrence and every `Ppm::new`/`PpmExpertState`
  construction site (`Literal::new` builds `PpmExpertState`'s table array
  once and never reassigns it) and found no decrement or reset path
  anywhere. `distinct` is therefore monotonically non-decreasing by the
  plain absence of a decrement statement, unconditionally, whether or not
  `Ppm::observe`'s rescale step (`crate::rescale_bank`, `(f + 1) >> 1`)
  ever lets a frequency decay back to zero — that floor-preserving
  rescale guards a different property: without it, a frequency that
  decayed back to exactly zero would re-fire the `freq[symbol] == 0`
  guard, double-incrementing `distinct` for a symbol already counted
  once, which would make `distinct` an inaccurate count, not a
  non-monotonic one. Either way, once a bank has observed one symbol,
  `bank_is_warm` is `true` for that bank forever after: `PpmExpertState`
  has only `PPM_EXPERT_BANKS` (16) banks, keyed on the previous byte's
  high nibble alone, so on any real byte stream all 16 warm up within
  roughly the first few dozen bytes and then stay warm for the rest of
  the file: `cold` prices a vanishingly short prefix and is never touched
  again, while `warm` carries essentially the entire stream — structurally
  almost the same single table S2-R18 used, not two calibration paths
  separated on the axis this slice intended. The per-byte distinction
  S2-R18's own postmortem named ("PPM active" vs "PPM silent" for the
  *specific symbol* actually being coded, since `ppm_probability` is
  `0.0` per-symbol, not per-bank) is not the same thing as "this bank has
  ever observed anything at all," and the latter is the only version of
  "active" a decoder can know before the symbol is decoded — the true
  per-symbol signal S2-R18 diagnosed is fundamentally unavailable to gate
  an SSE context on, since knowing it requires already knowing the
  answer. Every candidate artifact this slice added
  (`Literal::ideal_cost_bits_ppm_expert_pair_active_sse`,
  `PpmExpertSseState`, their unit tests, `codec::PpmExpertActiveSseCostSink`/
  `ideal_cost_bits_ppm_expert_active_sse_experiment` and their unit tests,
  the scratch binary) reverted in full, per the `compression-experiment`
  skill; `PpmExpertState`/`Literal::mix_ppm`/`update_ppm_expert`/
  `ideal_cost_bits_ppm_expert_pair` (S2-A100) and S2-R19's already-closed
  real-wiring rejection are unaffected. `research/progress.jsonl` it162.
  Remaining S1-P3 scope: S2-L1's own "active axis" fix does not close this
  lead as posed, because a decoder-visible activity signal is necessarily
  bank-level and near-permanent, not the per-symbol signal that actually
  varies; closing this lead needs either a bank scheme with enough
  contexts that "warm" stays meaningfully rare (untried, and in tension
  with S2-R16/S2-R17's own finding that a coarse key is what let the
  additive shape work at all) or a coding mechanism S1-P3 has not yet
  named.
- S2-R22 | REJECTED | S1-P3's own remaining scope after S2-R21: "a coding
  mechanism S1-P3 has not yet named," answered by widening the literal
  mixer's one SSE table with a second, independent context axis instead
  of another PPM-expert calibration variant — the same LZMA "matched
  literal" signal S1-P8's S2-R20 already tried as a ninth additive mixer
  expert (rejected there on an identical sealed failure), tried here as a
  calibration axis instead of a mixing one. Hypothesis: keying
  [`crate::sse::Sse`] by whether the current literal's bit-tree prefix
  (the bits of this byte already decided) agrees so far with the
  corresponding prefix of `lz::match_byte_at`'s own report (the byte at
  the most recent match/rep distance back from this position, LZMA
  SDK/xz format docs, Igor Pavlov's own matched-literal coding mode,
  generalized here for this crate's bit-tree instead of LZMA's own
  dedicated coding mode) reduces ideal-cost bits/byte on record-repeat
  data (`sqlite_like_records`/`json_records`, S1-P2/S1-P3/S1-P8's own
  named residue targets) without regressing the sealed set. New
  `bittree::MATCH_STATES` (3: no match byte yet, prefix agrees so far,
  prefix has diverged) and `bittree::sse_context_matchbyte(depth, prefix,
  match_byte: Option<u8>)`, `sse_context(depth, prefix) * MATCH_STATES +
  match_state(...)`, landing in a new `SSE_CONTEXTS_MATCHBYTE` (765) space
  three times [`bittree::SSE_CONTEXTS`]'s own 255. `match_state` is a pure
  function of already-decided bits and a byte both encoder and decoder
  know before the symbol is coded, so no future information leaks into
  the context. `walk_sse` (the shared skeleton behind
  `encode_symbol_sse`/`decode_symbol_sse`/`ideal_cost_bits_sse`) was
  factored into a new `walk_sse_keyed(cum, sse, context_of, code_bit)`
  taking the context function as a parameter, behavior-preserving for
  every existing caller (`walk_sse` now just calls it with plain
  `sse_context`; every pre-existing SSE round-trip/cost test still
  passes unchanged); `walk_sse_matchbyte`/`ideal_cost_bits_sse_matchbyte`
  reuse the same skeleton keyed on `sse_context_matchbyte` instead. New
  `Literal::ideal_cost_bits_sse_matchbyte_pair(context, byte, match_byte,
  candidate_sse: &mut Sse)` prices `byte` twice from the same pre-update
  six-expert `cum` — once through the shipped `self.sse` exactly as
  `Self::ideal_cost_bits_sse` does, once through a caller-owned
  `candidate_sse` sized `SSE_CONTEXTS_MATCHBYTE` — then calls `self.update`
  once, the same shared-trajectory shape S2-A69/S2-A100/S2-R20 all used.
  Unlike every additive-expert slice in this lead line, both sides of this
  pair already run through the real SSE decomposition from the start
  (`bittree::ideal_cost_bits_sse`/`ideal_cost_bits_sse_matchbyte`, the
  identical walk `encode_sse`/`decode_sse` drive), so this slice cannot
  hit `JOURNAL` S2-L1's pre-SSE blind spot the way a new mixer expert's
  own "before wiring" measurement can: there is no separate pre-SSE
  number here to be misled by. `codec::SseMatchbyteCostSink` tracks its
  own `lz::RepCache`/position across `walk_tokens`, the identical shape
  S2-R20's `MatchByteExpertCostSink` used for the same underlying signal.
  21 new unit tests: 8 in `bittree.rs` (`match_state`'s three states,
  `sse_context_matchbyte`'s range/separation/count, a fresh-table
  cost-equivalence check, a round-trip through the real coder), 3 in
  `lz.rs` (`match_byte_at`'s own boundary/correctness), 3 in `literal.rs`
  (baseline-matches-plain, finite-positive, candidate independence), and
  7 in `codec.rs` (each `TokenSink` method's cost/bookkeeping, the
  paired-cost end-to-end check). Measured via an uncommitted scratch
  binary (`bench/src/bin/scratch_sse_matchbyte_experiment.rs`, deleted
  after this measurement) over `bench::baseline`'s 11 train-tier cases
  (`CASE_LEN` 50,000, `CASE_SEED` 0xBA5E11E5BA5E11E5) and both sealed-only
  kinds at `sealed_seed(CASE_SEED)`, matching S2-A100/S2-R20's own
  convention. | Train net **-0.001863 b/B** (sum; 3 of 11 improved:
  `sqlite_like_records` **-0.021786** (S1-P3's own named target, the
  largest single move), `json_records` -0.002850, `entropy_ladder_h1`
  -0.000421; 8 regressed: `entropy_ladder_h2` +0.000125, `h4` +0.000292,
  `h6` +0.000394, `h8` +0.000646, `base64_wrapped` +0.000287,
  `markov_h8_2_trap` +0.004958, `x86_dense_code` +0.007659,
  `interleaved_audio16` +0.008832). Sealed: `access_log` **-0.000551**
  (improved), `gradient_image` **+0.011629** (regressed, larger than
  S2-R20's own deciding regression there of +0.003002). **Rejected**:
  corpus policy's accept rule needs train improvement AND no validation
  regression; `gradient_image`'s real, if small, sealed regression fails
  that rule outright regardless of the improving net train mean, the same
  "either side alone is sufficient to reject" reading S2-R7/S2-R18/S2-R20
  all applied. Mechanism: `sqlite_like_records`/`json_records` improving
  confirms the underlying agreement-with-the-matched-byte signal is real
  on record-repeat data, matching S2-R20's own finding for the identical
  byte under a mixing mechanism instead of a calibration one. But tripling
  the SSE context count (255 to 765) triples how many bins must
  individually warm up before calibration earns its keep — an `S1-L4`
  richness/data tax paid again at a finer grain than S2-A60's own
  `entropy_ladder_h6` regression already showed for the plain SSE wiring,
  which is why every entropy-ladder point past `h1` and `markov_h8_2_trap`
  regressed here too. `gradient_image` pays the tax worst because its
  short matches/reps are largely incidental byte coincidences on a smooth
  noisy surface rather than genuine structural repeats (S2-R20's own
  reading for the same signal): keying either a mixing weight or, here, a
  calibration context on an incidental match's "predicted" byte blends
  real signal with near-noise, and this project's own held-out validation
  case is exactly where that noise shows up. That the identical sealed
  case sinks this signal under two structurally different mechanisms
  (S2-R20's additive mixer weight, this slice's calibration context) is
  evidence the matched-byte signal itself, not the specific mechanism
  chosen to exploit it, is what is ill-suited to `gradient_image`'s
  structure — a caution for any future S1-P3/S1-P8 slice that reaches for
  this same byte again. Candidate code (`bittree::MATCH_STATES`/
  `SSE_CONTEXTS_MATCHBYTE`/`match_state`/`sse_context_matchbyte`/
  `walk_sse_matchbyte`/`ideal_cost_bits_sse_matchbyte` and their unit
  tests, `lz::match_byte_at` and its three unit tests,
  `Literal::ideal_cost_bits_sse_matchbyte_pair` and its three unit tests,
  `codec::SseMatchbyteCostSink`/`ideal_cost_bits_sse_matchbyte_experiment`
  and their eight unit tests, the scratch binary) was deleted in the PR
  that closes issue #756, per the `compression-experiment` skill's actual
  rule (a rejected candidate leaves whole, meaning departs; #752 misread
  "leaves" as "stays" and shipped it instead), except `walk_sse`'s own
  behavior-preserving extraction into `walk_sse_keyed`, which is
  infrastructure, not candidate-specific: bit-for-bit identical to
  `walk_sse`'s pre-slice body, every pre-existing SSE test still exercises
  it unchanged, and stays.
  `research/progress.jsonl` it163. Remaining S1-P3 scope: every named
  branch from S2-R6 through this entry has now failed at real-SSE-coding
  granularity (substitution, additive-mixing, and now calibration-context
  mechanisms alike, on both a coarse and a widened key); S1-P3 reaches the
  same "unclear, no further named branch" state S1-P2 reached. What
  remains, if anything, is a signal this lead has not yet tried at all
  (not another angle on the matched byte specifically, per this slice's
  own closing finding) or accepting this lead's ceiling absent one.
- S2-R23 | REJECTED | S1-P8's own remaining scope after S2-R20: "either a
  genuinely different 'more experts' signal or the from-scratch GLN gating
  architecture." A genuinely different signal, not another angle on LZMA's
  matched-literal byte S2-R20 and S1-P3's S2-R22 both already tried and
  rejected on the identical failure (real signal on record-repeat data,
  regression on `gradient_image`) under two different mechanisms (an
  additive mixer weight, an SSE calibration axis) — this slice deliberately
  never reads `lz::RepCache`, a `Token::Match`/`Token::Rep`, or any LZ parse
  decision. Instead, the kind lpaq/zpaq/cmix call a "match model": a
  from-scratch hash table over the reconstructed byte stream (causal, only
  ever consulting `data[..position]`), independent of `crate::lz`'s own
  parse, blended into `Literal`'s mix through this project's proven
  additive-expert recipe (own bank space, own adaptive weight, S1-P5's
  column expert and S1-P3's PPM expert). Hypothesis: since both S2-R20 and
  S2-R22 diagnosed the identical failure mode — an *unconditional*
  correlation signal blending real repeat-structure with `gradient_image`'s
  "largely incidental byte coincidences" — gating this expert's own mixing
  weight on the confirmed length of its own match (long confirmed match:
  high trust; short or freshly-guessed: none) should let it win on
  record-repeat data without paying `gradient_image`'s tax, since an
  incidental 4-byte hash hit should mostly land in the low-confidence
  "fresh, unconfirmed" bucket and get down-weighted independently of
  genuine long matches elsewhere. New `src/match_model.rs`: `MatchModel`
  (a `Vec<u32>` hash table over the last `CONTEXT_LEN` (4) bytes, FNV-1a,
  `TABLE_BITS` (16) slots; `ptr`/`len` tracking an active candidate's own
  position and confirmed run length; `indexed_up_to` folding not-yet-seen
  `data` positions into the table lazily, so `predict` alone — not an
  interleaved `observe` call — backfills whatever an LZ copy token's own
  bytes would otherwise skip, since this model's history is the whole
  reconstructed stream, not just the literal sub-stream, the same
  convention `crate::literal::Context`'s `prev1`/`prev2` already use).
  `predict(data, position)` returns `Option<(u8, u32)>` (predicted byte,
  confirmed length), `None` when no candidate context has ever recurred —
  silent exactly where it has nothing to say, the same "never a false
  floor" shape `PpmExpertState`'s zero-frequency case already established.
  New `literal::MatchModelExpertState` (the engine plus one weight per
  (`WEIGHT_CONTEXTS`, `match_len_bucket`) pair, `MATCH_LEN_BUCKETS` = 6:
  no candidate, fresh/unconfirmed, then four widening length bands) and
  `Literal::mix_matchmodel`/`update_matchmodel_expert`/
  `ideal_cost_bits_matchmodel_expert_pair`, the same paired
  before-wiring methodology S2-A69/S2-A100/S2-R20 all used — unlike every
  other expert in this lead line, this one's own prediction cannot be
  derived from `Context` alone (it needs the raw byte buffer and current
  position), so `codec::MatchModelCostSink` owns `data` directly and calls
  `MatchModelExpertState::predict` from its own `literal` method, the same
  shape S2-R20's `MatchByteExpertCostSink` needed for the LZ-derived
  signal. A first, uncollision-verified version of `MatchModel::predict`
  trusted any hash-table hit outright and measured a severe train-side
  regression driven almost entirely by `entropy_ladder_h8` (**+0.105221
  b/B**) and `interleaved_audio16` (+0.068347): `TABLE_SIZE` (65,536 slots)
  is far smaller than the number of distinct 4-byte contexts a 50,000-byte
  case can produce, so most hash hits on low-structure data are collisions,
  not genuine repeats, and every one was coded as a confident "fresh"
  guess until the mixer's own weight learned otherwise — not the
  hypothesis under test, a hash-table implementation bug. Fixed by
  comparing the actual `CONTEXT_LEN` context bytes before trusting a stored
  position (`predict`'s own doc), rejecting a collision structurally
  instead of waiting for the mixer to learn around it; the collision fix
  is evidenced only by the aggregate before/after numbers above, not a
  dedicated test isolating the context-byte comparison. Only the
  collision-verified version is this entry's recorded measurement; the
  naive numbers above are cited as mechanism evidence for why the check was
  necessary, not as a second accept/reject basis. 9 new unit tests in
  `match_model.rs` (causality — a context never predicts from a position
  not yet reached; a fresh model backfills a copy-token-sized gap from one
  `predict` call alone; match length grows on consecutive hits and resets
  on a miss), 5 in `literal.rs`
  (paired baseline matches plain `ideal_cost_bits` exactly; the "silent"
  case contributes zero mass to every symbol, not just the predicted one;
  a found candidate adds a spike at exactly its own symbol; length-bucket
  separation; finite-positive costs), 7 in `codec.rs` (each `TokenSink`
  method's cost pass-through, the paired-cost end-to-end check). Measured
  on `bench::baseline`'s 11 train-tier cases (`CASE_LEN` 50,000,
  `CASE_SEED` 0xBA5E11E5BA5E11E5) and both sealed-only kinds at
  `sealed_seed(CASE_SEED)`, matching S2-A100/S2-R20/S2-R22's own
  convention, via an uncommitted scratch binary
  (`bench/src/bin/scratch_matchmodel_expert_experiment.rs`, deleted after
  this measurement). | Train net **-0.001661 b/B** (mean over 11 cases;
  3 improved — `json_records` **-0.022140**, `base64_wrapped` -0.010033,
  `entropy_ladder_h1` -0.000446 — 8 regressed, all one to three orders of
  magnitude smaller: `x86_dense_code` +0.006163, `markov_h8_2_trap`
  +0.004687, `sqlite_like_records` +0.002278 — S1-P2/S1-P3/S1-P8's own
  named residue target, moving the wrong direction, unlike S2-R20's own
  big win there (-0.046757) — `entropy_ladder_h4` +0.000456, `h2`
  +0.000384, `h6` +0.000211, `interleaved_audio16` +0.000167, `h8`
  +0.000005). Sealed: `access_log` **-0.004661** (improved), `gradient_image`
  **+0.000245** (regressed) — reproduced identically on a second run
  (deterministic ideal-cost accounting, no run-to-run noise), roughly
  12x smaller than S2-R20's own deciding regression there (+0.003002) and
  47x smaller than S2-R22's (+0.011629). **Rejected**: corpus policy's
  accept rule needs train improvement AND no validation regression;
  `gradient_image`'s regression, however small, fails that rule outright
  under the same binary reading S2-R4's own entry established ("the
  corpus policy's accept rule draws no tolerance line for the sealed set
  the way `TOLERANCE_BITS` does for the CI gate") and S2-R7/S2-R18/S2-R20/
  S2-R22 all applied since. Mechanism: length-gating plus collision
  verification together validate the hypothesis *directionally* —
  `entropy_ladder_h8`'s tax collapsed from the naive version's +0.105221 to
  +0.000005, `interleaved_audio16`'s from +0.068347 to +0.000167, and the
  sealed regression shrank an order of magnitude below both prior
  matched-literal attempts — but do not clear a zero-tolerance bar.
  `gradient_image`'s residual regression is real even with every hash
  collision structurally ruled out: its smooth sine-plus-gaussian-noise
  surface (`bench::gradient_image`'s own module doc) still contains
  genuine, byte-exact 4-byte coincidences often enough that some fraction
  extend a byte or two by chance before failing, landing in a
  low-but-nonzero-confidence bucket and costing a small, not-fully-
  suppressed mixing tax — a third, structurally independent mechanism
  (after S2-R20's mixing weight and S2-R22's SSE axis) confirming the same
  reading both of those entries reached: on this data, the matched-byte
  signal's own noise, not the mechanism chosen to exploit it, is what
  `gradient_image` cannot afford, and gating on confirmed length narrows
  that cost without erasing it. `sqlite_like_records` failing to improve,
  unlike S2-R20's large win there, suggests this expert's own gating also
  suppresses some genuine record-repeat signal LZMA's own rep0-derived
  byte captures more directly; `json_records`/`base64_wrapped` improving
  substantially is evidence the underlying hash-match signal is real on at
  least some record-repeat classes. Candidate code (`src/match_model.rs`
  in full, its 9 unit tests; `literal::MATCH_LEN_BUCKETS`/
  `match_len_bucket`/`MatchModelExpertState`/`Literal::mix_matchmodel`/
  `update_matchmodel_expert`/`ideal_cost_bits_matchmodel_expert_pair` and
  their 5 unit tests; `codec::MatchModelCostSink`/
  `ideal_cost_bits_matchmodel_expert_experiment` and their 7 unit tests;
  `lib.rs`'s `pub mod match_model;`; the scratch binary) reverted in full,
  per the `compression-experiment` skill's "delete rejected candidate
  code" and PR #752/bc86904's own corrected precedent (a rejected
  candidate leaves whole, meaning departs). `research/progress.jsonl`
  it164. Remaining S1-P8 scope: see the updated S1-P8 lead entry above.
- S2-R24 | REJECTED | S1-P8's own remaining scope after S2-R23: the first
  untried option its own closing note named — hard-suppress a fresh,
  unconfirmed match-model guess (`match_len_bucket` `0`, confirmed length
  `0`) at the mixing site itself, so it contributes exactly as much as no
  candidate at all (nothing), instead of letting a learned weight decide
  its trust the way S2-R23's own version did. Hypothesis: since S2-R20,
  S2-R22, and S2-R23 each diagnosed the identical failure — a real
  record-repeat signal on train data, undone by a small but real
  `gradient_image` regression the mixer's own learned weight never fully
  suppressed — an unconditional, weight-independent gate on the one bucket
  every prior slice left the mixer to learn around (a just-found,
  never-yet-confirmed candidate) should eliminate that regression
  outright rather than merely shrink it. Reused S2-R23's own
  `src/match_model.rs` verbatim (the underlying hash-table engine is not
  this slice's own hypothesis and needed no change); changed only
  `literal.rs`'s gating: `MATCH_LEN_BUCKETS` dropped from 6
  to 5 by merging `match_len_bucket`'s `None` and `Some((_, 0))` cases into
  one shared bucket `0` (previously separate, buckets 0 and 1), and both
  `Literal::mix_matchmodel`/`Literal::update_matchmodel_expert` now compute
  an effective predicted-symbol that is forced to `None` whenever
  `match_len_bucket` is `0`, regardless of what byte the engine actually
  guessed — so no spike is ever added and no weight ever adapts toward a
  fresh guess's correctness. Critically, `state.engine.observe(predicted,
  byte)` still receives the *real*, ungated `predicted` value: the
  underlying `MatchModel`'s own `ptr`/`len` bookkeeping continues
  regardless of the mixer's gate, so a fresh guess that happens to be
  right can still grow into a confirmed candidate (`match_len_bucket` ≥ 1)
  by the *next* position, the same causal continuity S2-R23's engine
  already required — only the mixing signal, not the engine's own state
  machine, is gated. Measured on `bench::baseline`'s 11 train-tier cases
  (`CASE_LEN` 50,000, `CASE_SEED` 0xBA5E11E5BA5E11E5) and both sealed-only
  kinds at `sealed_seed(CASE_SEED)`, matching S2-R20/S2-R23's own
  convention, via an uncommitted scratch binary
  (`bench/src/bin/scratch_matchmodel_gated_experiment.rs`, deleted after
  this measurement). | Train: 7 of 11 regressed (`x86_dense_code`
  **+0.004056**, a large regression under every prior mechanism (S2-R20
  +0.003781, S2-R22 +0.007659, S2-R23 +0.006163) and by far the largest
  single move in this measurement, though smaller than S2-R22's and
  S2-R23's own regressions there; `markov_h8_2_trap` +0.000844;
  `entropy_ladder_h1` +0.000243, `h2` +0.000204, `h4` +0.000099;
  `interleaved_audio16` +0.000001; `sqlite_like_records`, this lead line's
  own named residue target, +0.000006, near-neutral, an improvement over
  S2-R23's own +0.002278 regression there but still not a win); 4 improved
  (`json_records` -0.003526, down from S2-R23's -0.022140 — most of that
  slice's own largest win came from fresh guesses this slice now silences;
  `base64_wrapped` -0.000796, down from -0.010033; `entropy_ladder_h8`
  -0.000004; `h6` -0.000000, both negligible). Train net delta_bpb (mean
  over 11 cases): **+0.000102** (regressed). Sealed: `access_log`
  -0.000581 (improved); `gradient_image` **+0.000000151** (nominally
  regressed, but roughly three orders of magnitude below S2-R23's own
  +0.000245 and within this measurement's own floating-point noise floor —
  reproduced
  identically on a second run). **Rejected**: corpus policy's accept rule
  needs train improvement AND no validation regression; this slice's train
  net is itself a regression, failing the rule on the opposite side of the
  ledger from S2-R20/S2-R22/S2-R23 (each of which improved train and
  regressed sealed). Mechanism: the hypothesis's `gradient_image` half is
  confirmed directly — hard-suppressing bucket `0` removes essentially all
  of the incidental-coincidence tax that smooth, noisy surface was paying
  every prior slice under three different mechanisms (S2-R20's
  unconditional weight, S2-R22's SSE axis, S2-R23's own length-gated but
  still weight-mediated bucket). But bucket `0` was never pure noise on
  every case: on record-repeat data (`json_records`, and to a lesser
  extent `base64_wrapped`), a meaningful share of a genuine repeat's very
  first predicted byte arrives as an unconfirmed guess before the model
  has had a chance to confirm it, and S2-R23's learned weight captured
  real value there a hard, unconditional gate discards regardless of
  whether that particular guess would have been correct.
  `x86_dense_code`'s persistently large regression across every mechanism
  (worse under both S2-R22 and S2-R23 than here) says the same bucket's
  fresh guesses carry real, previously-uncredited signal specific to dense
  executable code's own repeat structure, not just noise this project's
  other structured cases happened to tolerate. The small,
  new entropy-ladder cost (`h1`/`h2`/`h4`, absent from every prior slice's
  own per-case breakdown) is the same "the mixer downweights, but not
  fully" structural tax S2-A69/S2-R15 documented for other additive
  experts' own worst cases, now visible on iid data specifically: bucket
  `0`'s own mixing weight still enters `weights6_and_sum`'s normalization
  denominator (this expert's contract from S1-P5/S1-P3 onward has the
  seventh weight dilute the six real experts' scale regardless of whether
  it ever adds a spike, the same shape `mix_matchmodel_contributes_nothing_when_no_match_is_found`
  already established and tests unchanged), and that weight starts at
  `1.0` and only decays toward `0` as `update_matchmodel_expert` adapts it
  against a fixed `estimate7` of `0.0` — on genuinely structureless data,
  where bucket `0` is nearly the only bucket ever populated, that decay
  never fully completes within a 50,000-byte slice, so the six-expert
  scale carries a small, real dilution the unconditioned S2-R23 version
  did not pay in quite the same way (there, an occasional correct fresh
  guess gave the shared weight upward pressure that partially offset the
  same dilution). Candidate code (`src/match_model.rs` in full;
  `literal::MATCH_LEN_BUCKETS`/`match_len_bucket`/
  `MatchModelExpertState`/`Literal::mix_matchmodel`/
  `update_matchmodel_expert`/`ideal_cost_bits_matchmodel_expert_pair`;
  `codec::MatchModelCostSink`/
  `ideal_cost_bits_matchmodel_expert_experiment`;
  `lib.rs`'s `pub mod match_model;`; the scratch binary) reverted in full,
  per the `compression-experiment` skill's delete-rejected-candidate-code
  rule and S2-R23/PR #752's own corrected precedent (a rejected candidate
  leaves whole, meaning departs). `research/progress.jsonl` it165.
  Remaining S1-P8 scope: see the updated S1-P8 lead entry above.
- S2-R25 | REJECTED | S1-P8's own remaining scope after S2-R23, taken at
  the lead's name rather than its recipe: every slice in this line so far
  has added a *signal* (S2-R20's matched literal byte, S2-R22's the same
  byte as a calibration axis, S2-R23's own hash match model) and left the
  mixing *rule* alone. This slice adds no signal at all. It replaces the
  rule: [`crate::literal::Literal::mix`] forms a weighted average of the
  six experts' own probabilities, so the blend can never be more confident
  than the most confident expert in it; PAQ7 and every lpaq/zpaq/cmix
  descendant mix `stretch(p) = ln(p / (1 - p))` instead and squash the sum
  back, where two experts that agree compound rather than average
  (Mahoney 2005 onward). That transfer pair is also what a GLN is built
  on, so this is the smallest testable piece of the from-scratch gating
  architecture this lead's own name still names and which S2-A99 and
  S2-R20 each declined on a session's time budget: the mixing rule alone,
  no gating, no new expert, no new signal. Hypothesis: mixing the same six
  experts in the logit domain, per binary decision, under the same SSE
  stage, reduces ideal-cost bits/byte across `bench::baseline`'s train
  tier without regressing the sealed set. Apparatus: new `src/logistic.rs`
  (`stretch`/`squash` plus a vendored `ln`, IEEE-754 basic operations
  only, since `clippy.toml` forbids the libm transcendental family
  crate-wide and `src/sse.rs`'s own module doc records S2-A40 declining to
  vendor a second pair for exactly that reason; `squash` reuses S2-A16's
  existing `exp`); `literal::LogisticMix`, reading `Literal`'s own six
  expert banks, mixing their per-node stretches under one weight vector
  per `WEIGHT_CONTEXTS` key (the same key `banks` selects the linear
  weights by) and moving each weight along the coding loss' own gradient,
  `error * stretch(p_expert)`; `codec::LogisticMixCostSink` and
  `ideal_cost_bits_logistic_mix_experiment`. Three guards on the
  comparison, because a paired measurement is only worth its symmetry:
  `bittree::walk_steps`'s halving loop was factored into a
  `walk_nodes` the candidate walks too, so the candidate cannot
  silently price a different tree than the shipped coder; the candidate
  carries its own `Sse` over the same `bittree::SSE_CONTEXTS` (255)
  contexts, so both halves are calibrated and neither is judged pre-SSE
  (S2-L1); and a test asserted the pair's baseline half equals
  `codec::ideal_cost_bits`'s own whole-file number, not merely something
  like it. Measured on `bench::baseline`'s 11 train cases (`CASE_LEN`
  50,000, `CASE_SEED` 0xBA5E11E5BA5E11E5) and both sealed-only kinds at
  `sealed_seed(CASE_SEED)`, via an uncommitted scratch binary
  (`bench/src/bin/scratch_logistic_mix_experiment.rs`, deleted after this
  measurement), matching S2-A100/S2-R20/S2-R23's own convention. | The
  mixing learning rate is this candidate's one free constant, tuned
  against train and nothing else (`research/corpus/POLICY.md` sanctions
  exactly that, and the scratch binary printed the sealed kinds only under
  an explicit flag so a sweep could not see them). Train net by rate, as a
  sum over the 11 cases: **+0.046523** at 0.0005, **-0.016549** at 0.001,
  **-0.057062** at 0.002, **-0.081468** at 0.004, **-0.085830** at 0.006,
  **-0.085296** at 0.008, **-0.057433** at 0.016. A clean unimodal curve;
  the train optimum, and therefore this candidate, is **0.006**. There,
  train net **-0.085830 b/B** (sum; mean -0.007803), ten of eleven cases
  improved: `interleaved_audio16` **-0.048989** (the largest single train
  move any S1-P8 slice has measured), `x86_dense_code`
  -0.016003, `json_records` -0.007394, `markov_h8_2_trap` -0.005784,
  `sqlite_like_records` -0.004518, `base64_wrapped` -0.004389,
  `entropy_ladder_h8` -0.001239, `h4` -0.000807, `h2` -0.000688, `h1`
  -0.000084; one regressed, `entropy_ladder_h6` **+0.004066**, the same
  ladder point S2-A60's own SSE wiring regressed inside its accepted
  trade. Sealed: `access_log` **-0.000878** improved, `gradient_image`
  **+0.000346** regressed. **Rejected**: corpus policy's accept rule needs
  train improvement AND no validation regression, and S2-R4's own reading
  ("the accept rule draws no tolerance line for the sealed set the way
  `TOLERANCE_BITS` does for the CI gate") has since decided S2-R7, S2-R18,
  S2-R20, S2-R22 and S2-R23 at this magnitude and smaller. | Disclosed in
  full because it decides nothing and would look like a buried lead
  otherwise: the rate this slice registered a priori in code before any
  measurement, 0.002, was measured first, and its sealed check passed
  outright (`access_log` -0.000070, `gradient_image` **-0.012761**, a
  large improvement on the exact case that has sunk this lead line three
  times). Both numbers are real and reproduce exactly on a re-run, the
  accounting being deterministic. The verdict is not read off them,
  because reaching back for a train-suboptimal rate once its sealed
  numbers are known is selecting a hyperparameter on the validation set,
  which is the one thing `research/corpus/POLICY.md` forbids outright.
  Sealed may veto a candidate; it may never choose one. So the candidate
  is the train-tuned one and the veto stands. No further sealed
  measurement was taken: two points is what the procedure produced, and
  sweeping the sealed set to map the sign flip would be the same violation
  by a slower route. | Mechanism, train side: the cases that move most are
  the ones where several experts genuinely agree and the linear blend
  cannot express it. `interleaved_audio16` is the clearest, its alignment
  expert and both rate-keyed order-1 experts all keying on the same
  channel period; `x86_dense_code` and the record formats follow the same
  shape. The `entropy_ladder_h6` regression is S1-L4's richness tax in its
  usual place: on a near-memoryless source there is nothing for agreement
  to compound, and the mixer's own adaptation is pure overhead. Mechanism,
  the rate: the sealed sign flip between 0.002 and 0.006 says this
  candidate's sealed margin is a knife edge in one hyperparameter, not the
  flat wall S2-R20 through S2-R23 hit, where three structurally
  independent mechanisms all regressed `gradient_image` at every setting
  tried. A faster-adapting mixer sharpens its estimate on genuine
  structure and overshoots on `gradient_image`'s smooth
  sine-plus-gaussian-noise surface, where confident agreement between
  experts is frequently agreement about noise. That is a different failure
  from this lead's previous three and it is the first one a rate schedule
  could plausibly address. | One confound, named rather than left for a
  reviewer to find: the candidate also escapes the linear path's
  fixed-point blend (`mix`'s `>>16` quantization and per-symbol Laplace
  floor), reading each expert's probability at full `f64` precision, so
  the measured delta is the mixing rule plus that. The rate curve rules
  the confound out as the source of the win: at 0.0005 the weights barely
  move from their uniform start, the candidate is then very nearly a
  static full-precision blend, and it **loses** by +0.046523. The gain
  appears only as the weights adapt, and it tracks how fast they do. |
  Candidate code (`src/logistic.rs` in full, `lib.rs`'s `pub mod
  logistic`, `literal::LOGISTIC_LEARNING_RATE`/`LogisticMix`/
  `Literal::ideal_cost_bits_logistic_pair`, `literal::exp`'s widened
  visibility, `codec::LogisticMixCostSink`/
  `ideal_cost_bits_logistic_mix_experiment`/`_at`, every unit test added
  with them, `bittree::walk_nodes` and its extraction, the scratch binary)
  reverted in full, per the `compression-experiment` skill's
  delete-rejected-candidate-code rule and PR #752/bc86904's corrected
  precedent. `walk_nodes` goes with it, unlike S2-R22's `walk_sse_keyed`,
  which stayed: that extraction kept a second caller and pre-existing
  tests exercising it, this one would keep exactly one caller and no
  reason to exist. The vendored `ln` matched libm to within `1e-12`
  relative across `[1e-6, 1e6]`, which is the part of this slice worth
  rebuilding if a logit-binned `Sse` is ever attempted (S2-A40's own
  declined design). `research/progress.jsonl` it166. Remaining S1-P8
  scope: logit-domain mixing is the largest train-side effect this lead
  has produced and the first whose sealed failure is a hyperparameter
  knife edge rather than a wall, so what is left here is a rate rule
  rather than a rate constant (an annealed or count-derived step size,
  the way `crate::model::Model`'s own increment/limit pair is fixed by
  construction rather than tuned), or the full GLN gating architecture
  this lead names, whose gate is exactly the per-context trust a single
  global rate cannot express. A fourth new *signal* is not the next
  thing to try.
- S2-A101 | ACCEPTED | S1-P8's own remaining scope after S2-R25: "a rate
  rule rather than a rate constant (an annealed or count-derived step
  size ...)". S2-R25's logit-domain mixer is rebuilt unchanged except for
  its one free constant, which becomes a schedule: each `WEIGHT_CONTEXTS`
  key's weight vector steps at `rate(n) = 0.002 + (0.006 - 0.002) / (1 +
  n * decay)`, `n` the gradient steps that vector has already taken (one
  per bit-tree node coded under the key). 0.006 is S2-R25's train
  optimum, 0.002 its sweep point whose sealed check passed; `decay` is
  the one new free constant. Hypothesis: a count-derived step that starts
  at 0.006 and anneals toward 0.002 keeps more of 0.006's train benefit
  than a constant 0.002 does while passing the zero-tolerance sealed
  gate, on the mixed literal-byte class across `bench::baseline`'s train
  cases, decided most by `interleaved_audio16`, `x86_dense_code` and the
  record formats per S2-R25's mechanism reading. Apparatus, rebuilt from
  S2-R25's description (its code never reached a commit): new `src/logistic.rs`
  (`ln`, `stretch`, `squash`; `ln` from IEEE-754 basic operations and
  the bit pattern only, matching `f64::ln` to within `1e-12` relative
  across `[1e-6, 1e6]`, `squash` reusing `literal::exp`, widened to
  `pub(crate)`); `literal::LogisticMix` (weights, a per-key
  `update_count`, its own `Sse` over `bittree::SSE_CONTEXTS`),
  `literal::logistic_rate`, `LOGISTIC_INITIAL_RATE`/`LOGISTIC_FLOOR_RATE`/
  `LOGISTIC_RATE_DECAY`/`LOGISTIC_PROBABILITY_FLOOR` (left main in #2017,
  folded into `sse::MIN_PROBABILITY`)/
  `LOGISTIC_INITIAL_WEIGHT`, `Literal::ideal_cost_bits_logistic_pair`;
  `codec::LogisticMixCostSink`,
  `ideal_cost_bits_logistic_mix_experiment`/`_at`; `bittree::walk_nodes`,
  the halving loop `walk_steps` now wraps, so the candidate walks the
  shipped coder's own tree. S2-R25's three guards stand: shared tree
  walk, both halves SSE-calibrated, and a test asserting the pair's
  baseline half equals `codec::ideal_cost_bits`'s whole-file number bit
  for bit. | Reproduction first, because `decay = 0` collapses the
  schedule to S2-R25's constant 0.006. The first rebuild missed by a hair
  (train sum -0.085846 against S2-R25's -0.085830, five of eleven cases
  off in the sixth decimal). The missing detail, absent from S2-R25's
  entry: every probability the mixer stretches or codes is clamped to
  `[1/4096, 1 - 1/4096]`, both each expert's node probability before
  `stretch` and the squashed mix before the `Sse` and the gradient
  (`Sse`'s own output bound). With that clamp the rebuild reproduces
  S2-R25 exactly: all eleven per-case train deltas and the -0.085830 sum
  at 0.006, the -0.057062 train sum at 0.002, and the sealed pair at
  0.006 (`access_log` -0.000878, `gradient_image` +0.000346), a
  published result re-run, not a new look at the sealed set. Measured on
  `bench::baseline`'s 11 train cases (`CASE_LEN` 50,000, `CASE_SEED`
  0xBA5E11E5BA5E11E5) and both sealed-only kinds at
  `sealed_seed(CASE_SEED)`, via an uncommitted scratch binary
  (`bench/src/bin/scratch_logistic_rate_schedule.rs`, deleted after this
  measurement) that printed sealed kinds only under an explicit
  `--sealed <decay>` flag. Train net by `decay`, as a sum over the 11
  cases: -0.085830 at 0, -0.087515 at 1e-5, -0.088665 at 3e-5, -0.089793
  at 1e-4, -0.090055 at 1.5e-4, -0.090307 at 2e-4, -0.090473 at 2.5e-4,
  -0.090659 at 3e-4, -0.090756 at 3.5e-4, **-0.090784 at 4e-4**,
  -0.090752 at 4.5e-4, -0.090709 at 5e-4, -0.090569 at 6e-4, -0.090357 at
  7e-4, -0.089561 at 1e-3, -0.084143 at 3e-3, -0.075073 at 1e-2,
  -0.067308 at 3e-2, -0.061770 at 1e-1, -0.057874 at 1. Unimodal; the
  coarse grid (0, 1e-5, 3e-5, 1e-4, 3e-4, 1e-3, 3e-3, 1e-2, 3e-2, 1e-1,
  1) peaked at 3e-4, and a finer train-only pass between 1.5e-4 and 7e-4 put the optimum, and
  therefore this candidate, at **4e-4** (registered default before
  measuring: 1e-4). There, train net **-0.090784 b/B** (sum; mean
  -0.008253), ten of eleven improved: `interleaved_audio16` **-0.051695**,
  `x86_dense_code` -0.014993, `markov_h8_2_trap` -0.006857,
  `sqlite_like_records` -0.006406, `json_records` -0.006192,
  `base64_wrapped` -0.004095, `entropy_ladder_h8` -0.002214, `h4`
  -0.001300, `h2` -0.000555, `h1` -0.000338; one regressed,
  `entropy_ladder_h6` **+0.003861** (S2-R25: +0.004066). Sealed, measured
  at 4e-4, the only value besides the `decay = 0` reproduction above
  (re-run once on the final code, identical): `access_log` **-0.001030** improved, `gradient_image`
  **-0.009122** improved. **Accepted**: train improves and neither sealed
  kind regresses, the corpus policy's rule applied as S2-R4 reads it. |
  Mechanism: the schedule does not interpolate between S2-R25's two
  constants, it beats both on train (-0.090784 against -0.085830 at 0.006
  and -0.057062 at 0.002), so early large steps and late small steps are
  each doing work a single rate cannot. Early steps move the weights off
  their uniform start fast; late steps shrink the gradient noise a
  constant rate keeps paying forever. `gradient_image`'s sign flip, from
  +0.000346 at a constant 0.006 to -0.009122, is consistent with S2-R25's
  reading that the fast rate overshoots on a smooth noisy surface: here
  the steady state runs near the floor. Not confirmed by a dedicated
  test. The cost is visible where the data keeps shifting:
  `x86_dense_code`, `json_records` and `base64_wrapped` each keep less of
  their gain than under a constant 0.006, the cases that want sustained
  fast adaptation, which a count-only schedule cannot give back once it
  has decayed. `entropy_ladder_h6` stays S1-L4's richness tax, slightly
  smaller. | Scope, named so the wiring slice does not inherit a false
  claim: every number here is SSE-calibrated ideal cost, not a real
  bitstream (S2-L1); the candidate replaces only the
  `encode_sse`/`decode_sse` literal path, not `encode_column`'s
  seven-expert mix that `Candidate::Transpose` frames code through; its
  per-byte cost (six prefix sums, 48 `ln` calls) is unmeasured. The
  apparatus stays on main until the wiring slice, per the
  `compression-experiment` skill. `research/progress.jsonl` it167.
  Remaining S1-P8 scope, at the time: the wiring slice (real-bitstream
  measurement, `FORMAT_VERSION` bump, ADR, golden fixture, decode-path
  determinism of `ln`/`exp`, speed), then a schedule keyed on something
  other than a step count for the cases that want sustained adaptation,
  or the GLN gating this lead names. Sixth slice, S2-A102: the wiring
  itself, closing this lead — `decode`-path determinism was already
  satisfied (`ln`/`exp`/`stretch`/`squash` are IEEE-754-only, no new work
  needed), so this slice was real-bitstream measurement, `FORMAT_VERSION`
  bump, ADR, and golden fixture only. Speed is unmeasured (tracked,
  ROADMAP's SPEED line is a program, not a gate). Real bitstreams
  improved on every train and sealed case tried, none regressed (numbers
  in S2-A102's own entry). A schedule keyed on something other than a
  step count, and the from-scratch GLN gating architecture, are both
  still open: a future lead, not this one's remaining scope, since S1-P8
  itself is now resolved.
- S2-A102 | ACCEPTED | S1-P8's real-wiring slice, closing the lead
  (`FORMAT_VERSION` 5, ADR-0052): `Literal::encode_logistic`/`decode_logistic`
  code every candidate except `Candidate::Transpose`'s literal sub-stream
  through `LogisticMix` instead of the six-expert `encode_sse`/`decode_sse`,
  reusing `Literal::update` verbatim rather than a new coupled update (the
  six real experts adapt exactly as `encode_sse` leaves them, unperturbed
  by the logit-domain mix — the same layering ADR-0046's column expert
  already established, not a new design). `codec::decode`/`decode_to_writer`
  read the declared version alongside (for `Candidate::Transpose`) the
  already-parsed filter selector to pick the path; every other candidate
  at version 5 is otherwise unaffected. | Measured, real bitstreams
  (`mothergod::compress`, this run's sandbox): `bench/baseline.json`'s 11
  fixed train-tier cases, none regress (`baseline_gate check` passes):
  `base64_wrapped` 0.588800 -> 0.584640 (-0.004160), `entropy_ladder_h1`
  1.262240 -> 1.261920 (-0.000320), `entropy_ladder_h2` 2.428640 ->
  2.428160 (-0.000480), `entropy_ladder_h4` 4.476800 -> 4.475520
  (-0.001280), `entropy_ladder_h6` 6.179200 -> 6.178240 (-0.000960),
  `entropy_ladder_h8` 8.000960 -> 8.000960 (unchanged),
  `interleaved_audio16` 5.839680 -> 5.788000 (**-0.051680**, the largest
  single move), `json_records` 0.604640 -> 0.598560 (-0.006080),
  `markov_h8_2_trap` 2.428800 -> 2.428160 (-0.000640), `sqlite_like_records`
  3.443040 -> 3.432800 (-0.010240), `x86_dense_code` 2.716000 -> 2.708160
  (-0.007840). Sealed-only kinds (`sealed_seed(CASE_SEED)`, same length):
  `access_log` 0.906880 -> 0.905920 (-0.000960), `gradient_image` 5.923360
  -> 5.914240 (-0.009120), both improve. Corpus policy's accept rule (train
  improvement, no validation regression) passes on every case tried. |
  Mechanism: matches S2-A101's own ideal-cost reading in sign and rough
  magnitude on every case; `interleaved_audio16`'s alignment/order-1
  agreement and the record-format kinds (`sqlite_like_records`,
  `json_records`, `x86_dense_code`) carry the improvement, same reading
  S2-R25/S2-A101 gave. `entropy_ladder_h6` — S2-R25/S2-A101's ideal-cost
  pairing flagged it a small regression under a constant/annealed rate
  respectively (+0.004066/+0.003861 at that pre-real-bitstream layer) —
  instead improves slightly here (-0.000960): the real encoder's own
  candidate/window selection and LZ parse interact with the literal
  model's cost differently than the ideal-cost pairing did, an
  SSE-calibration-shaped gap ADR-0046's own wiring slice (S2-A79) already
  saw once on the same case. Full argument in ADR-0052's Decision section,
  not duplicated here. New golden fixture `tests/golden/v5-lz-repeated-text`
  (same plaintext as `v3-lz-repeated-text`, re-encoded — the real encoder
  selects `Candidate::Delta(45)`, still non-`Transpose`); that pair stays
  committed, decode-only, forever. `research/progress.jsonl` it168.
- S2-R26 | REJECTED | S2-A102's own remaining-scope note: "a schedule keyed
  on something other than a step count for the cases that want sustained
  adaptation" (`x86_dense_code`, `json_records`, `base64_wrapped`,
  S2-A101's own reading of what a count-only schedule cannot give back
  once decayed). Hypothesis: an exponential moving average of each
  `WEIGHT_CONTEXTS` key's squared gradient error, in place of
  `logistic_rate`'s step count, tracks genuine distribution drift
  (variable-step-size LMS: Kwong & Johnston, "A variable step size LMS
  algorithm", IEEE Trans. Signal Processing, 1992 — step size keyed on
  recent error rather than a clock), keeping more of `LOGISTIC_INITIAL_RATE`
  on a shifting byte stream than S2-A102's schedule gives back, without
  regressing the sealed set. | Apparatus, additive, alongside the shipped
  `LogisticMix`/`logistic_rate`, never called by them: `literal::
  ErrorRateLogisticMix` (same weight vectors and `Sse` as `LogisticMix`,
  `update_count` replaced by a per-key `recent_sq_error`, initialized at
  `ERROR_RATE_MAX_VARIANCE = 0.25`, a Bernoulli variable's maximum variance
  — a principled normalizer in place of a swept constant, and this
  schedule's own step-0 rate, matching `logistic_rate(0, _)`),
  `logistic_rate_error` (same two endpoints as `logistic_rate`, fraction of
  `ERROR_RATE_MAX_VARIANCE` in place of a step-derived fraction),
  `error_rate_ema_update` (`recent = decay·recent + (1−decay)·error²`, one
  call per bit-tree node, mirroring `logistic_gradient_step`'s shape),
  `Literal::logistic_code_bit_error_rate`/`ideal_cost_bits_logistic_error_rate_at`/
  `ideal_cost_bits_logistic_error_rate` (the last two mirroring
  `ideal_cost_bits_logistic`, `_at` taking `decay` explicit for the sweep);
  5 new unit tests pinning the fresh-mixer state, the rate formula's two
  endpoints and monotonicity, the EMA blend against a hand-computed value,
  that a walk touches only its own weight key, and that the two entry
  points agree at the registered constant. Scratch binary
  `bench/src/bin/scratch_logistic_error_rate.rs` (deleted with this
  verdict): for `bench::baseline`'s 11 train cases (`CASE_LEN` 50,000,
  `CASE_SEED` 0xBA5E11E5BA5E11E5) plus `access_log`/`gradient_image` sealed
  at `sealed_seed(CASE_SEED)`, same length, extracted each case's real
  optimal-parse literal stream once (`lz::parse_optimal`,
  `Context::after_literal`/`after_copy` in coding order, S2-A88's own
  method) and priced it twice from independent fresh state: the champion,
  S2-A102's shipped `ideal_cost_bits_logistic`; the candidate,
  `ideal_cost_bits_logistic_error_rate_at` swept over `decay` ∈ {0, 0.5,
  0.8, 0.9, 0.95, 0.98, 0.99, 0.995, 0.999} (1 itself freezes
  `recent_sq_error` at `ERROR_RATE_MAX_VARIANCE` forever, collapsing the
  schedule to a constant near-top rate). | Train mean delta (candidate
  minus champion, 11 cases) stayed positive — worse — at every decay
  tried: +0.000731 b/B at 0, +0.000963 at 0.5, +0.000670 at 0.8, +0.000472
  at 0.9, +0.000334 at 0.95, +0.000247 at 0.98, +0.000214 at 0.99,
  +0.000172 at 0.995, **+0.000038** (its least-bad point) at 0.999.
  `gradient_image` (sealed) regressed at every decay too, worse than any
  train movement: +0.004013 at 0, peaking **+0.010405** at 0.5, still
  +0.008410 at 0.999; `access_log` (sealed) stayed near flat throughout
  (+0.000010 to +0.000199). The three cases the remaining-scope note
  named as wanting sustained adaptation never recovered gain over the
  champion at any decay: `x86_dense_code` +0.000644 to +0.000868,
  `json_records` +0.000007 to +0.000331, `base64_wrapped` −0.000044 to
  +0.000436 across the grid, all near zero or worse throughout, not the
  clear win the hypothesis named. **Rejected**: corpus policy needs train
  improvement and no sealed regression; this candidate manages neither at
  any point on the swept grid. | Mechanism: a per-bit-tree-node squared
  prediction error reflects two different things at once — genuine
  distribution drift (what this schedule was built to react to) and a
  context's own intrinsic residual uncertainty (stable, not something to
  react to). `interleaved_audio16` and `gradient_image` are exactly
  S2-R25's own named overshoot cases (a fast rate overreacting on a smooth
  noisy surface); here the conflation keeps their rate near the top
  indefinitely, because a converged, well-calibrated context on genuinely
  noisy data still carries nontrivial residual error forever, so
  `recent_sq_error` never falls the way a step count deterministically
  does. The cases the note actually targeted show the opposite failure:
  their error signal decays to the floor about as fast as the champion's
  step count already does, so the schedule recovers nothing there either.
  As `decay` → 1 the EMA update freezes at its initial value and the
  schedule converges toward a constant near-`LOGISTIC_INITIAL_RATE` rate —
  the same regime S2-A101/S2-R25 already measured and rejected relative to
  the champion — which is why the train net's approach toward zero at high
  decay retraces a known-inferior limit rather than finding new ground.
  | A per-node error signal cannot serve this schedule until it can tell
  a context's stable residual uncertainty apart from real drift (e.g. an
  EMA of surprise *relative to that context's own recent baseline*, or a
  per-context floor learned instead of one shared `ERROR_RATE_MAX_VARIANCE`
  normalizer); re-running the identical mechanism unchanged is closed.
  Candidate code (`literal::ErrorRateLogisticMix`,
  `ERROR_RATE_MAX_VARIANCE`/`ERROR_RATE_EMA_DECAY`, `logistic_rate_error`,
  `error_rate_ema_update`, `Literal::logistic_code_bit_error_rate`/
  `ideal_cost_bits_logistic_error_rate`/`_at`, their five unit tests, the
  scratch binary) reverted in full per the `compression-experiment`
  skill's delete-rejected-candidate-code rule. `research/progress.jsonl`
  it170.
- S2-A104 | ACCEPTED | S2-A102's own remaining-scope note, S2-R26's own
  diagnosis turned into a fix: that entry's own mechanism paragraph named
  the flaw precisely — "a per-node squared prediction error reflects two
  different things at once — genuine distribution drift... and a
  context's own intrinsic residual uncertainty (stable, not something to
  react to)" — and read both against one shared `ERROR_RATE_MAX_VARIANCE`
  constant, so a converged-but-noisy context (`interleaved_audio16`,
  `gradient_image`) could never tell "this is my normal noise" from "this
  is new." Hypothesis: read the fast error EMA against that same key's own
  *learned* baseline (a second, slower EMA of the identical signal)
  instead of a shared constant, so `recent ≈ baseline` (a context back at
  its own steady state) decays to the floor while `recent` pulling away
  from `baseline` (genuine drift, not mere noise) still pushes the rate
  back up. | Apparatus, additive, alongside the shipped `LogisticMix`,
  never called by it: `literal::SurpriseLogisticMix` (same weight vectors
  and `Sse` as `LogisticMix`; `update_count` replaced by two `f64` EMAs
  per key, `recent_sq_error` and `baseline_sq_error`, both starting at
  `0.0`, read by `surprise_rate` as "not yet established" — maximum
  surprise, matching `logistic_rate`'s own `steps = 0` rate), `surprise_rate`
  (`LOGISTIC_FLOOR_RATE` at `recent <= baseline`, `LOGISTIC_INITIAL_RATE`
  at `recent >= 2 * baseline`, linear between, `baseline <=
  SURPRISE_BASELINE_EPSILON` treated as the cold-start case), `surprise_ema_update`
  (`decay * previous + (1 - decay) * error²`, one call per bit-tree node
  per EMA, `baseline_sq_error`'s own decay fixed at `SURPRISE_BASELINE_DECAY`
  = 0.9995, deliberately not swept: this timescale stands for "this key's
  settled residual," a design choice, not a free parameter), `Literal::
  ideal_cost_bits_logistic_surprise`/`_at` (the latter taking `recent_decay`
  explicit for the sweep, mirroring `ideal_cost_bits_logistic`); five unit
  tests (fresh-mixer state, `surprise_rate`'s two endpoints plus
  monotonicity between them, the EMA blend against a hand-computed value,
  that a walk touches only its own weight key, that the two entry points
  agree at the registered constant). Scratch binary
  `bench/src/bin/scratch_logistic_surprise.rs` (deleted with this
  verdict, same convention as S2-R26's): for `bench::baseline`'s 11 train
  cases (`CASE_LEN` 50,000, `CASE_SEED` 0xBA5E11E5BA5E11E5) plus
  `access_log`/`gradient_image` sealed at `sealed_seed(CASE_SEED)`, same
  length, extracted each case's real optimal-parse literal stream once
  (`lz::parse_optimal`, S2-A88's own method, identical to S2-R26's) and
  priced it twice from independent fresh state: the champion, S2-A102's
  shipped `ideal_cost_bits_logistic`; the candidate,
  `ideal_cost_bits_logistic_surprise_at` swept over `recent_decay` at the
  same nine points S2-R26 used (0, 0.5, 0.8, 0.9, 0.95, 0.98, 0.99, 0.995,
  0.999), `baseline_sq_error`'s own decay held fixed. | Train mean delta
  (candidate minus champion) was positive (worse) at `recent_decay` 0
  (+0.000509), 0.5 (+0.000664), and 0.8 (+0.000048, both sealed cases
  still improved even here), then turned and stayed negative from 0.9
  through 0.999: 0.9 −0.000138, 0.95 −0.000228, **0.98 −0.000256** (this
  entry's chosen point), 0.99 −0.000238, 0.995 −0.000228, 0.999 −0.000042.
  At the chosen point (`recent_decay` = 0.98): every train case stayed
  within ±0.00055 b/B of the champion (`markov_h8_2_trap` +0.000543 and
  `json_records` +0.000488 the largest regressions, both two orders of
  magnitude under `TOLERANCE_BITS`), `interleaved_audio16` −0.001595 and
  `sqlite_like_records` −0.001208 carrying most of the train improvement.
  Sealed split, the deciding evidence: **both kinds improved at every
  `recent_decay` from 0 through 0.999**, `access_log` from −0.000144 (a
  regression at 0, actually) down to −0.000106 by 0.995, `gradient_image`
  from −0.001008 at 0 down to **−0.003457** at the chosen 0.98 and as low
  as −0.004302 at 0.999 — the first slice in this lead's entire S2-R20
  through S2-R26 history where `gradient_image` improves rather than
  being the regression that sinks the candidate. Corpus policy's accept
  rule (train improvement, no validation regression) passes cleanly at
  every `recent_decay` from 0.9 through 0.999; 0.98 is this entry's own
  pick as the best-supported point (strongest train mean among the
  qualifying range, both sealed kinds improving well inside it, not the
  single best point on either axis alone). | Mechanism: S2-R26's own
  diagnosis was correct as stated, and separating the two signals it
  named fixes exactly what it predicted. `interleaved_audio16` and
  `gradient_image` are smooth, structurally noisy sources whose per-node
  prediction error never converges near zero even once the mixer has
  fully adapted — a converged context there still carries real residual
  uncertainty forever, which is what made S2-R26's single shared
  threshold read every one of their nodes as "still surprised," keeping
  the fast rate on indefinitely. Once each key tracks its own settled
  error level (`baseline_sq_error`) instead of a threshold shared across
  every context in the model, that same steady residual reads as
  `recent ≈ baseline`, ratio near 1, and the schedule decays normally —
  the fix is legible in the very case this diagnosis named. The training
  side did not fully recover the three cases S2-A101's own remaining-scope
  note first flagged (`x86_dense_code`, `json_records`, `base64_wrapped`
  each stayed within ±0.0009 b/B of the champion at every `recent_decay`,
  neither the clear win nor the clear loss S2-R20 through S2-R25 traded
  off against each other), so this slice's real win is the sealed
  side's reversal, not that three-case target. `research/progress.jsonl`
  it171. Remaining scope: unwired. A wiring slice would need its own
  `FORMAT_VERSION` bump under CLAUDE.md hard rule 5 — `logistic_rate`'s
  schedule is deterministic model state both `encode_logistic` and
  `decode_logistic` must replay identically from coded history alone, so
  swapping it changes model semantics visible in the bitstream even
  though no frame byte encodes the schedule directly — plus an ADR and a
  golden fixture, matching S2-A102's own precedent; `SURPRISE_BASELINE_DECAY`
  itself (fixed here, not swept) is a candidate for its own future slice.
- S2-A105 | ACCEPTED | S2-A104's real-wiring slice, closing that entry's
  own remaining scope (`FORMAT_VERSION` 6, ADR-0054):
  `Literal::encode_logistic_surprise`/`decode_logistic_surprise` code
  every candidate except `Candidate::Transpose`'s literal sub-stream
  through `SurpriseLogisticMix` instead of `LogisticMix`, reusing
  `Literal::update` verbatim exactly as `encode_logistic` does (the six
  real experts adapt unperturbed, unchanged layering). `codec::Models`
  gained a `surprise: SurpriseLogisticMix` field alongside `logistic`
  (kept for decoding version-5 frames); `VecSink`/`StreamingSink` replaced
  their own two-state `logistic: bool` with a three-state `LiteralPath`
  enum derived once from the declared version
  (`LOGISTIC_MIN_VERSION`/`SURPRISE_MIN_VERSION`), so a version between
  the two thresholds cannot dispatch to "both" or "neither" mixer.
  `SURPRISE_RECENT_DECAY` corrected from its pre-wiring placeholder (0.9)
  to S2-A104's own accepted point (0.98), the value every real call site
  now shares. | Measured, real bitstreams (`mothergod::compress`, this
  run's sandbox): `bench/baseline.json`'s 11 fixed train-tier cases, none
  regress (`baseline_gate check` passes): `base64_wrapped` 0.588800 ->
  0.584640 (-0.004160), `entropy_ladder_h1` 1.262240 -> 1.261920
  (-0.000320), `entropy_ladder_h2` 2.428640 -> 2.428320 (-0.000320),
  `entropy_ladder_h4` 4.476800 -> 4.475200 (-0.001600), `entropy_ladder_h6`
  6.179200 -> 6.178240 (-0.000960), `entropy_ladder_h8` 8.000960 ->
  8.000960 (unchanged), `interleaved_audio16` 5.839680 -> 5.786400
  (**-0.053280**, the largest single move), `json_records` 0.604640 ->
  0.599040 (-0.005600), `markov_h8_2_trap` 2.428800 -> 2.428160
  (-0.000640), `sqlite_like_records` 3.443040 -> 3.432480 (-0.010560),
  `x86_dense_code` 2.716000 -> 2.708000 (-0.008000); train mean
  **-0.007767 b/B**. Sealed-only kinds (`sealed_seed(CASE_SEED)`, same
  length): `access_log` 0.906880 -> 0.905760 (-0.001120), `gradient_image`
  5.923360 -> 5.910720 (-0.012640), both improve. Corpus policy's accept
  rule (train improvement, no validation regression) passes on every case
  tried. | Mechanism: matches S2-A104's own ideal-cost reading in sign on
  every case; the real encoder's improvement magnitude runs larger than
  the ideal-cost pairing predicted on several cases (`gradient_image`
  -0.012640 here vs -0.003457 ideal-cost, `interleaved_audio16` and the
  record-format kinds likewise), the same real-bitstream-vs-ideal-cost gap
  ADR-0052's own wiring slice (S2-A102) already documented once for this
  exact lead (the real encoder's candidate/window selection and LZ parse
  interact with the literal model's cost differently than an ideal-cost
  pairing measures in isolation). New golden fixture
  `tests/golden/v6-lz-repeated-text` (same plaintext as
  `v5-lz-repeated-text`, re-encoded); every version-3 through version-5
  fixture stays committed, decode-only, forever. `research/progress.jsonl`
  it172.
- S2-R27 | REJECTED | New literature idea, not tied to any existing
  standing lead (ROADMAP M3: "no standing lead is open... the next
  candidate is a literature idea or a cheap wild swing"): classic
  multi-stage APM chaining (Mahoney 2005, `crate::sse`'s own module docs
  cite the same paper for the single stage already shipped). After
  `SurpriseLogisticMix`'s own tree-position-keyed `Sse` refines a bit-tree
  node's probability (S2-A104/S2-A105, the shipped champion), chain a
  second, independently-adapting `Sse` stage on top, keyed by
  `weight_index` (the same coarse previous-byte-high-nibble/`after_copy`
  key `banks` already selects the six real experts' linear mixing weights
  by), refining the first stage's already-refined output rather than the
  raw mixed estimate. Hypothesis: a second stage on an independent,
  non-crossed context corrects whatever systematic bias survives the
  first stage's per-node calibration within one coarse previous-byte
  class, a different shape from S2-R22's rejected attempt (that slice
  crossed a second axis *into* the existing 255-context table; this one
  chains a second, separately-adapting table *after* it, never crossing
  contexts). | Apparatus, mirroring `SurpriseLogisticMix`'s own shape:
  `literal::ChainedSurpriseLogisticMix` (same `weights`/`recent_sq_error`/
  `baseline_sq_error`/`sse` fields, plus `sse2: Sse::new(WEIGHT_CONTEXTS)`),
  `Literal::chained_code_bit` (mirrors `surprise_code_bit` exactly, adding
  one extra `sse2.refine`/`code_bit`/`sse2.update` between `sse`'s own
  refine and the coded bit), `Literal::ideal_cost_bits_logistic_chained`
  (mirrors `ideal_cost_bits_logistic_surprise`); four unit tests (fresh-
  mixer state including `sse2.contexts() == WEIGHT_CONTEXTS`, a walk
  touches only its own weight key for weights/`recent_sq_error`/
  `baseline_sq_error` exactly as the champion's own test does, `sse2`
  itself starts at identity for every key before any update). One test
  written against a wrong premise, caught before measurement: the working
  assumption that a fresh mixer costs the very first byte identically to
  the champion (both stages start at identity) is false for this design —
  `sse2`'s context (`weight_index`) is constant across a whole byte's
  `LEVELS` (8)-node walk, unlike `sse`'s tree-position context, a fresh
  distinct context at each of the 8 nodes, so `sse2` is refined *and*
  updated 8 times at the *same* context within one byte, moving away from
  identity mid-byte; the corrected test checks the identity precondition
  directly (`sse2.refine(key, 0.5) == 0.5` for every key on a brand-new
  mixer) instead of a whole byte's cost. Scratch binary
  `bench/src/bin/scratch_chained_sse.rs` (deleted with this verdict, same
  convention as every prior scratch measurement): for `bench::baseline`'s
  11 train cases (`CASE_LEN` 50,000, `CASE_SEED` 0xBA5E11E5BA5E11E5) plus
  `access_log`/`gradient_image` sealed at `sealed_seed(CASE_SEED)`, same
  length, extracted each case's real optimal-parse literal stream once
  (`lz::parse_optimal`, `Context::after_literal`/`after_copy` in coding
  order, S2-A88's own method, identical to S2-A104/S2-R26's) and priced it
  twice from independent fresh state: the champion,
  `Literal::ideal_cost_bits_logistic_surprise` (S2-A104's shipped
  `SurpriseLogisticMix`); the candidate,
  `ideal_cost_bits_logistic_chained`. | Train mean delta (candidate minus
  champion) **+0.000451 b/B**, a regression (6 of 11 improved:
  `markov_h8_2_trap` -0.006815, `sqlite_like_records` -0.005208,
  `x86_dense_code` -0.004016, `interleaved_audio16` -0.002893,
  `json_records` -0.001405, `entropy_ladder_h8` -0.010350; 5 regressed,
  every remaining entropy-ladder point, growing with entropy up to h6
  then reversing at h8: `entropy_ladder_h1` +0.001627, `h2` +0.004781,
  `h4` +0.012657, `h6` +0.016453 (this slice's own largest single
  regression), `base64_wrapped` +0.000124, near-flat). Sealed split: both
  improved, `access_log` -0.000206, `gradient_image` -0.013939 (a large
  improvement, on the exact case this whole logit-domain-mixer thread has
  repeatedly turned on since S2-R20). **Rejected**: corpus policy's
  accept rule needs train improvement *and* no validation regression; a
  positive train mean fails it outright regardless of the sealed side,
  the same reading S2-R1/S2-R26 already applied to a positive-train,
  improving-sealed split. | Mechanism: `sse2`'s context (`weight_index`)
  carries no tree-depth information, so the same 33-bin pair calibrates
  all `LEVELS` (8) tree positions' probabilities under one previous-byte
  class, pooling priors `crate::bittree::sse_context`'s own doc already
  names as needing to stay separate ("no coarser... folding two nodes
  together loses the distinction the walk actually observed") — confirmed
  directly in testing (`chained_second_stage_only_moves_its_own_weight_
  index_context`): within a single byte, `sse2` is refined and updated 8
  times at that one shared context, each update immediately visible to
  the next level's refine call, before the next byte's own `weight_index`
  lookup starts the same cycle over. For the entropy ladder (an iid
  source at a fixed order-0 entropy, no cross-byte structure to exploit),
  the eight tree-position priors are genuinely different numbers even
  under a skewed marginal, so folding all eight into one shared, within-
  byte-adapting curve is pure noise injection; `entropy_ladder_h8`
  (uniform byte histogram) is the one ladder point where every level's
  true probability already sits close to the others', so this conflation
  costs least there and the second stage's extra adaptation happens to
  help by chance, while `h6`, the ladder's most order-1-structured point
  short of `h8`, pays this slice's largest tax. The sealed, non-ladder
  cases (both genuinely structured, non-iid data) improve, consistent
  with S1-L4's richness-tax law read the other way: a real cost on
  structureless data can still be a real win on structured data, and the
  entropy ladder is exactly the guard `research/corpus/POLICY.md` built to
  catch that trade against wins on the corpus's other, structured cases.
  Remaining scope, if pursued again: `sse2`'s context needs a real
  tree-depth axis, not `weight_index` alone, but crossing `weight_index`
  with depth (or tree position) reduces to widening one `Sse` table with
  a second axis, S2-R22's own already-rejected shape (a different second
  axis there, LZMA match-byte agreement, but the same crossed-context
  mechanism); this direction has now failed under both its independent-
  stage (this entry) and same-table-widened (S2-R22) presentations,
  plausibly closed pending a genuinely different second-stage design, not
  another axis choice on either presentation. Candidate code
  (`literal::ChainedSurpriseLogisticMix`, `Literal::chained_code_bit`/
  `ideal_cost_bits_logistic_chained`, their four unit tests, the scratch
  binary) reverted in full per the `compression-experiment` skill's
  delete-rejected-candidate-code rule; `SurpriseLogisticMix`/
  `Literal::surprise_code_bit`/`ideal_cost_bits_logistic_surprise`
  (S2-A104, shipped at `FORMAT_VERSION` 6 by S2-A105) are unaffected.
  `research/progress.jsonl` it173.
- S2-A106 | ACCEPTED, unwired | New literature idea, not tied to any
  existing standing lead (ROADMAP M3: no standing lead is open): logit-
  domain SSE bins. `crate::sse::Sse`'s own module doc records a deliberate
  deviation from the classic APM (Mahoney 2005): linear-domain bin
  spacing instead of log-domain, because at the time (S2-A40) this crate
  had no deterministic transcendental pair to build `stretch`/`squash`
  from. `crate::logistic` (S2-A101) built exactly that pair for the
  logit-domain mixer and it already ships on the real coding path
  (`FORMAT_VERSION` 5+); this candidate asks whether removing that now-
  stale blocker is also a real bpb win, not just a closed precondition.
  Hypothesis: spacing `SurpriseLogisticMix`'s own SSE calibration bins
  across `stretch`-space instead of linear probability space,
  concentrating resolution near 0/1 where calibration error costs most,
  improves bpb on structured/record-like data (confident, well-calibrated
  node probabilities near the extremes) at some cost on near-memoryless
  data (the entropy ladder, where node probabilities cluster near 0.5 and
  stretch-domain bins are coarser there than linear ones). Mechanically
  distinct from every closed direction on this table: not a second stage
  (S2-R27, closed) and not a crossed/widened context axis (S2-R22,
  closed) — it changes how one existing table's bins are spaced, not
  what context selects them or how many stages there are. | Apparatus:
  `crate::sse::LogitSse`, a structural mirror of `Sse` (same 33 bins, same
  interpolate-then-nudge update rule, same learning rate and clamp) whose
  own `position` maps `p` through `stretch` into a bounded `[-bound,
  bound]` range (`bound = stretch(MAX_PROBABILITY)`) before locating the
  two neighboring bins, instead of `Sse::position`'s linear `p * (BINS -
  1)`; `fill_identity_logit` matches by filling each bin with `squash` of
  its own evenly-spaced stretch-domain point rather than
  `fill_identity`'s evenly-spaced probability point, so a fresh table
  stays (approximately) identity under the new spacing.
  `literal::SurpriseLogisticMixLogitSse` mirrors `SurpriseLogisticMix`
  field-for-field except its own calibration table is a `LogitSse`;
  `Literal::logit_sse_code_bit`/`ideal_cost_bits_logistic_surprise_logit_sse`
  (the latter left main in #1752) mirror
  `surprise_code_bit`/`ideal_cost_bits_logistic_surprise` exactly,
  changing only which table's `refine`/`update` the walk calls. 13 new
  `LogitSse` unit tests (mirroring `Sse`'s own suite, plus one proving the
  bin-concentration property directly: the same 0.02 probability step
  crosses more bin-space near 1.0 than near 0.5); 3 new `Literal`/mixer
  tests mirroring `SurpriseLogisticMix`'s own. Measured via a scratch
  binary (`bench/src/bin/scratch_logit_sse.rs`, deleted with this
  verdict), same methodology as S2-A104/S2-R27: for each of
  `bench::baseline`'s 11 train cases (`CASE_LEN` 50,000, `CASE_SEED`
  0xBA5E11E5BA5E11E5) plus `access_log`/`gradient_image` sealed at
  `sealed_seed(CASE_SEED)`, same length, extracted the real optimal-parse
  literal-byte stream (`lz::parse_optimal`, `Context::after_literal` in
  coding order — a pure literal-byte replay never re-enters
  `after_copy`) and priced it twice from independent fresh state: the
  champion, `Literal::ideal_cost_bits_logistic_surprise`
  (`SurpriseLogisticMix`, S2-A104/S2-A105's shipped mixer); the
  candidate, `ideal_cost_bits_logistic_surprise_logit_sse`. Corrected after
  review (PR #823): the original measurement normalized each case's bit delta
  by its own literal-byte count instead of `CASE_LEN` (the corpus-byte
  denominator every other `progress.jsonl` entry and
  `bench::baseline::bits_per_byte` use), inflating every case whose optimal
  parse is mostly matches; re-run with the same literal-only replay, correct
  denominator. | Train mean delta (candidate minus champion) **-0.000166 b/B**
  (sum **-0.001824**), 5 of 11 improved: `markov_h8_2_trap` **-0.014293**,
  `x86_dense_code` **-0.013571** (this slice's two largest single moves),
  `json_records` -0.001134, `entropy_ladder_h6` -0.000970, `base64_wrapped`
  -0.000907; 6 regressed: `entropy_ladder_h8` **+0.019700** (the largest single
  regression), `interleaved_audio16` +0.005761, `sqlite_like_records`
  +0.002517, `entropy_ladder_h4` +0.000692, `entropy_ladder_h2` +0.000325,
  `entropy_ladder_h1` +0.000057. Sealed: both improved, `access_log` -0.001004,
  `gradient_image` **-0.040248** — the largest single sealed move any
  ideal-cost pairing in this lead's own history has measured (S2-A104's own
  -0.003457, S2-R27's own -0.013939). **Accepted**: corpus policy's accept rule
  (train improvement, no validation regression) passes, though by a thin train
  mean against an `entropy_ladder_h8` regression nearly two orders of magnitude
  larger; both sealed kinds improve rather than merely holding. | Mechanism:
  `stretch`'s derivative `1 / (p * (1 - p))` is minimal (4) at `p = 0.5` and
  grows without bound
  toward either extreme, so `LogitSse`'s evenly-spaced stretch-domain
  bins are *coarser* in probability terms near 0.5 and *finer* near 0/1
  than `Sse`'s own linear spacing — the intended trade.
  `entropy_ladder_h8` (a uniform byte histogram, no cross-byte structure)
  keeps nearly all its bit-tree node probabilities clustered near 0.5 (an
  iid source gives the mixer no reason to commit toward either extreme at
  any node), so this candidate spends its finer resolution where this
  dataset has no mass and its coarser resolution exactly where all of it
  sits: S1-L4's richness tax, paid here by a bin-spacing change rather
  than an added context axis or expert. The structured/record cases and
  both sealed kinds have many confident, correctly-skewed node
  probabilities (repeated substructure the six experts already predict
  well), where finer resolution near the extremes calibrates real signal
  instead of noise — `x86_dense_code` and `markov_h8_2_trap`'s large
  wins, and `gradient_image`'s (this lead line's own repeat decider since
  S2-R20) largest ideal-cost win to date, are consistent with that
  reading. | Scope, named so a wiring slice does not inherit a false
  claim: every number above is SSE-calibrated ideal cost against
  `SurpriseLogisticMix`'s own shipped mixer, not a real bitstream (S2-L1's
  own warning that a pre-wiring ideal-cost read can diverge from a real
  bitstream's magnitude, though not usually its sign, per S2-A102/
  S2-A105's own real-vs-ideal gap). `stretch_bound` recomputes
  `stretch(MAX_PROBABILITY)` on every `position` call rather than caching
  it; unmeasured cost, a wiring slice's own concern. Accepted, unwired:
  apparatus (`crate::sse::LogitSse`, `literal::SurpriseLogisticMixLogitSse`,
  `Literal::logit_sse_code_bit`/`ideal_cost_bits_logistic_surprise_logit_sse`,
  their unit tests) stays on main per the `compression-experiment` skill;
  the scratch binary is deleted with this verdict. A wiring slice needs
  its own `FORMAT_VERSION` bump (hard rule 5): `LogitSse`'s own
  adaptation is deterministic state both `encode`/`decode` must replay
  identically from coded history, the same reasoning S2-A104's own entry
  gives for why a rate-schedule change is a format change even though no
  frame byte encodes it directly. `research/progress.jsonl` it174.
- S2-A107 | ACCEPTED | Issue #828: one pairing driver,
  `mothergod_bench::literal_pairing`, for every champion-vs-candidate
  ideal-cost measurement over a case's literal sub-stream, so no future
  scratch binary redoes `lz::parse_optimal` plus the replay by hand the way
  S2-A104, S2-R27 and S2-A106 each did. `literal_replay` is the shared
  single-case primitive (parse, walk `Context::after_literal`/`after_copy`,
  price each literal byte through a caller-supplied closure against a fresh
  `Literal`), reused by `tans_literal_measure`'s own champion pricer so the
  walk has a second caller; `train_and_sealed_delta_bpb` runs it over
  `baseline::cases()`'s eleven train cases plus `access_log`/`gradient_image`
  sealed at `sealed_seed(CASE_SEED)`, same length, denominating every delta
  by `CASE_LEN` (never the literal count) per `research/README.md`'s schema,
  taking a fresh pricing closure per case so a candidate needing extra state
  beyond `Literal` itself (a mixer, as `ideal_cost_bits_logistic_surprise`'s
  own signature takes) never carries it across unrelated cases. | A unit
  test prices a 10,000-byte run of one repeated byte (far fewer literals
  than its length) through a champion/candidate pair differing by a fixed
  per-literal cost, and asserts the resulting delta matches the
  length-denominated figure, not the literal-count one it174 (PR #823)
  used; `cargo x check` and the `ratio` baseline gate both clean. | No bpb
  measurement of its own: this is the apparatus the next literal-candidate
  pairing measures through, not an experiment against the champion, so
  `progress.jsonl` records it as `kind: "patch"` with null bpb deltas, same
  as S2-A1. The `compression-experiment` skill's step 4 pointer now names
  this module instead of the issue. `research/progress.jsonl` it175.
- S2-A108 | ACCEPTED | S2-A106's real-wiring slice, closing that entry's own
  remaining scope (`FORMAT_VERSION` 7, ADR-0055):
  `Literal::encode_logit_sse`/`decode_logit_sse` code every candidate except
  `Candidate::Transpose`'s literal sub-stream through
  `SurpriseLogisticMixLogitSse` instead of `SurpriseLogisticMix`, reusing
  `Literal::logit_sse_code_bit` verbatim (S2-A106's own ideal-cost walk, now
  a real coding path) and `Literal::update` exactly as `encode_logistic_
  surprise` does (the six real experts and the rate schedule adapt
  unperturbed, only the calibration table's bin spacing changes). `codec::
  Models` gained a `logit_sse: SurpriseLogisticMixLogitSse` field alongside
  `surprise`; `VecSink`/`StreamingSink`'s shared `LiteralPath` enum (S2-A105's
  three-state version) grew a fourth state, still derived once from the
  declared version so no version can dispatch to more than one mixer.
  `crate::sse::LogitSse` and `literal::SurpriseLogisticMixLogitSse` each
  gained a `try_new` (hard rule 2), mirroring `Sse`'s/`SurpriseLogisticMix`'s
  own. | Measured, real bitstreams (`mothergod::compress`, this run's
  sandbox): `bench/baseline.json`'s 11 fixed train-tier cases, all inside
  `TOLERANCE_BITS` (`baseline_gate check` passes): `base64_wrapped` 0.584640
  -> 0.581600 (-0.003040), `entropy_ladder_h1` 1.261920 -> 1.262880
  (+0.000960), `entropy_ladder_h2` 2.428320 -> 2.428640 (+0.000320),
  `entropy_ladder_h4` 4.475200 -> 4.475680 (+0.000480), `entropy_ladder_h6`
  6.178240 -> 6.178240 (unchanged), `entropy_ladder_h8` 8.000960 -> 8.000960
  (unchanged), `interleaved_audio16` 5.786400 -> 5.785600 (-0.000800),
  `json_records` 0.599040 -> 0.596000 (-0.003040), `markov_h8_2_trap`
  2.428160 -> 2.428640 (+0.000480), `sqlite_like_records` 3.432480 ->
  3.438560 (**+0.006080**, this slice's largest single regression),
  `x86_dense_code` 2.708000 -> 2.704960 (-0.003040); train mean
  **-0.000145 b/B**, a thin net improvement (6 of 11 cases improve, 2 flat,
  3 regress). Sealed-only kinds (`sealed_seed(CASE_SEED)`, same length):
  `access_log` 0.905760 -> 0.904320 (-0.001440), `gradient_image` 5.910720
  -> 5.870400 (**-0.040320**), both improve. Held-out finals, regenerated in
  this PR (`docs/benchmarks/canterbury.md`, `docs/benchmarks/silesia.md`):
  Canterbury aggregate 1.366878 -> 1.365936 b/B (-0.000942, all 11 files
  improve), Silesia aggregate 2.057119 -> 2.056363 b/B (-0.000756, 9 of 12
  files improve, `x-ray` unchanged, `osdb` +0.001636 and `sao` +0.008638
  the two regressions). Corpus policy's
  accept rule (train improvement, no validation regression) passes on every
  tier measured. | Mechanism: matches S2-A106's own ideal-cost reading in
  sign on most cases (`base64_wrapped`, `json_records`, `x86_dense_code`,
  both sealed kinds, both finals all improve as predicted), but not every
  one — `markov_h8_2_trap` flipped from S2-A106's ideal-cost -0.014293 to a
  real +0.000480, and the real win magnitudes run smaller than the
  ideal-cost reading almost everywhere it predicted a large one
  (`x86_dense_code` -0.003040 here vs -0.013571 ideal-cost), the same
  real-bitstream-vs-ideal-cost gap S2-L1 already named and ADR-0052/ADR-0054's
  own wiring slices (S2-A102, S2-A105) each re-confirmed for this mixer
  lineage: an isolated literal-stream pairing does not see the real
  encoder's candidate/window selection and LZ parse interacting with the
  literal model's cost. `gradient_image`'s real delta (-0.040320) lands
  within 0.1% of S2-A106's own ideal-cost prediction (-0.040248), the
  closest real-vs-ideal agreement this mixer lineage's own wiring history
  has measured yet — this lead's deciding sealed case (S2-R20 onward)
  continues to be where the ideal-cost pairing is most trustworthy. New
  golden fixture `tests/golden/v7-lz-repeated-text` (same plaintext as
  `v6-lz-repeated-text`, re-encoded); every version-3 through version-6
  fixture stays committed, decode-only, forever. `research/progress.jsonl`
  it176.
- S2-R28 | REJECTED | New literature idea, not tied to any existing
  standing lead (ROADMAP M3: no standing lead is open, matching S2-A106's
  own framing): the PAQ/lpaq family's own APM usage blends its calibrated
  output with the pre-calibration estimate at a fixed ratio (Mahoney,
  "Adaptive Weighing of Context Models for Lossless Data Compression",
  2005; `lpaq1`'s `APM::pp` returns `(3 * apm_output + raw) / 4` rather
  than the calibrated value alone) so a sparsely-trained bin never fully
  overrides the primary estimate. `crate::sse::Sse`/`LogitSse`
  (`JOURNAL` S1-P1, S2-A106) never took this step: `refine`'s output is
  coded as-is. Hypothesis: blending `SurpriseLogisticMixLogitSse`'s own
  calibrated output with the pre-calibration mix at a fixed 3:1 ratio
  (`BLEND_SSE_WEIGHT = 0.75`, registered before measuring) improves bpb by
  damping an undertrained bin's correction, without regressing the sealed
  set. | Apparatus: `Literal::surprise_code_bit_blended`, a copy of
  `Literal::surprise_code_bit` generic over the same `Calibrate` table,
  except the probability `code_bit` prices/codes is
  `blend_weight.mul_add(refined, (1.0 - blend_weight) * p)` instead of
  `refined` alone; `sse.update` still indexes by the unblended `p`, so the
  calibration table's own fit is unaffected and only the coded value
  changes. `Literal::ideal_cost_bits_logistic_surprise_logit_sse_blended`
  mirrors `ideal_cost_bits_logistic_surprise_logit_sse` exactly, calling
  the blended walk at `BLEND_SSE_WEIGHT` instead. Three unit tests: the
  blend formula's `blend_weight = 1.0` edge case matches the unblended
  champion bit-for-bit; its `blend_weight = 0.0` edge case costs identically
  whether the calibration table is fresh or has been adapted far from
  identity (proving it ignores the table entirely, as the formula implies);
  a finite/positive sanity check on the public entry point. Measured via a
  scratch binary (`bench/src/bin/scratch_sse_blend.rs`, deleted with this
  verdict) that calls `mothergod_bench::literal_pairing::
  train_and_sealed_delta_bpb` (issue #828) rather than a hand-rolled walk:
  `bench::baseline`'s 11 train cases (`CASE_LEN` 50,000, `CASE_SEED`
  0xBA5E11E5BA5E11E5) plus `access_log`/`gradient_image` sealed at
  `sealed_seed(CASE_SEED)`, same length, champion
  `Literal::ideal_cost_bits_logistic_surprise_logit_sse` (S2-A106/S2-A108's
  shipped `FORMAT_VERSION` 7 mixer). | Train mean delta (candidate minus
  champion) **-0.001585 b/B** (sum -0.017431), 5 of 11 improved:
  `entropy_ladder_h8` **-0.031958** (the largest single move),
  `entropy_ladder_h6` -0.017263, `entropy_ladder_h4` -0.007018,
  `sqlite_like_records` -0.004805, `entropy_ladder_h2` -0.001234; 6
  regressed: `interleaved_audio16` **+0.020224**, `markov_h8_2_trap`
  +0.015325, `x86_dense_code` +0.006314, `base64_wrapped` +0.001479,
  `json_records` +0.001319, `entropy_ladder_h1` +0.000185. Sealed: both
  regressed, `access_log` +0.001095, `gradient_image` +0.012965.
  **Rejected**: corpus policy's accept rule needs train improvement *and*
  no validation regression; both sealed cases regress, the same reading
  S2-R1/S2-R3/S2-R6/S2-R7/S2-R27 already applied to a case with an
  improving train mean. | Mechanism: the entropy ladder's higher-entropy
  points improve the most, and by increasing amounts as entropy rises
  (h2 through h8), the opposite pattern from S1-L4's usual richness tax
  and consistent instead with the blend's one literature justification
  landing exactly where it should: a near-uniform iid source keeps the
  mixer's raw `p` close to 0.5 across many distinct tree-position/byte-class
  contexts, so `LogitSse`'s extremes-concentrated bins (S2-A106's own
  design) see comparatively few observations for that central region and
  are prone to noisy, over-committed corrections there, which diluting a
  quarter of the way back toward the raw estimate measurably fixes.
  Every genuinely structured case this crate targets
  (`markov_h8_2_trap`, `json_records`, `base64_wrapped`,
  `interleaved_audio16`, `x86_dense_code`, both sealed kinds) has
  well-trained, confidently-skewed node probabilities exactly where
  `LogitSse`'s own resolution does real calibration work (S2-A108's own
  real-bitstream win read), so diluting an already-correct, well-supported
  correction with a worse, pre-calibration estimate is a straightforward
  tax there: the technique's literature justification (protect against an
  undertrained table) is real only where a table has few observations to
  protect against in the first place, and this crate's tables are already
  dense enough on real/structured data that the dilution cost dominates.
  `gradient_image`'s regression (+0.012965) is the same order of magnitude
  as this lead line's other dampening-shaped rejections (S2-R7's window
  growth, a similarly "protect the general case, cost the specific one"
  trade), not a noise-level move. Candidate code
  (`Literal::surprise_code_bit_blended`,
  `Literal::ideal_cost_bits_logistic_surprise_logit_sse_blended`,
  `BLEND_SSE_WEIGHT`, their three unit tests, and the scratch binary)
  reverted in full per the `compression-experiment` skill's
  delete-rejected-candidate-code rule; `SurpriseLogisticMixLogitSse`/
  `Literal::logit_sse_code_bit`/`ideal_cost_bits_logistic_surprise_logit_sse`
  (S2-A106, shipped at `FORMAT_VERSION` 7 by S2-A108) are unaffected.
  `research/progress.jsonl` it177.
- S2-R29 | REJECTED | New literature idea, not tied to any existing
  standing lead (ROADMAP M3: no standing lead is open). Mahoney's
  `StateMap` (2005, the same paper `crate::sse`'s own module docs already
  cite) gives a lone adaptive counter a count-based learning rate,
  `1 / (count + 1.5)`, instead of a fixed exponential moving average step,
  so a freshly-touched state moves most of the way to its first observed
  outcome while a well-trained one barely moves. `crate::sse::LogitSse`
  never took this step for its own bin update: every bin nudges by the
  identical fixed `LEARNING_RATE` (`1/32`) from its first touch onward.
  Hypothesis: giving `SurpriseLogisticMixLogitSse`'s own `LogitSse` table a
  per-bin visit count and this count-based rate, floored at
  `LEARNING_RATE` once a bin has been visited enough that the formula
  would otherwise fall below it (so the long-run, fully-trained behavior
  is unchanged), improves bpb by letting a freshly-touched bin reach its
  true calibration faster, without regressing the sealed set. | Apparatus:
  `crate::sse::CountedLogitSse` mirrors `LogitSse`'s own shape (same bins,
  reusing `LogitSse::position` directly since only the write-side rate
  changes), adding a per-bin `u32` visit count `nudge_counted` reads
  through `counted_rate`; `literal::SurpriseLogisticMixCountedLogitSse`
  needed no new mixer struct, reusing `SurpriseLogisticMix<C>`'s existing
  `Calibrate` generic (S2-A106's own design). Measured via
  `mothergod_bench::literal_pairing::train_and_sealed_delta_bpb` (issue
  #828) against the shipped champion
  (`Literal::ideal_cost_bits_logistic_surprise_logit_sse`, `FORMAT_VERSION`
  7's real coding path) over `bench::baseline`'s 11 train cases plus the
  two sealed cases (`access_log`, `gradient_image`). | Train mean delta
  **+0.002983 b/B** (a regression, sum +0.032809): 4 of 11 improved
  (`entropy_ladder_h1` -0.000471, `entropy_ladder_h2` -0.000464,
  `markov_h8_2_trap` -0.002076, `json_records` -0.000507), 7 regressed led
  by `entropy_ladder_h8` **+0.011907**, `sqlite_like_records` +0.010374,
  `x86_dense_code` +0.008858, with `entropy_ladder_h6` +0.003073,
  `interleaved_audio16` +0.001565, `entropy_ladder_h4` +0.000417,
  `base64_wrapped` +0.000134 the remainder. Both sealed cases improved:
  `access_log` -0.000902, `gradient_image` **-0.019870**. Rejected: corpus
  policy needs train improvement and no validation regression, and the
  train mean regressed, the same reading S2-R26/S2-R27/S2-R28 already
  applied to an improving-sealed, regressing-train split. | Mechanism: a
  count-based rate trades bias for variance exactly where a fixed rate
  does not. A bin's first touch moves roughly two-thirds of the way to
  one observed outcome (`counted_rate(0)` is `1 / 1.5`, 21x
  `LEARNING_RATE`), a genuine win when early observations are already
  representative of the true rate (`gradient_image`'s smooth structure)
  but a tax when they are not: `entropy_ladder_h8` spreads its mass
  thinly across `bittree::SSE_CONTEXTS`'s many keys inside one
  50,000-byte train slice, so a single unrepresentative early outcome
  commits most of the way toward a wrong calibration before more evidence
  can correct it, the same fast-reaction-misreads-noise failure S2-R26
  diagnosed for the mixer weights' own rate schedule, now reproduced one
  layer over in the SSE table. `sqlite_like_records`/`x86_dense_code`
  regressing too says even record-formatted data's own per-context bin
  visit counts stay low enough at this train slice length for the same
  overshoot to bite; whether a longer real file's denser visit counts
  would flip this is untested (held-out finals never enter the experiment
  loop) and is this lead's own remaining scope if revisited. Candidate
  code (`crate::sse::CountedLogitSse`, `counted_rate`, `nudge_counted`,
  `literal::SurpriseLogisticMixCountedLogitSse`,
  `Literal::ideal_cost_bits_logistic_surprise_counted_logit_sse`, their
  unit tests, and the scratch binary
  `bench/src/bin/scratch_counted_logit_sse.rs`) reverted in full per the
  `compression-experiment` skill's delete-rejected-candidate-code rule.
  `research/progress.jsonl` it178.
- S2-R30 | REJECTED | New literature idea, not tied to any existing
  standing lead (ROADMAP M3: no standing lead is open). Katz backoff
  (1987) / interpolated smoothing (Chen & Goodman, "An Empirical Study of
  Smoothing Techniques for Language Modeling," 1998): a sparse, specific
  estimate is blended with a dense, general one, weighted by how much
  evidence the specific one has, so an undertrained specific model never
  has to stand alone. `SurpriseLogisticMix`'s per-`WEIGHT_CONTEXTS`-key
  weight vector never took this step: each of the 32 keys mixes its six
  experts under its own weight vector alone, from its first gradient
  step. Hypothesis: backing a key's own weight vector off toward one
  globally-shared vector (dot products blended by `confidence =
  min(visits / 1024, 1.0)`, `visits` the key's own gradient-step count,
  the floor registered before measuring) improves bpb by stabilizing a
  key's early, undertrained mix, without regressing the sealed set. |
  Apparatus: `literal::GlobalBlendMix<C>` mirrors `SurpriseLogisticMix<C>`'s
  own shape (same weights/`recent_sq_error`/`baseline_sq_error`/
  calibration table), adding one globally-shared `global_weights:
  [f64; EXPERTS]` and a per-key `visits: Vec<u64>`;
  `Literal::surprise_code_bit_global_blend` mirrors `surprise_code_bit`,
  computing both the key's own dot product and `global_weights`'s dot
  product from the same stretched experts, blending them through
  `blend_dot` at `global_blend_confidence(visits)`, and splitting the
  gradient step across both vectors at the same two weights the blend
  used (`rate * confidence` to the key's own vector, `rate * (1.0 -
  confidence)` to the global one). `Literal::ideal_cost_bits_global_blend`
  mirrors `ideal_cost_bits_logistic_surprise_logit_sse`. Three unit tests:
  `global_blend_confidence`'s own linear rise from 0.0 to 1.0 at the
  registered floor; `blend_dot`'s zero/one/midpoint edge cases against
  hand-computed values; an integration check that pre-seeding every key's
  `visits` past the floor (so `confidence` is 1.0 everywhere and
  `global_weights`'s own coefficient is exactly zero) makes the candidate
  cost identically to the champion over a real byte stream regardless of
  what `global_weights` holds. Measured via
  `mothergod_bench::literal_pairing::train_and_sealed_delta_bpb` (issue
  #828): `bench::baseline`'s 11 train cases (`CASE_LEN` 50,000, `CASE_SEED`
  0xBA5E11E5BA5E11E5) plus `access_log`/`gradient_image` sealed at
  `sealed_seed(CASE_SEED)`, same length, champion
  `Literal::ideal_cost_bits_logistic_surprise_logit_sse` (S2-A106/S2-A108's
  shipped `FORMAT_VERSION` 7 mixer). | Train mean delta (candidate minus
  champion) **+0.000051 b/B** (sum +0.000560), 7 of 11 improved:
  `markov_h8_2_trap` **-0.010985** (the largest single move),
  `base64_wrapped` -0.000796, `entropy_ladder_h8` -0.000720,
  `entropy_ladder_h6` -0.000371, `json_records` -0.000152,
  `entropy_ladder_h2` -0.000071, `entropy_ladder_h1` -0.000007; 4
  regressed: `x86_dense_code` **+0.007541**, `interleaved_audio16`
  +0.004601, `sqlite_like_records` +0.001364, `entropy_ladder_h4`
  +0.000158. Sealed: both improved, `access_log` -0.000514,
  `gradient_image` -0.006896. **Rejected**: corpus policy's accept rule
  needs train improvement; the train mean regressed, the same reading
  S2-R29 already applied to an improving-sealed, regressing-train split. |
  Mechanism: the backoff splits the gradient step itself, not only the
  coded prediction, so a key below the confidence floor learns its own
  weight vector at `rate * confidence < rate`, a fraction of the
  champion's own step size, every node until that key crosses 1024
  visits. On the three worst regressions, all fixed-record/periodic data
  (`x86_dense_code`, `sqlite_like_records`, `interleaved_audio16`), a
  `WEIGHT_CONTEXTS` key repeats on a short, predictable cadence, so every
  key crosses the confidence floor within the case's first few records;
  by the time `confidence` reaches 1.0 and the blend stops touching the
  coded probability, that key's own weight vector has absorbed strictly
  fewer cumulative gradient steps than the champion's equivalent vector
  would have by the same byte, a real adaptation-speed tax the backoff's
  intended benefit (stabilizing early, unreliable predictions) does not
  buy back on data where the early per-key signal was already reliable.
  The improving cases read the inverse: `markov_h8_2_trap`'s uniform
  histogram and the entropy ladder's iid bytes give each key's own early
  mix genuinely unreliable, noisy estimates (S1-L4's richness tax, a
  fresh key's few observations), so borrowing a well-trained global
  estimate during exactly that window is a real win the slower
  own-vector adaptation does not cancel out; both sealed cases
  (`access_log`, `gradient_image`) read the same way, smooth/low-order
  structure rather than sharp periodic record boundaries. Candidate code
  (`literal::GlobalBlendMix`, `GlobalBlendMixLogitSse`,
  `global_blend_confidence`, `blend_dot`,
  `Literal::surprise_code_bit_global_blend`,
  `Literal::ideal_cost_bits_global_blend`, their three unit tests, and the
  scratch binary `bench/src/bin/scratch_global_blend_mix.rs`) reverted in
  full per the `compression-experiment` skill's delete-rejected-candidate-
  code rule. `research/progress.jsonl` it179.
- S2-R31 | REJECTED | Cheap wild swing, not tied to any existing standing
  lead (ROADMAP M3: no standing lead is open). `banks`'s order-2 expert
  masks `(prev1 << 8) | prev2` down to [`ORDER2_BANKS`]'s low 12 bits,
  which keeps all of `prev2` (the byte two back) and only `prev1`'s
  (the immediately preceding byte) low nibble; every other byte-level
  expert (`FAST`/`SLOW`) already keys on `prev1` in full, so the order-2
  expert is the only one carrying any `prev2` signal at all, but no
  entry in this journal had measured whether trading that asymmetry the
  other way, toward `prev1`-recency instead of `prev2`-uniqueness, helps
  or hurts. Hypothesis: swapping the mask so `prev1` keeps full
  resolution and `prev2` is cut to its own low nibble instead reduces
  bpb on data with strong byte-adjacency structure
  (`x86_dense_code`, `sqlite_like_records`, `interleaved_audio16`),
  without regressing the sealed set. | Apparatus: `literal::
  banks_order2_recency` mirrors `banks` with one line changed
  (`((prev2 << 8) | prev1) & (ORDER2_BANKS - 1)` in place of
  `((prev1 << 8) | prev2) & (ORDER2_BANKS - 1)`, same bank range, zero
  memory cost); `Literal::ideal_cost_bits_order2_recency_logit_sse`
  mirrors `Literal::ideal_cost_bits_logistic_surprise_logit_sse`
  (S2-A106/S2-A108's shipped `FORMAT_VERSION` 7 mixer) with its one
  `banks` call swapped for `banks_order2_recency`, everything downstream
  (`surprise_code_bit`, `update`) unchanged. Measured via
  `mothergod_bench::literal_pairing::train_and_sealed_delta_bpb` (issue
  #828): `bench::baseline`'s 11 train cases (`CASE_LEN` 50,000,
  `CASE_SEED` 0xBA5E11E5BA5E11E5) plus `access_log`/`gradient_image`
  sealed at `sealed_seed(CASE_SEED)`, same length, champion
  `Literal::ideal_cost_bits_logistic_surprise_logit_sse`. | Train mean
  delta **+0.057638 b/B** (sum +0.634014), overwhelmingly one case:
  `interleaved_audio16` **+0.632856**, by two orders of magnitude the
  largest single move any entry in this lead line has measured; the
  other 10 train cases stayed within noise (`entropy_ladder_h4`
  +0.000478, `h6` -0.000583, `h8` +0.000232, `json_records` -0.000065,
  `base64_wrapped` +0.000689, `sqlite_like_records` +0.001201,
  `x86_dense_code` -0.000794, `entropy_ladder_h1`/`h2`/`markov_h8_2_trap`
  unchanged to six decimals). Sealed: `access_log` -0.000026 flat,
  `gradient_image` **+0.015378** regressed. **Rejected**: corpus policy's
  accept rule needs train improvement and no validation regression;
  both fail here, independent of each other. | Mechanism: the swap's
  direction was wrong, and `interleaved_audio16`'s own name says why.
  Interleaved multi-channel audio repeats structure at the channel
  stride, not at one byte back: the byte two positions back
  (`prev2`) is the same channel's own preceding sample far more often
  than the immediately preceding byte (`prev1`, usually a different
  channel), so `prev2` in full resolution is exactly the signal this
  expert's shipped masking already protects, and `FAST`/`SLOW` already
  cover `prev1` in full, so trading `prev2`'s resolution away for a
  `prev1` this mixer already has elsewhere is pure loss on this case
  with no offsetting gain, the same "only `prev2`-unique signal is
  worth this expert's own bank" reading the shipped mask already
  encodes, now falsified in the opposite direction rather than merely
  assumed correct. `x86_dense_code`/`sqlite_like_records` moved by far
  less in either direction, consistent with neither having
  `interleaved_audio16`'s strict period-2 structure. Candidate code
  (`literal::banks_order2_recency`,
  `Literal::ideal_cost_bits_order2_recency_logit_sse`, and the scratch
  binary `bench/src/bin/scratch_order2_recency.rs`) reverted in full per
  the `compression-experiment` skill's delete-rejected-candidate-code
  rule. `research/progress.jsonl` it180.
- S2-R32 | REJECTED | Cheap wild swing, not tied to any existing standing
  lead (ROADMAP M3: no standing lead is open). The alignment expert's
  bank index (`ALIGN_BASE + align`) spends its 64-bank budget on 2 bits
  of `position` (stride 4, `position & 3`) and `prev1`'s high nibble in
  full; every other byte-level expert (`FAST`/`SLOW`) already keys on
  `prev1` in full, the same redundant-resolution reading S2-R31 applied
  to the order-2 expert's `prev2`. Hypothesis: trading that redundant
  `prev1` resolution for one more bit of position-stride resolution
  (`position & 7`, stride 8, `prev1 >> 5` instead of `prev1 >> 4`) over
  the identical 64-bank budget reduces bpb on data with 8-byte-or-wider
  periodic structure (`x86_dense_code`, `sqlite_like_records`) without
  regressing the sealed set. | Apparatus: `literal::banks_align_stride8`
  mirrors `banks` with one line changed (`((position & 7) << 3) | (prev1 >>
  5)` in place of `((position & 3) << 4) | (prev1 >> 4)`), same bank
  range, zero added memory; `Literal::ideal_cost_bits_align_stride8_logit_sse`
  mirrors `Literal::ideal_cost_bits_logistic_surprise_logit_sse`
  (S2-A106/S2-A108's shipped `FORMAT_VERSION` 7 mixer) with its one
  `banks` call swapped for `banks_align_stride8`, everything downstream
  (`surprise_code_bit`, `update`) unchanged. Two unit tests for the bank
  function alone (a hand-computed check that every slot but the align one
  matches `banks` exactly; an exhaustive `position`/`prev1` sweep
  confirming the align slot never leaves `[ALIGN_BASE, ALIGN_BASE +
  ALIGN_BANKS)`), one smoke test walking real text through
  `Context::after_literal` confirming both the champion and candidate
  price every byte to a finite, non-negative cost. Measured via
  `mothergod_bench::literal_pairing::train_and_sealed_delta_bpb` (issue
  #828): `bench::baseline`'s 11 train cases (`CASE_LEN` 50,000,
  `CASE_SEED` 0xBA5E11E5BA5E11E5) plus `access_log`/`gradient_image`
  sealed at `sealed_seed(CASE_SEED)`, same length, champion
  `Literal::ideal_cost_bits_logistic_surprise_logit_sse`. | Train mean
  delta **-0.004039 b/B** (sum -0.044426), 5 of 11 improved:
  `x86_dense_code` **-0.056257** the largest single move,
  `sqlite_like_records` -0.019172, `entropy_ladder_h8` -0.000648, `h6`
  -0.000102, `h1` -0.000017; 6 regressed, led by `markov_h8_2_trap`
  **+0.026341**, `interleaved_audio16` +0.004133, `base64_wrapped`
  +0.000609, `json_records` +0.000445, `entropy_ladder_h4` +0.000195,
  `h2` +0.000045. Sealed: `access_log` +0.000230 (flat, within noise),
  `gradient_image` **+0.022731** (regressed). **Rejected**: corpus
  policy's accept rule needs train improvement AND no validation
  regression; the train mean improved but `gradient_image`'s real
  regression fails the rule outright, the same "either side alone is
  sufficient to reject" reading S2-R18/S2-R20/S2-R31 each applied. |
  Mechanism: the swap pays off exactly where a record format has
  genuine stride-8-or-wider periodicity for the extra position bit to
  exploit: `x86_dense_code`'s instruction/struct alignment and
  `sqlite_like_records`'s fixed-width fields both improved by far more
  than any other case moved in either direction, but on data with no
  such structure the sacrificed `prev1` resolution is pure loss, the
  same richness tax S1-L4 names for a context that does not pay for
  itself: `markov_h8_2_trap`'s uniform byte histogram (this run's single
  largest regression) and sealed `gradient_image`'s smooth
  sine-plus-gaussian-noise surface (`bench::gradient_image`'s own module
  doc) have no record-level position structure at all, so the traded
  `prev1` resolution has nothing to buy it back.
  `interleaved_audio16`'s own period-4 channel structure is already
  exactly what the shipped stride-4 mask targets, re-confirming S2-R31's
  reading from the other side: widening to stride-8 only dilutes an
  already-correct fit, a small but consistent regression (+0.004133).
  Candidate code (`literal::banks_align_stride8`,
  `Literal::ideal_cost_bits_align_stride8_logit_sse`, their three unit
  tests, and the scratch binary `bench/src/bin/scratch_align_stride8.rs`)
  reverted in full per the `compression-experiment` skill's
  delete-rejected-candidate-code rule. `research/progress.jsonl` it181.
- S2-R33 | REJECTED | S1-P8's own remaining-scope note's second branch,
  promoted (ROADMAP M3): "the full GLN gating architecture this lead
  names, whose gate is exactly the per-context trust a single global
  rate cannot express" (GLN-style gating, 2026 AIT Challenge entries,
  this lead's own cited source). [`SurpriseLogisticMix`] (S2-A104/
  S2-A105) already took that note's first branch, a rate *rule*; this
  candidate takes the gating branch's smallest testable slice: one
  shared `recent_sq_error`/`baseline_sq_error` pair per `WEIGHT_CONTEXTS`
  key becomes six, one per expert, each read against that expert's OWN
  prediction (`squash(stretched[expert])`) rather than the mix's blended
  one, so each of the six weights in a key's vector gets its own
  [`surprise_rate`]-derived step size instead of sharing one. The
  gradient term itself (`rate * error * stretched[expert]`, `error`
  still the mix's) is untouched; only the rate scaling it varies per
  expert now. Hypothesis: letting an unreliable expert's own weight
  adapt cautiously while a reliable one in the same context keeps
  moving at full speed reduces bpb on data where the six experts'
  reliability genuinely differs by context, without regressing the
  sealed set. | Apparatus: `literal::GatedSurpriseLogisticMix<C>` mirrors
  `SurpriseLogisticMix<C>` with `recent_sq_error`/`baseline_sq_error`
  widened from `Vec<f64>` to `Vec<[f64; EXPERTS]>`;
  `gated_logistic_gradient_step` takes one rate per expert instead of
  `logistic_gradient_step`'s one shared rate (and collapses to it
  exactly under a uniform rate vector, pinned by a unit test);
  `gated_error_tracking_step` advances each expert's own EMA pair from
  that expert's own error, mirroring `surprise_error_tracking_step`;
  `Literal::gated_surprise_code_bit`/`ideal_cost_bits_gated_surprise_logit_sse`
  mirror `surprise_code_bit`/`ideal_cost_bits_logistic_surprise_logit_sse`
  exactly except for reading/writing the per-expert state.
  `GatedSurpriseLogisticMixLogitSse` pairs the candidate with
  `SurpriseLogisticMixLogitSse`'s own champion calibration
  (`crate::sse::LogitSse`), so the comparison isolates gating from bin
  spacing. Six unit tests: the gradient step against hand-computed
  deltas (plus the uniform-rate-equals-champion check above); the
  error-tracking step reading two experts with different stretches to
  different error trajectories from the identical bit; fresh-state
  construction; a finite/non-negative pricing smoke test; a
  near-identical-at-the-first-byte, free-to-diverge-after divergence
  check against the champion, the same shape S2-A106's own champion-vs-
  candidate test uses. Measured via
  `mothergod_bench::literal_pairing::train_and_sealed_delta_bpb` (issue
  #828): `bench::baseline`'s 11 train cases (`CASE_LEN` 50,000,
  `CASE_SEED` 0xBA5E11E5BA5E11E5) plus `access_log`/`gradient_image`
  sealed at `sealed_seed(CASE_SEED)`, same length, champion
  `Literal::ideal_cost_bits_logistic_surprise_logit_sse`. | Train mean
  delta **+0.000027 b/B** (sum +0.000293), nearly flat either way: 4 of
  11 improved (`entropy_ladder_h8` -0.000144, `markov_h8_2_trap`
  -0.000059, `entropy_ladder_h1` -0.000047, `h6` -0.000026), 7 regressed,
  led by `interleaved_audio16` **+0.000221**, `sqlite_like_records`
  +0.000152, `x86_dense_code` +0.000140, with `entropy_ladder_h4`
  +0.000030, `h2` +0.000006, `json_records` +0.000004, `base64_wrapped`
  +0.000018. Sealed: both improved, `access_log` -0.000020,
  `gradient_image` -0.000559. **Rejected**: corpus policy's accept rule
  needs train improvement AND no validation regression; the train mean
  regressed, the same improving-sealed/regressing-train split S2-R29 and
  S2-R30 already applied this reading to, now at a smaller magnitude
  than either. | Mechanism: the three cases that regressed most
  (`interleaved_audio16`, `sqlite_like_records`, `x86_dense_code`) are
  the same fixed-record/periodic trio S2-R25's own entry named as this
  mixer's biggest train win, because several experts agree there and the
  mix compounds that agreement. Gating each weight's step size by that
  expert's own solo prediction accuracy judges experts on the wrong
  axis: an expert can be a weak standalone predictor yet a valuable
  contributor to the mix precisely because it agrees with others on the
  cases that matter, and this candidate throttles exactly that expert's
  own adaptation on no evidence beyond its own isolated error, which the
  shared-rate champion never penalized. The improving cases are all
  near-memoryless (the entropy ladder, `markov_h8_2_trap`): with little
  real structure for any expert to be confidently right or wrong about,
  splitting the trust signal six ways costs nothing and the extra
  granularity occasionally helps by luck, consistent with how small
  every delta here is next to this lead's earlier slices. Candidate code
  (`literal::GatedSurpriseLogisticMix`, `GatedSurpriseLogisticMixLogitSse`,
  `gated_logistic_gradient_step`, `gated_error_tracking_step`,
  `Literal::gated_surprise_code_bit`/`ideal_cost_bits_gated_surprise_logit_sse`,
  their six unit tests, and the scratch binary
  `bench/src/bin/scratch_gated_surprise_mix.rs`) reverted in full per the
  `compression-experiment` skill's delete-rejected-candidate-code rule.
  `research/progress.jsonl` it182. What remains of S1-P8's gating branch
  after this slice is deeper than a rate tweak: real GLN-style gating on
  which expert's signal counts, not merely how fast one shared weight
  set moves; a literature idea or a cheap wild swing is the next pick
  either way (ROADMAP M3).
- S2-A109 | ACCEPTED, unwired | New literature idea, not tied to any
  existing standing lead (ROADMAP M3: no standing lead is open), and a
  different stage than every S2-R2x/S2-R3x slice on this lead's own list:
  the length model, not the literal mixer. LZMA (7-Zip's own
  `lzma-specification.txt`) codes match lengths and repeated-offset
  lengths through two independent coders (`LenCoder`/`RepLenCoder`),
  never one shared table. `Models::length` (`src/codec.rs`) is one
  order-0 [`Model`] shared by every `Token::Match` and `Token::Rep`
  length regardless of which kind produced it, unconditioned since
  `S2-D2`'s own wiring. Hypothesis: a cached distance's length tends to
  come from a different distribution than a freshly found one (repeat
  offsets recur in tight, short copies; fresh matches span whatever the
  dictionary happens to offer), so splitting the shared model in two,
  selected by which kind is being priced, improves bpb without
  regressing the sealed set. | Apparatus: `LengthSplitState`
  (`src/codec.rs`) holds two `Model`s (`match_length`, `rep_length`),
  both sized `lz::LENGTH_BUCKETS`, same construction as `Models::length`;
  `LengthSplitSink` is a `TokenSink` mirroring `CostSink` for every field
  except `length`, which prices the baseline side through the shared
  `models.length` (unchanged) and the candidate side through whichever of
  `LengthSplitState`'s two models matches the copy kind its own `flag`
  call most recently recorded (`walk_tokens` always calls `flag`
  immediately before `length` for both `Token::Match` and `Token::Rep`,
  so the recorded kind is never `Literal` by the time `length` reads it).
  `ideal_cost_bits_length_split_experiment` walks one real
  `lz::parse_optimal` token stream and returns `(baseline_bits,
  candidate_bits)`, the same before-wiring shape
  `ideal_cost_bits_ppm_expert_experiment` (S2-A100) already established
  for a whole-codec (not literal-substream) paired measurement. One unit
  test: a mixed buffer of literals, fresh matches, and rep matches prices
  finitely on both sides. Measured with a throwaway (uncommitted) scratch
  binary, `bench/src/bin/scratch_length_split.rs`, over
  `bench::baseline`'s 11 train cases (`CASE_LEN` 50,000, `CASE_SEED`
  0xBA5E11E5BA5E11E5) plus `access_log`/`gradient_image` sealed at
  `sealed_seed(CASE_SEED)`, same length, dividing each case's delta by
  `data.len()` (`research/README.md`'s schema), against the real
  `encode_tokens`/`CostSink` baseline (`models.length`, unconditioned).
  Unlike every S1-P2/S1-P3/S1-P8 additive-literal-expert slice, this
  candidate's ideal-cost pricer (`ideal_cost_bucketed`) is the exact
  function the real bitstream path (`encode_bucketed`) already prices
  through for length/offset: there is no SSE calibration stage between
  them the way `S2-R19` found missing for the PPM expert, so this
  measurement is not subject to that same ideal-cost/real-bitstream gap.
  | Train mean **-0.002514 b/B** (sum -0.027656), 7 of 11 improved:
  `sqlite_like_records` **-0.015901** the largest single move by a wide
  margin, `markov_h8_2_trap` -0.004136, `json_records` -0.002609,
  `base64_wrapped` -0.002560, `entropy_ladder_h2` -0.001255,
  `x86_dense_code` -0.000921, `entropy_ladder_h1` -0.000677; 3 regressed,
  all an order of magnitude smaller than the smallest improvement:
  `interleaved_audio16` +0.000173, `entropy_ladder_h4` +0.000129,
  `entropy_ladder_h6` +0.000100; `entropy_ladder_h8` exactly **0.000000**
  (iid 8-bit-entropy data has no profitable match at this length, so
  `lz::parse_optimal` emits no `Match`/`Rep` tokens at all, and neither
  side's length model is ever touched). Sealed: `access_log` **-0.000768**
  improved, `gradient_image` exactly **0.000000** (flat, not a
  regression). Corpus policy's accept rule (train improvement AND no
  validation regression) passes outright. **Accepted.** Mechanism:
  record-structured and text-record formats (`sqlite_like_records`'s
  fixed-width fields, `json_records`, `base64_wrapped`'s decoded
  payload) carry exactly the asymmetry LZMA's own two-coder design
  assumes — a rep token re-uses a very recently proven-good distance,
  typically for a short, specific run (padding, a repeated delimiter, a
  field reused verbatim), while a fresh match's length reflects whatever
  the dictionary happens to offer at a newly found distance, a wider and
  differently shaped distribution; conflating both into one adaptive
  table taxes each with the other's statistics, and `sqlite_like_records`
  both being this corpus's most rep-heavy generator and this slice's
  largest win is not a coincidence. The three regressions are all
  near-memoryless or thinly structured at this train slice's length
  (the entropy ladder, `interleaved_audio16`'s fixed period), where
  splitting one already-small sample of length observations into two
  smaller ones costs real bias/variance (S1-L4's richness tax) with no
  genuine distributional difference to recover it — consistent with
  every regression here being far smaller than the smallest win.
  Remaining scope: the real-bitstream wiring slice — splitting
  `Models::length` into `length_match`/`length_rep` inside `encode_tokens`/
  `decode`, a `FORMAT_VERSION` bump and ADR (model semantics visible in
  the bitstream, CLAUDE.md hard rule 5), decode support for every earlier
  version, and a real-bitstream measurement, the same shape S1-P3's own
  `PpmExpertState` (S2-A100) is still waiting on. Apparatus
  (`LengthSplitState`, `LengthSplitSink`,
  `ideal_cost_bits_length_split_experiment`, its unit test) stays on
  `main`, unwired, per the `compression-experiment` skill; the scratch
  binary is deleted, its numbers recorded here. `research/progress.jsonl`
  it183.
- S2-A110 | ACCEPTED | S2-A109's real-wiring slice, closing that entry's
  own remaining scope (`FORMAT_VERSION` 8, ADR-0057): `codec::Models`
  gained `length_match`/`length_rep` fields alongside the existing shared
  `length` (kept for decoding pre-version-8 frames); `TokenSink::length`
  gained a `kind: FlagKind` parameter threaded by `walk_tokens` from the
  `Token::Match`/`Token::Rep` arm it already matches on, so `EncodeSink`
  and `codec::CostSink` pick `length_match`/`length_rep` by kind
  unconditionally (compression always targets the newest version);
  `decode_tokens` gained a `length_split: bool` parameter instead of
  promoting `length` into `DecodeSink` (`offset`/`slot` are not
  version-gated either, so only `length`'s own two call sites needed the
  branch), computed once per frame as `version >=
  LENGTH_SPLIT_MIN_VERSION` by both `decode` and
  `decode_undoable_streaming`, mirroring `LiteralPath::for_version`'s own
  once-per-frame read. Unlike every literal-mixer version gate, this one
  carries no `Candidate::Transpose` carve-out: the length symbol sits
  outside the literal sub-stream those gates cover. | Measured, real
  bitstreams (`mothergod::compress`, this run's sandbox):
  `bench/baseline.json`'s 11 fixed train-tier cases, none regress
  (`baseline_gate check` passes): `entropy_ladder_h1` 1.262880 ->
  1.262080 (-0.000800), `entropy_ladder_h2` 2.428640 -> 2.427360
  (-0.001280), `entropy_ladder_h4` 4.475680 -> 4.475840 (+0.000160),
  `entropy_ladder_h6` 6.178240 -> 6.178240 (unchanged), `entropy_ladder_h8`
  8.000960 -> 8.000960 (unchanged), `markov_h8_2_trap` 2.428640 ->
  2.427360 (-0.001280), `json_records` 0.596000 -> 0.593440 (-0.002560),
  `base64_wrapped` 0.581600 -> 0.579040 (-0.002560), `interleaved_audio16`
  5.785600 -> 5.785760 (+0.000160), `sqlite_like_records` 3.438560 ->
  3.438560 (unchanged), `x86_dense_code` 2.704960 -> 2.705120 (+0.000160);
  train mean **-0.000727 b/B** (sum -0.008000), 5 of 11 improved, 3
  regressed (each the same tiny +0.000160), 3 unchanged. Sealed-only
  kinds (`sealed_seed(CASE_SEED)`, same length): `access_log` 0.904320 ->
  0.903680 (-0.000640) improved, `gradient_image` 5.870400 -> 5.870400
  (unchanged, not a regression). Corpus policy's accept rule (train
  improvement, no validation regression) passes. | Mechanism: the real
  improvement runs far smaller than S2-A109's own ideal-cost pairing
  predicted (train mean -0.002514, `sqlite_like_records` -0.015901 the
  largest single predicted move, flat here instead) — `codec::encode`'s
  own filter trial (`filters::select::pick`) runs `lz::parse_optimal`
  against the *filtered* byte stream (confirmed: `sqlite_like_records`'s
  real frame selects `Candidate::Delta`, kind byte 1, while raw
  `lz::parse_optimal(data)` on the *unfiltered* bytes — what S2-A109's
  ideal-cost pairing walked — found 971 match and 3,636 rep tokens over
  that same input), so the real encoder's match/rep structure for a named
  case differs from what the ideal-cost pairing measured on raw input,
  the same real-bitstream-vs-ideal-cost gap ADR-0052's own wiring slice
  (S2-A102) already documented once for the literal mixer: an ideal-cost
  pairing measures a model in isolation, a wiring slice measures it
  inside the whole encoder's own candidate/parse selection. New golden
  fixture `tests/golden/v8-lz-repeated-text` (same plaintext as
  `v5-lz-repeated-text`, re-encoded); every version-3 through version-7
  fixture stays committed, decode-only, forever. Superseded apparatus
  (`LengthSplitState`, `LengthSplitSink`,
  `ideal_cost_bits_length_split_experiment`, its unit test) deleted in
  this same PR per the `compression-experiment` skill's wiring-slice
  rule; two new tests (`length_split_is_gated_on_version_alone`,
  `length_match_and_rep_models_adapt_independently`) replace it.
  `research/progress.jsonl` it184.
- S2-A111 | ACCEPTED, unwired | S2-A109/S2-A110 closed the length-model
  split; this candidate is the same literature source's other axis, not
  a variant of it. LZMA (`lzma-specification.txt`) prices a match's
  distance slot through one of four independent probability trees
  selected by `len_to_pos_state`, a coarse bucket of the match's own
  length. `Models::offset` (`src/codec.rs`) has been one shared,
  unconditioned `Model` since `S2-D2`'s own wiring, coding every
  `Token::Match`'s distance regardless of that match's own length
  (`Token::Rep` never reaches `offset` at all — a repeat prices through
  `models.slot` instead, choosing which cached distance to reuse, never
  a fresh one). Hypothesis: a short match's distance and a long match's
  distance come from measurably different populations (a short copy is
  more likely an incidental near-range coincidence an optimal parse took
  because it was locally cheap; a long one more likely a genuine
  structural recurrence reaching deliberately further back), so
  splitting `Models::offset` by the triggering match's own length state
  improves bpb without regressing the sealed set. | Apparatus:
  `OffsetLenSplitState` (`src/codec.rs`) holds four `Model`s, each sized
  `lz::OFFSET_BUCKETS`, same construction as `Models::offset`;
  `offset_len_state` adapts LZMA's own `len_to_pos_state` formula to
  this crate's `lz::MIN_MATCH_LEN` floor (4, not LZMA's 2): the first
  four match lengths each get their own state, every longer length
  saturates into the last one (made `pub(crate)` for this slice, same
  single-source-of-truth reasoning `LENGTH_BUCKETS`/`OFFSET_BUCKETS`
  already give). `OffsetLenSplitSink` is a `TokenSink` mirroring
  `CostSink` for every field except `offset`, which prices the baseline
  side through the shared `models.offset` (unchanged) and the candidate
  side through whichever of `OffsetLenSplitState`'s four models
  `offset_len_state` selects from the match length `length` most
  recently recorded (`walk_tokens` only ever calls `offset` immediately
  after `length` for a `Token::Match`, never for a `Token::Rep`, so the
  recorded length is always current by the time `offset` reads it).
  `ideal_cost_bits_offset_length_split_experiment` walks one real
  `lz::parse_optimal` token stream and returns `(baseline_bits,
  candidate_bits)`, the same before-wiring shape
  `ideal_cost_bits_length_split_experiment` (S2-A109) established. Two
  unit tests: a mixed buffer of literals, short fresh matches, and one
  long fresh match at a second distance prices finitely on both sides;
  `offset_len_state` saturates (does not panic) on a length far past the
  fourth state. Measured with a throwaway (uncommitted) scratch binary,
  `bench/src/bin/scratch_offset_length_split.rs`, over `bench::baseline`'s
  11 train cases (`CASE_LEN` 50,000, `CASE_SEED` 0xBA5E11E5BA5E11E5) plus
  `access_log`/`gradient_image` sealed at `sealed_seed(CASE_SEED)`, same
  length, dividing each case's delta by `data.len()`, against the real
  `encode_tokens`/`CostSink` baseline (`models.offset`, unconditioned).
  Like S2-A109, this candidate's ideal-cost pricer (`ideal_cost_bucketed`)
  is the exact function the real bitstream path (`encode_bucketed`)
  already prices offsets through: no SSE calibration stage sits between
  them, so this measurement is not subject to the real-bitstream/ideal-
  cost gap S2-A110 diagnosed for the length split. | Train mean
  **-0.003526 b/B** (sum -0.038784), 10 of 11 improved:
  `x86_dense_code` **-0.016795** the largest single move,
  `entropy_ladder_h4` -0.009319, `access_log`-adjacent `markov_h8_2_trap`
  -0.004742, `entropy_ladder_h2` -0.003627, `base64_wrapped` -0.002171,
  `json_records` -0.001068, `sqlite_like_records` -0.000581,
  `entropy_ladder_h6` -0.000321, `interleaved_audio16` -0.000141,
  `entropy_ladder_h1` -0.000019; the eleventh, `entropy_ladder_h8`,
  exactly **0.000000** (iid 8-bit-entropy data profits from no match at
  all, the same floor S2-A109 hit). No case regressed. Sealed:
  `access_log` **-0.009795** improved (this lead's largest sealed move of
  any slice since S2-A109/S2-A110), `gradient_image` **-0.000289**
  improved. Corpus policy's accept rule (train improvement AND no
  validation regression) passes outright, and unlike S2-A109 every
  single measured case moved the same direction or stayed flat.
  **Accepted.** Mechanism: `x86_dense_code`'s own structure (opcode
  sequences with a handful of characteristic operand-length classes) is
  exactly the kind of length-correlated-distance structure
  `len_to_pos_state` was designed for, and its being this slice's largest
  win is not a coincidence; `access_log`'s short, line-anchored repeats
  (IP octets, timestamp fields) separating cleanly from its occasional
  longer structural recurrences explains the sealed set's own biggest
  move. No case shows the entropy-ladder/periodic-data tax S2-R15 and
  several S1-P8 slices paid for splitting a model that had nothing to
  split on: the length state captures real structure in every tested
  case, including the iid ladder, where it simply never fires (no match
  tokens to split). Remaining scope: the real-bitstream wiring slice —
  splitting `Models::offset` into four length-state-keyed models inside
  `encode_tokens`/`decode`, a `FORMAT_VERSION` bump and ADR (model
  semantics visible in the bitstream, CLAUDE.md hard rule 5), decode
  support for every earlier version, and a real-bitstream measurement,
  the same shape S2-A109's own remaining scope named before S2-A110
  closed it. Apparatus (`OffsetLenSplitState`, `OffsetLenSplitSink`,
  `ideal_cost_bits_offset_length_split_experiment`, its two unit tests,
  `lz::MIN_MATCH_LEN`'s visibility bump) stays on `main`, unwired, per
  the `compression-experiment` skill; the scratch binary is deleted, its
  numbers recorded here. `research/progress.jsonl` it185.
- S2-A112 | ACCEPTED | S2-A111's real-wiring slice, closing that entry's
  own remaining scope (`FORMAT_VERSION` 9, ADR-0058): `codec::Models`
  gained an `offset_len` field (`[Model; OFFSET_LEN_STATES]`, 4 entries)
  alongside the existing shared `offset` (kept for decoding pre-version-9
  frames); `TokenSink::offset` gained a `len: u32` parameter threaded by
  `walk_tokens` from the `Token::Match` arm's own already-destructured
  length (the same binding `TokenSink::length` already receives), so
  `EncodeSink`/`CostSink`/`PairedTokenSink` pick `offset_len[offset_len_state(len)]`
  unconditionally; `decode_tokens` gained an `offset_split: bool` field
  (bundled with the existing `length_split: bool` into one `DecodeGates`
  struct, since an eighth plain `bool` parameter tripped
  `clippy::too_many_arguments`), computed once per frame as `version >=
  OFFSET_LEN_SPLIT_MIN_VERSION` by both `decode` and
  `decode_undoable_streaming`, mirroring `LiteralPath::for_version`'s own
  once-per-frame read. `OFFSET_LEN_STATES`/`offset_len_state` move from
  the deleted experiment apparatus into real plumbing unchanged. | Measured,
  real bitstreams (`mothergod::compress`, this run's sandbox):
  `bench/baseline.json`'s 11 fixed train-tier cases, none regress
  (`baseline_gate check` passes against the unchanged committed baseline):
  `base64_wrapped` 0.579040 -> 0.576960 (-0.002080), `entropy_ladder_h1`
  1.262080 -> 1.262080 (unchanged), `entropy_ladder_h2` 2.427360 ->
  2.423680 (-0.003680), `entropy_ladder_h4` 4.475840 -> 4.466400
  (-0.009440), `entropy_ladder_h6` 6.178240 -> 6.178080 (-0.000160),
  `entropy_ladder_h8` 8.000960 -> 8.000960 (unchanged, iid data has no
  match tokens to split), `interleaved_audio16` 5.785760 -> 5.785600
  (-0.000160), `json_records` 0.593440 -> 0.592320 (-0.001120),
  `markov_h8_2_trap` 2.427360 -> 2.424000 (-0.003360), `sqlite_like_records`
  3.438560 -> 3.438560 (unchanged), `x86_dense_code` 2.705120 -> 2.693920
  (-0.011200); train mean **-0.002836 b/B** (sum -0.031200), every one of
  the 11 cases improved or stayed flat, **none regressed**. Sealed-only
  kinds (`sealed_seed(CASE_SEED)`, same length): `access_log` 0.903680 ->
  0.893760 (**-0.009920**) improved, `gradient_image` 5.870400 -> 5.870080
  (**-0.000320**) improved. Corpus policy's accept rule (train improvement,
  no validation regression) passes outright. | Mechanism: unlike S2-A109/
  S2-A110's length split, the real improvement here tracks S2-A111's own
  ideal-cost prediction fairly closely instead of mostly evaporating:
  `x86_dense_code`'s real -0.011200 against its predicted -0.016795 (same
  direction, about two-thirds the magnitude) is the clearest case, and
  every other case's sign matches its ideal-cost prediction too. The
  offset symbol is priced through `ideal_cost_bucketed`/`encode_bucketed`
  identically in both the ideal-cost pairing and the real encoder, with no
  SSE-calibration stage or filtered-vs-raw parse mismatch between them,
  the same reasons S2-A111's own entry gave for expecting a tighter
  real/ideal correspondence than the length split got, now confirmed
  real-bitstream side. New golden fixture `tests/golden/v9-lz-repeated-text`
  (same plaintext as `v8-lz-repeated-text`, re-encoded, same
  `Candidate::Delta` selection); every version-3 through version-8 fixture
  stays committed, decode-only, forever. Superseded apparatus
  (`OffsetLenSplitState`, `OffsetLenSplitSink`,
  `ideal_cost_bits_offset_length_split_experiment`, its two unit tests)
  deleted in this same PR per the `compression-experiment` skill's
  wiring-slice rule; three tests replace it:
  `offset_length_split_is_gated_on_version_alone`,
  `offset_models_adapt_independently_by_length_state`, and
  `offset_len_state_saturates_on_a_long_match` (the deleted module's own
  saturation test, carried over unchanged). `bench/baseline.json` and
  `docs/benchmarks/{canterbury,silesia}.md` are deliberately left
  unregenerated this time (a departure from S2-A110's own precedent):
  `baseline_gate check` passes clean against the *unchanged* committed
  baseline (every real delta above sits far inside `TOLERANCE_BITS`,
  0.02 b/B), and writing fresh numbers would retire both finals reports'
  embedded fingerprint, forcing a same-PR regeneration of both
  (`bench/src/bin/baseline_gate.rs`, issue #327); `silesia_report` fetched
  cleanly from this run's sandbox (hash-verified against
  `bench/corpus.toml`'s pin), but `corpus.canterbury.ac.nz` answered every
  attempt with HTTP 403 regardless of retry or user agent, with general
  internet egress otherwise confirmed working. Refreshing the committed
  ratio numbers and both finals reports together is named follow-up work
  for a session whose network reaches both hosts. `research/progress.jsonl`
  it186.
- S2-R34 | REJECTED | New literature idea, not tied to any standing lead
  (ROADMAP M3: none open), and a different stage than S2-A109 through
  S2-A112: the flag symbol, conditioned on the *previous* token's kind,
  not a copy's own length. LZMA (`lzma-specification.txt`) prices its
  is-match/is-rep decisions through a `state` whose coarsest axis is
  literal-last versus match-last versus rep-last. `Models::flag`
  (`src/codec.rs`) has been two tables keyed by `Context::after_copy`
  since `S2-D2`'s own wiring: a post-`Match` and a post-`Rep` position
  share one table. Hypothesis: those two positions are different
  populations for what comes next, so keying the flag on the previous
  token's own `FlagKind` (three tables, start state `Literal`, matching
  `Context::default().after_copy == false`) improves train bpb, largest
  on rep-heavy cases, exactly 0.0 on `entropy_ladder_h8`, no sealed
  regression. `Context::after_copy` itself was left alone: the literal
  mixer reads it too. | Apparatus: a paired `TokenSink` tracking the
  previous `FlagKind` itself (no `walk_tokens` change), baseline half
  through `price_flag` and bit-identical to `ideal_cost_bits`, candidate
  flag through its own three fresh tables, every other field priced
  identically on both halves; an `ideal_cost_bits_*_experiment(data) ->
  (baseline_bits, candidate_bits)` entry point over one raw
  `lz::parse_optimal` token stream; a throwaway scratch binary over
  `bench::baseline`'s 11 train cases (`CASE_LEN` 50,000, `CASE_SEED`
  0xBA5E11E5BA5E11E5) plus `access_log`/`gradient_image` at
  `sealed_seed(CASE_SEED)`, same length, each delta divided by
  `data.len()`. Ideal cost, not real bitstreams. | Train mean
  **-0.000876 b/B** (sum -0.009639), but carried by one case:
  `sqlite_like_records` **-0.010565**; 9 of the other 10 regressed, all
  small (`markov_h8_2_trap` +0.000241, `json_records` +0.000172,
  `base64_wrapped` +0.000168, `entropy_ladder_h1` +0.000119,
  `entropy_ladder_h2` +0.000104, `interleaved_audio16` +0.000055,
  `entropy_ladder_h6` +0.000034, `x86_dense_code` +0.000021,
  `entropy_ladder_h4` +0.000012); `entropy_ladder_h8` exactly 0.000000.
  Sealed: `access_log` **+0.000140 regressed**, `gradient_image` exactly
  0.000000 (its parse emits no `Rep` at all, so the post-`Match` table
  replays `models.flag[1]` exactly). Corpus policy: validation
  regression, **rejected**. Mechanism, from the parse's own token
  transition counts (rows previous kind L/M/R, columns next kind):
  `sqlite_like_records` is the one case whose post-copy rows genuinely
  differ, post-`Match` [965, 1, 5] almost always a literal, post-`Rep`
  [2244, 539, 852] chaining reps and fresh matches, and the shared table
  had been averaging the two. Everywhere else the post-`Rep` row is
  either tiny (`x86_dense_code` 93 events, `access_log` 152,
  `markov_h8_2_trap` 272) or shaped like the post-`Match` row
  (`json_records` post-`Match` [382, 16, 17], post-`Rep` [1372, 70, 40],
  both overwhelmingly literal), so the split buys no information and
  pays a second fresh table's learning cost: S1-L4's richness tax, at
  this slice's scale. The one win is also suspect for the real encoder:
  S2-A110 found `sqlite_like_records`'s real frame selects
  `Candidate::Delta`, whose parse is not the raw one measured here.
  Revisit only with a candidate that does not pay a fresh table where
  reps are rare (e.g. a post-`Rep` table that starts from or mixes with
  the shared post-copy one), or at slice sizes where the post-`Rep` row
  is well populated. Apparatus (sink, experiment entry point, its unit
  tests, scratch binary) deleted in the same PR; this entry is the only
  trace. `research/progress.jsonl` it187.
- S2-A113 | ACCEPTED | Issue #907: the SPEED floor gets a check. Capability
  patch, no codec change. `mothergod_bench::speed` measures single-thread
  decode time over `baseline::cases()` (each case compressed once outside the
  timer, decoded five times, minimum kept) and divides decode seconds per
  byte by the seconds per step of a fixed dependent-load calibration kernel
  run in the same process, so a CPU that is slower by some factor scales both
  terms and the cost, calibration steps per decoded byte, stays put. The
  curator's objection to a raw MB/s floor was this: the CI pool spans at
  least 1.2 to 1.7 MB/s on near-identical code, so a fixed number measures
  the runner lottery. `baseline_gate check` fails when the cost exceeds
  `speed::BASELINE_DECODE_COST` by `speed::MAX_SLOWDOWN`, and prints the CPU
  model beside every cost. Measured on `baseline::cases()`: five runs on an
  Intel Xeon Platinum 8573C span cost 116.9 to 121.1 (raw decode 1.328 to
  1.362 MB/s over eight rounds), eight runs on an AMD EPYC 7763 span 102.98
  to 130.13, so the worst run on record is +8.4% over the baseline 120 and
  the constant transfers across those two CPUs. **Not measured:** the
  pool's other CPU models (EPYC 9V74, 9V45). The 25% margin is wide on
  purpose and provisional; the CI logs now carry the CPU and cost of every
  PR, and the margin tightens from that spread. **Not a Silesia floor:** the gate cases
  decode at about 1.3 MB/s while Silesia's twelve files span 0.25 to 6.6
  (`docs/benchmarks/silesia.md`), so no hermetic case maps to "1 MB/s on
  Silesia" and none is claimed; the gate is a ratchet that makes every
  slowdown past the margin an explicit, explained constant change. Silesia
  encode is 0.02 to 0.1 MB/s, so a same-runner Silesia-versus-gate mapping
  was not attempted in this run. Also corrected: ROADMAP M5 and #907 quote
  Silesia decode falling 1.88 to 1.215 MB/s as one series, but the CPU
  changed between those snapshots; the same-CPU pairs are EPYC 9V74
  1.879 to 1.338 and EPYC 7763 1.331 to 1.215. Slices record encode and
  decode MB/s deltas from now on (`research/README.md`).
  `research/progress.jsonl` it188.
- S2-A114 | ACCEPTED, unwired | New literature idea, not tied to any
  standing lead (ROADMAP M3: none open). `encode_bucketed` sends a
  length's or distance's bits below its `lz::bucket` raw, so a value in
  bucket `b` always pays exactly `b` flat bits however predictable it is.
  LZMA (`lzma-specification.txt`) models those bits: every length bit
  through per-`posState` trees, a distance's bits below its slot through
  reverse trees (all of them under 128, the low four "align" bits above).
  Nothing in this journal had tested modeling them. Hypothesis
  (`RESIDUAL_MODELED_BITS` = 4 registered before measuring, never
  swept): coding the top four residual bits of every bucketed length and
  distance through an adaptive binary tree per (bucket model, bucket),
  the rest raw, lowers whole-codec ideal cost on train, most on record
  data whose copies repeat exact lengths and distances, with no sealed
  regression. | Apparatus: `codec::ResidualTree` (one `Model::new(2)`
  per tree node, `1 << RESIDUAL_MODELED_BITS` nodes per bucket), one
  tree beside each shipped bucket model (`length_match`, `length_rep`,
  the four `offset_len`), a paired `TokenSink` where each bucket symbol
  updates the shipped model once and only the residual differs (raw on
  the baseline half, tree on the candidate half), and
  `ideal_cost_bits_residual_tree_experiment`. Unlike S2-A109/S2-A111, it
  prices the token stream of the filter `encode` actually selects, not
  the raw parse, closing the gap S2-A110 diagnosed. Its baseline half
  equals `ideal_cost_bits` on the same bytes, and a fresh tree costs
  exactly the raw bits, so the delta is pure adaptation. Throwaway
  scratch binary over `bench::baseline`'s 11 train cases (`CASE_LEN`
  50,000, `CASE_SEED` 0xBA5E11E5BA5E11E5) plus `access_log`/
  `gradient_image` at `sealed_seed(CASE_SEED)`, same length, deltas
  divided by `data.len()`. Ideal cost, not real bitstreams. Run twice,
  identical to six decimals. | Train mean **-0.037736 b/B** (sum
  -0.415096), 9 of 11 improved: `sqlite_like_records` **-0.109339**,
  `json_records` -0.078592, `entropy_ladder_h4` -0.073490,
  `base64_wrapped` -0.045768, `interleaved_audio16` -0.028212,
  `markov_h8_2_trap` -0.026087, `entropy_ladder_h2` -0.025916,
  `entropy_ladder_h6` -0.023852, `x86_dense_code` -0.005397; 2
  regressed: `entropy_ladder_h1` +0.001519, `entropy_ladder_h8`
  +0.000038. Sealed: both improved, `access_log` **-0.045087**,
  `gradient_image` -0.015240. Corpus policy: train improvement, no
  validation regression, **accepted**. The largest ideal-cost train
  move of any slice since S1-P1's SSE. | Mechanism: a log2 bucket assumes
  its values are uniform, and copy statistics are not. Fixed-width
  records repeat exact field lengths and record-stride distances, so the
  top residual bits of a recurring value become nearly free
  (`sqlite_like_records`, `json_records`, `access_log`). Even iid data
  gains (`entropy_ladder_h2` through `h6`): its incidental matches
  cluster at the short end of each length bucket, a skew the uniform
  assumption ignores. `entropy_ladder_h1` regresses because its long
  runs spread lengths across many buckets, each tree visited too rarely
  to beat its learning cost, which is S1-L4's richness tax.
  Diagnostic, run once after the verdict, not a tuning input: pricing
  offsets raw on both halves (length trees only) gave train mean
  **-0.050104**, so the offset trees *cost* +0.012368 on train,
  concentrated on `x86_dense_code` (-0.005397 with them, -0.043986
  without), the ladder and `markov_h8_2_trap`, whose distances have no
  structure within a bucket. They earned their place only on sealed
  `access_log` (-0.045087 with, -0.035379 without), a number no variant
  may be chosen on. Remaining scope: the wiring slice
  (`encode_bucketed`/`decode_bucketed` gain the trees, `FORMAT_VERSION`
  bump, ADR, golden fixture, real-bitstream and `decode_cost_delta`
  measurement). It decides on train evidence alone whether the offset
  half ships. A distance half shaped like LZMA's (low align bits instead
  of the top ones) is a separate candidate. `lz`'s DP still prices
  residuals at `extra_bits`, flat, so an encoder-only follow-up could
  feed the trees' prices to the parse. Apparatus stays on `main` per the
  `compression-experiment` skill; the scratch binary is deleted.
  `research/progress.jsonl` it189.
- S2-A115 | ACCEPTED | S2-A114's real-wiring slice, length half only
  (`FORMAT_VERSION` 10, ADR-0061). S2-A114 left one decision to this
  slice, taken on train evidence alone: whether the offset trees ship.
  Its own diagnostic priced them at +0.012368 b/B on train, so they do
  not: the distance's residual bits stay raw, and `ResidualTree` serves
  `Models::length_match` and `length_rep` only. The wiring adds
  `length_match_residual`/`length_rep_residual` to `codec::Models`
  (fallible `try_new` on the decode path), codes each copy length's
  residual through them in `EncodeSink`, prices it the same way in
  `CostSink`/`PairedTokenSink`, and gates decode on
  `LENGTH_RESIDUAL_MIN_VERSION` (10) through `DecodeGates`, version alone,
  every candidate. `RESIDUAL_MODELED_BITS` stays 4, never swept. | Measured,
  real bitstreams (`mothergod::compress`, `bench::baseline` 11 train
  cases at `CASE_LEN` 50,000 / `CASE_SEED`, plus `access_log`/
  `gradient_image` at `sealed_seed(CASE_SEED)`, before and after in one
  session): `base64_wrapped` 0.576960 -> 0.530560 (-0.046400),
  `entropy_ladder_h1` 1.262080 -> 1.251200 (-0.010880),
  `entropy_ladder_h2` 2.423680 -> 2.370560 (-0.053120),
  `entropy_ladder_h4` 4.466400 -> 4.363200 (-0.103200),
  `entropy_ladder_h6` 6.178080 -> 6.144000 (-0.034080),
  `entropy_ladder_h8` 8.000960 unchanged, `interleaved_audio16` 5.785600
  -> 5.755520 (-0.030080), `json_records` 0.592320 -> 0.517440
  (-0.074880), `markov_h8_2_trap` 2.424000 -> 2.370720 (-0.053280),
  `sqlite_like_records` 3.438560 -> 3.336320 (-0.102240),
  `x86_dense_code` 2.693920 -> 2.649920 (-0.044000); train mean
  **-0.050196 b/B**, 10 of 11 improved, **none regressed**. Sealed:
  `access_log` 0.893760 -> 0.858400 (**-0.035360**), `gradient_image`
  5.870080 -> 5.853120 (**-0.016960**), both improved. Decode cost,
  `baseline_gate -- speed` on the same AMD EPYC 7763, two runs each:
  102.83 and 103.79 before, 102.03 and 106.92 after, +1.17 calibration
  steps/byte on the means, inside the run-to-run spread (about 1.5%),
  far inside `speed::MAX_SLOWDOWN`. | Mechanism: the real bitstream
  tracked S2-A114's length-only ideal-cost reading (-0.050104) to within
  0.0001 b/B, unlike S2-A110's length split, which mostly evaporated.
  S2-A114 priced the token stream of the filter `encode` selects, closing
  the raw-parse gap S2-A110 diagnosed, and a fresh tree costs exactly the
  raw bits, so the delta is pure adaptation. The sealed `access_log` gain
  is the same record-shaped repeat-length effect S2-A114 described, and
  the iid ladder cases gain through short matches clustering at the low
  end of each bucket. `entropy_ladder_h1`, which regressed under S2-A114's
  offset trees, improves here: the tax was the offset half's. New golden
  fixture `tests/golden/v10-lz-length-residuals`: its plaintext repeats
  words at varying lengths so the trees adapt, and the same bytes decode
  wrongly under version 9, which a copy of `v9-lz-repeated-text` could not
  pin (its few repeating tokens leave the trees at their fresh price).
  Every version-3 through version-9 fixture stays committed, decode-only.
  Apparatus deleted in this PR per the `compression-experiment` skill:
  the paired sink, its state, the experiment entry point, and their
  tests. Remaining scope: a distance half shaped like LZMA's (low align
  bits instead of the top ones) stays a separate candidate, and `lz`'s DP
  still prices residuals at `extra_bits`, flat, so an encoder-only
  follow-up could feed the trees' prices to the parse.
  `bench/baseline.json` and `docs/benchmarks/{canterbury,silesia}.md` are
  not regenerated here: `baseline_gate check` passes against the unchanged
  baseline, and a new baseline retires both finals reports' fingerprint,
  which needs their network fetches. `research/progress.jsonl` it190.

- S2-A116 | ACCEPTED | Encoder-only slice of #978 (block-split encode) serving #1094:
  `compress` cuts an input into blocks of 16 MiB (`BLOCK_LEN`), one frame
  each, so the optimal parse's per-position state (about 42 bytes per input
  byte: `dp`, `parent`, `cache`, and the match finder's `left`, `right`) is
  held for one block and not the whole input. The block is set by the memory
  budget #978 states, peak encode RSS under 1 GiB on a 256 MiB input, not
  tuned on ratio; no decode change, no `FORMAT_VERSION` bump, since ADR-0067
  already lets a stream carry any number of frames, and every input of at
  most 16 MiB is byte-identical to before (the `baseline_gate` cases and the
  goldens are all far below it). Past 256 MiB the input is still one `Stored`
  frame (#1086). | Measured, release build, one Linux x86_64 runner, whole
  file vs 16 MiB blocks, real bitstreams, Silesia finals at the pins in
  `bench/corpus.toml` (the four files over 16 MiB; the other eight are
  unchanged by construction), every output round-tripped through `-dc` and
  `cmp`: samba 4,253,355 -> 4,252,263 (-0.03%), nci 1,967,961 -> 1,970,675
  (+0.14%), webster 9,273,938 -> 9,314,890 (+0.44%), mozilla 15,595,700 ->
  15,586,911 (-0.06%); over the four, 31,090,954 -> 31,124,739 bytes, **+0.11%**
  (1.6824 -> 1.6843 b/B on 147,839,028 bytes). Encode time within 5% either
  way (samba 125 s -> 128 s, mozilla 302 s -> 315 s). Memory:
  16 MiB of zeros peaks at 691 MB; 256 MiB of zeros, which did not finish in
  300 s at 11 GB before, encodes in 6 min 13 s at 946 MB peak, 6,160 bytes,
  and decodes back to the input. | Mechanism: a block restarts the adaptive
  models and cannot match into an earlier block, so the cost is the lost
  cross-boundary history, largest where long-range repeats span the cut
  (webster, a dictionary-ordered text). samba and mozilla come out smaller,
  so a restart also helps where the statistics drift inside a file; which of
  the two effects dominates in each file is not isolated. Time stays linear
  in input: the block bounds memory, not seconds (SPEED, untouched). The
  finals were run once, as the cost of a constraint, and tuned against
  nothing, so the sealed-validation rule has nothing to guard. Remaining
  scope: carrying history across blocks (a window primed from the
  previous block's tail) would recover the boundary cost and is a format
  change, untested. `research/progress.jsonl`
  it191.
- S2-A117 | REJECTED | Issue #918: `speed::MAX_SLOWDOWN` cites a measured
  spread, and the verdict on tightening it and on an encode gate is no, for
  now. Documentation and journal only, no codec or constant change. Source:
  the `bench speed gate: decode cost` line of each `ratio` job in 136
  `ci.yml` push runs on main, 2026-10-08 to 2026-10-14 (the curator's table
  on #918), against `BASELINE_DECODE_COST` 120.0. Per CPU, runs, min, median,
  max: EPYC 7763 69, 94.87, 107.51, 126.76; EPYC 9V74 23, 110.70, 113.03,
  121.80; EPYC 9V45 22, 106.88, 111.72, 116.29; Xeon Platinum 8573C 11,
  105.87, 108.44, 115.19; Xeon Platinum 8370C 8, 130.39, 132.28, 132.95;
  Xeon 6973P-C 3, 98.93, 103.70, 111.36. Cross-model medians span 28%,
  within EPYC 7763 the range is 33.6%, and the worst run is +10.8% over the
  baseline. | Decision 1: `MAX_SLOWDOWN` stays 0.25. #918's item 2 sets the
  trigger (cross-model spread over 10%) and both spreads exceed it, so the
  kernel is replaced before the margin moves; tightening on today's kernel
  would gate on the runner lottery (a margin under about 0.11 fails the 8370C
  alone). The within-model figure carries main's own code changes, so it is
  an upper bound on noise, not a tracking failure within a model; that
  half is unresolved. Decision 2, encode: no gate, no per-run encode
  cost in CI. Measured on one EPYC 9V74 runner, `baseline::cases()` (550,000
  bytes), best of five per case: encode 3.31 s, 0.166 MB/s, 959 calibration
  steps per byte, eight rounds within 0.4% of each other (one process, so a
  floor on the spread, not the pool's). Decode on the same runner reads
  121.21. An encode gate costs about 17 s per `ratio` job at five repeats and
  would divide by the same calibration kernel whose cross-model and
  within-model spread is the open problem, so it adds a second reading of an
  unvalidated ruler. It gets decided again when the kernel is replaced; the
  encode figure above is its first data point. The per-accepted-slice
  encode delta (#907 item 2) is not recorded in `progress.jsonl` either,
  for the same reason: a delta read off the same unvalidated kernel is
  noise of unknown size. **Not measured:** encode on
  the pool's other CPU models, and a candidate replacement kernel. The
  kernel replacement is issue #1184. `research/progress.jsonl` it192.
- S2-A118 | ACCEPTED | Issue #1123, item 1 for `base64_unwrap` only: the
  filter is wired as selector kind 4 (`Candidate::Base64`, `[4, 0]`),
  `FORMAT_VERSION` 14, ADR-0071. `select::pick` shortlists it when the whole
  block is canonical standard base64, the frame stores the decoded bytes, and
  the decoder re-wraps them to `4 * ceil(declared / 3)` bytes. The old flag
  byte is gone: the selector says it ran. `reverse` is untouched, unmeasured
  and still unwired, so #1123 stays open for it. | Measured, release build,
  one AMD EPYC 9V74 runner, real `mothergod::compress` bitstreams, main
  (`FORMAT_VERSION` 13) against the branch, on the 11 train cases of
  `baseline::cases()` at `CASE_LEN` 50,000 / `CASE_SEED` 0xBA5E11E5BA5E11E5
  and on `access_log` and `gradient_image` at `sealed_seed(CASE_SEED)`, same
  length. `base64_wrapped` 3,328 to 2,471 bytes, 0.53248 to 0.39536 b/B
  (-0.137120); the payload bytes of the other ten train cases and of both
  sealed cases are identical (FNV-1a of each frame between header and check
  value), so the train mean is -0.012465 b/B over 11 cases and the sealed
  delta is 0.000000. Decode cost, `baseline_gate -- speed`, five alternating
  runs per side: main median 111.74, branch 110.41 calibration steps/byte,
  each side's own spread about 10%, so no measurable change. | Mechanism: a
  base64 character carries 6 bits in an 8-bit byte and every 3 source bytes
  straddle 4 characters, so the literal model's order-N contexts and the match
  finder see the source text through a phase that shifts every 4 bytes;
  unwrapping restores the record structure and drops a quarter of the symbols
  to code. The generator is the project's own (`json_records` through an
  RFC 4648 encoder, truncated to length), so the number says what the filter
  does to whole-input canonical base64, not how common that input is: MIME
  and PEM wrap at 64 or 76 columns with newlines and the alphabet scan
  declines them, and base64 inside a larger file is declined too, neither
  measured here. **Not measured:** `reverse`; line-wrapped base64; a streamed re-wrap, which
  the decoder does not do (kind 4 decodes through the whole-buffer path).
  `bench/baseline.json` is not regenerated: a new baseline retires both
  finals reports' fingerprint, which needs their network fetches (#1223
  carries it). `research/progress.jsonl` it193.
- S2-A119 | ACCEPTED | Issue #1123, item 1 for `reverse`, closing it: the
  filter is wired as selector kind 5 (`Candidate::Reverse`, `[5, 0]`),
  shortlisted by `select::pick` for every input, `FORMAT_VERSION` 15,
  ADR-0072. Hypothesis: trial-encoding the input reversed lowers real
  bits/byte on some train case and regresses none, train or sealed. Whole
  frames, so decode streams nothing for kind 5 (whole-buffer path, like
  kinds 3 and 4). | Measured, release build, one AMD EPYC 7763 runner, real
  `mothergod::compress` bitstreams, main (`FORMAT_VERSION` 14) against the
  branch, on the 11 train cases of `baseline::cases()` at `CASE_LEN` 50,000 /
  `CASE_SEED` 0xBA5E11E5BA5E11E5 and on `access_log` and `gradient_image` at
  `sealed_seed(CASE_SEED)`, same length. `interleaved_audio16` 35,984 to
  35,965 bytes (-0.003040 b/B), sealed `access_log` 5,377 to 5,340 bytes
  (-0.005920 b/B); the other nine train cases and sealed `gradient_image`
  are the same bytes. Train mean -0.000276 b/B over 11 cases, sealed mean
  -0.002960 over 2, no case regressed. Decode cost, `baseline_gate --
  speed`, five alternating runs per side: median 101.94 main, 105.38 branch
  calibration steps/byte, spreads 15% and 11%, so no measurable change.
  Encode, best of five over the 11 train cases, two alternating rounds: main
  3.852 and 4.031 s, branch 5.027 and 5.012 s, +31% and +24%, because every
  input pays one more trial encode. | Mechanism not isolated: the two wins
  are 19 and 37 bytes on inputs the generators build differently, and no
  test here separates a direction effect from a trial-selection effect on
  noise (a selector picks the smaller of N codings, so a candidate that is
  merely a different sample of the same cost wins a few bytes by itself).
  What is measured: no n-gram entropy tells a string from its reversal, so
  `select::pick` cannot shortlist it and the trial encode decides; and
  reversal composed with a delta stride is worth far more than reversal
  alone on one class. `sqlite_like_records` with every field little-endian:
  20,864 bytes as compressed, 20,292 as compressed after reversing the whole
  input (a 2.7% gain, the delta stride 80 chosen on the reversed bytes);
  with ts and measurement fields byte-swapped to big-endian: 20,333 as
  compressed, 20,850 after reversing, the direction flipping with the byte
  order. Whole-frame bytes, both through the kind 5 build, the reversed
  case therefore a stacked filter the single-selector format cannot write.
  One real file, observed and not a benchmark: the repository's `LICENSE`,
  1,074 bytes, compresses to a 638-byte frame on main and 630 on the branch
  (kind 5 selected). | Next lead, untried: a composed selector (reversal flag plus the existing
  kinds), measured against this entry's champion; its cost is one more
  trial per shortlisted candidate. **Not measured:** the held-out finals
  (policy: never inside the loop), any real file, a gated shortlist, and
  decode on the pool's other CPU models. `bench/baseline.json` is not
  regenerated, #1223 carries it. `research/progress.jsonl` it194.
- S2-A120 | ACCEPTED | Issue #1222, the composed selector S2-A119 left
  untried: kind 6 (`Candidate::ReverseDelta`, `[6, stride]`), the frame data
  reversed and then differenced at `stride`, `FORMAT_VERSION` 16, ADR-0073.
  Hypothesis: trial-encoding the delta of the reversed input at the stride
  the reversed tail ranks first lowers real bits/byte on
  `sqlite_like_records` and regresses no train or sealed case. `select::pick`
  ranks strides on the reversed input's first 16,384 bytes (the original's
  last, reversed) and shortlists the candidate when a stride beats identity.
  Whole-buffer decode, like kinds 3 to 5. | Measured, release build, one AMD
  EPYC 9V74 runner, real `mothergod::compress` bitstreams, main
  (`FORMAT_VERSION` 15, `c1d869b`) against the branch, through `baseline_gate
  -- measure` and `-- delta`, on the 11 train cases of `baseline::cases()` at
  `CASE_LEN` 50,000 / `CASE_SEED` 0xBA5E11E5BA5E11E5 and on `access_log` and
  `gradient_image` at `sealed_seed(CASE_SEED)`, same length.
  `sqlite_like_records` 20,864 to 20,292 bytes, 3.338240 to 3.246720 b/B
  (-0.091520); the other ten train cases are the same bytes, so the train
  mean is -0.008320 b/B over 11 cases. Sealed `access_log` 5,340 and
  `gradient_image` 36,594 bytes on both sides, delta 0.000000. Decode cost,
  `baseline_gate -- speed`, five alternating runs per side: median 114.05
  main, 112.87 branch calibration steps/byte, spreads 12% and 3%, no
  measurable change. Encode, best of five over the 11 train cases, two
  alternating rounds: main 4.110 and 4.433 s, branch 4.669 and 4.690 s, +14%
  and +6%. | Mechanism: the reversed delta's residues are the forward
  residues read backwards and negated, so the information is the same and
  the coder sees it in a different order: most-significant byte first within
  a field, and the last row first. No order-1 entropy tells the two apart
  (`sqlite_like_records`: 2.516 forward, 2.514 reversed at stride 80, where
  the coded sizes differ by 2.7%), so the trial decides. Not all of the
  effect is direction: the selector takes the smallest of N codings, and
  on the 8,000-byte `columnar_drift_data` fixture kind 6 beat `Delta(4)` by 4
  of 2,770 bytes, a random walk with no byte order to exploit. The gain also
  depends on the field's entropy shape: the test suite's `le_rows`
  generator, uniform thousandths in the `f64`, keeps kind 5 at 50,000 bytes
  where the benchmark generator's gaussian `f64` takes kind 6. Observed on
  real files, not a benchmark: the first 65,536 bytes of the `.rela.dyn`
  section of the `rustup` binary (`objcopy -O binary --only-section=.rela.dyn`,
  24-byte little-endian relocation records) 6,669 to 6,168 bytes (-7.5%); the
  2,064-byte `.rela.dyn` of `libc.so.6` 353 to 348; the first 65,536 bytes of
  `src/codec.rs` 17,215 to 17,156; the `libc.so.6` `.dynsym` section,
  `/var/log/wtmp`, the first 65,536 bytes of `/usr/bin/objcopy`, `LICENSE` and
  `README.md` the same bytes. | Sub-experiment, REJECTED (`research/progress.jsonl`
  it196): the per-field byte-order candidate #1222's curator comment asked for,
  here reversing each `S`-byte group in place, `S` from 2 to 32, kept as a
  per-case oracle over those 31 strides. `sqlite_like_records` 20,310 at
  `S` 20 (554 of the 572 bytes whole-input reversal wins; swapping only the
  timestamp and the `f64`, row and field order kept, 20,333: 531), and
  -7, -55, -31, -3 and -20 bytes on the four entropy ladders `h1` to `h6` and
  `interleaved_audio16`, each a best-of-31 draw on noise, oracle train mean
  -0.009745 b/B. On the real record data above it won at most 0.5% at its best
  `S`, and that `S` was not the record width (16 for the 24-byte `.dynsym`, 8
  for `.rela.dyn`): `.rela.dyn` 6,669 to 6,639 against 6,168 composed. Not
  wired: 31 trials is not a price a selector pays, and the single-trial
  variant at a ranked `S` is unmeasured. | **Not measured:** the held-out
  finals (policy: never inside the loop); a record file from outside this
  machine's toolchain; a gate on the reversed-tail ranking; decode on the
  pool's other CPU models; encode on them either. `bench/baseline.json` is
  not regenerated, a new baseline retires both finals reports' fingerprint,
  which needs their network fetches. `research/progress.jsonl` it195, it196.
- S2-A121 | REJECTED | Issue #1309 step 1, where the encode second goes.
  Hypothesis, from the issue: the published 0.022 MB/s `dickens` encode is the
  single-thread rate, and context-mixing pricing inside the optimal-parse DP is
  one of its stages. Neither holds. Journal only, no codec change. | Measured,
  release build, AMD EPYC 7763, 4 logical cores, CI runner (not the EPYC 9V45
  of `docs/benchmarks/silesia.md`), `dickens` from the `bench/corpus.toml` pin
  (10,192,446 bytes, download hash checked), one process, one thread, timers
  around the public stages (`select::pick`, `filters::*::encode`,
  `lz::parse_greedy`, `lz::parse_optimal`, `codec::compressed_len_with_window`
  (left main in #1584);
  coder is the last minus `parse_optimal`) and, in a scratch copy of the crate,
  a match-finder-only loop (`BinaryTreeMatchFinder::insert_and_find` at every
  position, one round, times three). The real CLI, `mothergod -v` on the whole
  file: 97.9 s wall, 0.104 MB/s, 563 MB peak RSS, 2,956,893 bytes. The report's
  0.022 is 4.7 times slower. `pick` shortlists four candidates on `dickens`,
  each a full trial encode (seconds, one process):

  | candidate | greedy seed | `parse_optimal` | coder | trial | payload bytes |
  |---|---|---|---|---|---|
  | Identity | 5.7 | 19.9 | 4.1 | 24.0 | 2,958,554 |
  | Delta(1) | 4.8 | 17.7 | 1.8 | 19.6 | 3,321,231 |
  | Reverse | 5.6 | 19.2 | 3.4 | 22.7 | 2,956,881 |
  | Transpose(96) | 8.5 | 23.2 | 11.1 | 34.3 | 6,193,757 |

  Trials sum to 100.6 s, `pick` and the filters to under 0.1 s. A trial's cost
  per MiB grows with size, Identity at 0.25, 1, 4 and 9.7 MiB: 1.5, 2.0, 2.2,
  2.5 s/MiB. Inside `parse_optimal` (Identity, two further full-file runs):
  the greedy seed is 29%, the three DP rounds 71%, of which the binary-tree
  match finder is 77 to 81% (56 to 58% of `parse_optimal`) and the rest
  (relax, tally, reconstruct) 13 to 16%. | Mechanism: three findings.
  (1) The published figure is not a single-thread rate: `reference::measure_all`
  times each file's `compress` wall-clock while 12 threads and the reference
  compressors share 4 cores, so it carries oversubscription and memory
  contention, a different amount per file (`mozilla`: 0.071 published against
  0.107 isolated, S2-A122). (2) The DP prices from `PriceCounts`, a tally of
  the previous round's tokens, so no context-mixing model runs inside it; the
  mixing is the coder, 9 to 32% of a trial. The time is the optimal parse, 83%
  of the Identity trial, 47% of it the match finder and 24% the greedy seed
  that only primes round one's prices. (3) `encode` multiplies all of it by the
  trial count: `Delta(1)` loses by 12% and `Transpose(96)` by 109% on
  `dickens` and are 54% of the time, `Reverse` wins by 0.06%. The critical path
  of the four independent trials is the 34.3 s `Transpose` trial, so running
  them in parallel is bounded at 2.9 times before contention (bound from the
  table, not measured). | **Not measured:** a sampling profile (`perf` is
  refused on the runner, `perf_event_paranoid` is 4, so the split is timers and
  one differential loop), anything inside the match finder, other corpora, the
  EPYC 9V45, decode. Absolute times moved 25% between processes on the same
  input (`parse_optimal` 19.9 s, then 24.5 and 25.0 s), so read the shares, not
  the seconds. Leads, unrun: parallel trials, and skipping a trial a cheap
  probe shows losing, an encoder-only trade. `research/progress.jsonl` it197.
- S2-A122 | ACCEPTED | Issue #1309 step 2, independent blocks. Hypothesis:
  four worker threads over the 16 MiB blocks `compress` already cuts
  (S2-A116) cut encode wall-clock on a file of several blocks, bytes
  unchanged, bounded by the longest block. Journal only, nothing wired. |
  Measured, release build, AMD EPYC 7763, 4 logical cores, CI runner, `mozilla`
  from the `bench/corpus.toml` pin (51,220,480 bytes: blocks of 16,777,216,
  16,777,216, 16,777,216 and 888,832), a scratch harness calling
  `mothergod::compress` per block under `std::thread::scope`, workers taking
  the next block off an atomic counter. One thread: 480.1 s wall, 0.107 MB/s,
  blocks 199.8, 146.8, 127.6 and 6.0 s. Four threads: 238.3 s wall, 0.215 MB/s,
  blocks 238.3, 180.0, 147.1 and 8.6 s, 2.02 times faster. Output is
  15,488,699 bytes both ways with equal FNV-1a hashes, and `decompress` of the
  four-thread stream equals the input. | Mechanism: blocks are independent
  frames with fresh models, so the bytes are identical by construction and the
  wall-clock floor is the longest block, 199.8 s, a ceiling of 2.40 times here.
  The run reached 2.02: block 0 took 19% longer under four-way load and total
  CPU went from 467 to 596 s (+28%), memory-bound work contending for the
  shared cache and bandwidth. Only a file over 16 MiB gains; of Silesia that
  is `samba`, `nci`, `webster` and `mozilla`, and `dickens` is one block.
  | **Not measured:** peak RSS with four blocks live (one block is about 700
  MB by `BLOCK_LEN`'s doc, so about 2.8 GB, unmeasured), the other three large
  files, fewer cores, parallel decode, a worker-count policy. Wiring is a
  design with a memory bound against `memory-check`'s 1 GiB streaming figure,
  not a slice. `research/progress.jsonl` it198.
- S2-A123 | ACCEPTED | Issue #1341, the parse state budget. Hypothesis: the
  DP pass's `dp` and `cache` arrays need only the positions a move can still
  reach, so they are rings of 64 Ki entries instead of one entry per input
  byte, and the parse's per-position state falls from 41 bytes to 21, encoder
  only, bytes unchanged. | Budget before, by array: `dp` 8, `parent` 12,
  `cache` 12, match finder `left` 4 and `right` 4, input 1, 41 in all
  (`size_of::<Option<Move>>()` (`Move` left main in #1745; `Option<Token>` is 12 too) and `size_of::<RepCache>()` are 12; 16 MiB of
  zeros peaked at 691 MB in S2-A116, 41.2 per byte). After: `parent` 12,
  `left` 4, `right` 4, input 1, 21, plus 1.25 MiB of rings. Measured,
  release build, AMD EPYC 7763 4 logical cores runner, `mothergod -c` on
  four files, peak RSS from `/usr/bin/time`, before and after on the same
  runner: 16 MiB of zeros 700,144 -> 372,404 KiB (-47%), 40.0 -> 41.3 s;
  Silesia `dickens` at the `bench/corpus.toml` pin (10,192,446 bytes, sha256
  checked) 562,400 -> 363,728 KiB (-35%), 86.8 -> 86.2 s; the repository's
  own markdown and Rust text, 1,588,876 bytes (not a published corpus),
  92,756 -> 67,992 KiB, 10.7 -> 10.5 s; that text twice around 300,000
  random bytes, 3,477,752 bytes, 195,624 -> 128,096 KiB, 24.8 -> 25.5 s.
  Output is byte identical on all four (`cmp`), and `dickens` decodes back to
  the input. | Mechanism: no move reaches more than `MAX_MATCH_LEN` (65,535)
  past the position being expanded and a position's price and cache are
  final once it is expanded, so a ring of 65,536 slots, each price reset as
  its position retires, holds every live entry; the cache needs no reset
  because it is read only at a finite price and the first relax into a slot
  overwrites it. `parent` stays full length because `reconstruct` walks it
  backward. The loop reads the same entries in the same order, only the slot
  differs, and encode time moved between -1.9% and +3.3% on the four files
  above (a reviewer rerun of the zeros: +4.1%). The
  output is pinned by a test, `dp_round_ring_wrapped_picks_the_tokens_an_unwrapped_ring_picks`:
  over 2 x RING_LEN with a run past `MAX_MATCH_LEN`, the wrapped ring's
  tokens equal a ring that never wraps, and the test fails with the price
  reset in `retire` deleted. | **Not measured:** four blocks live (about 4 x 372 MB, 1.5 GB
  against the 1 GiB `memory-check` pins, is #1322's to bound), `parent`
  packed from 12 to 8 bytes (a manual encoding of `Option<Move>` (left main in #1745), 4 bytes per
  position, untried), what the 2.3 bytes per position above the 21 on
  zeros are (input copies in the filter trials are the first suspect, not
  isolated), the 256 MiB `memory-check` peak (946 MB in S2-A116, weekly
  lane). `research/progress.jsonl` it199.
- S2-A124 | ACCEPTED | Issue #1322's precondition, memory headroom on real
  data. Hypothesis: the optimal parse's peak on a block of real data is not
  the 21 bytes per position of S2-A123, because each round's token list
  stays live across the next `dp_round`; freeing it after its prices are
  tallied cuts the peak with output bytes unchanged. | Found by a counting
  allocator over the first 16 MiB block of `mozilla` at the
  `bench/corpus.toml` pin (scratch, deleted): at the peak three
  192 MiB arrays were live, `parent`, the previous round's `Vec<Token>` and
  the list `reconstruct` was building, with the two 64 MiB match-finder
  links. A token list grown by
  `push` doubles, so a block of about 8.4 million tokens holds 16.8 million
  slots of 12 bytes, 192 MiB, and `round = dp_round(...)` drops the old
  list only after the new one is built. Zeros hides it (a few hundred
  tokens), which is why S2-A123's figures read 372 MB and `mozilla` peaked
  near 630 MB serially. The fix is `drop(round)` between the tally and the
  call. Measured, release build, AMD EPYC 7763 4 logical cores runner,
  `mothergod` from stdin, peak RSS from `/usr/bin/time`, before and after
  on the same runner: `mozilla` (51,220,480 bytes, three 16 MiB frames and
  a tail, `taskset -c 0`) 631,760 -> 520,800 KiB (-17.6%), 444.5 -> 437.0 s;
  `dickens` (10,192,446 bytes) 363,668 -> 319,840 KiB (-12.1%), 88.0 ->
  85.8 s; 16 MiB of zeros 372,608 -> 372,656 KiB, 42.0 -> 41.9 s. Output is
  byte identical on all three (`cmp`), `dickens` decodes back to the input,
  and the first `mozilla` block's heap peak above its input fell from 728 to
  536 MiB by the allocator count. The output pin is the unchanged bytes;
  the memory pin is a test over 512 KiB of noise, whose peak is 37.6 bytes
  per input byte with the list freed and 49.6 without, and which fails with
  the `drop` deleted. | Why it matters: a pipeline of two blocks on two
  threads (not on main) encoded `mozilla` in 303.9 s against 444.5 s serial
  with identical bytes, and peaked at 1,066,180 KiB, over the 1 GiB
  CHANGELOG claims for the CLI. The two blocks' peaks add, so each block's
  peak is what #1322 spends. | **Not measured:** the peak of the same
  pipeline after this change (the next slice), the 2.3 bytes per position
  above the budget that zeros showed, `parent` packed from 12 to 8 bytes,
  and the list `reconstruct` builds by doubling beside `parent`, which an
  exact count of the path's tokens would size and which, by the sums and
  not by a snapshot, is the peak's remaining 192 MiB on `mozilla`. `research/progress.jsonl` it200.
- S2-A125 | ACCEPTED | Issue #1322, the blocks half, two at once. Hypothesis:
  `write::Encoder` encoding two full blocks at once on a thread each cuts
  encode wall-clock on a stream past 16 MiB with output bytes unchanged, and
  with S2-A124's token-list drop the pair peaks under the 1 GiB the CLI
  states. | Measured, release build, AMD EPYC 7763 4 logical cores runner,
  `mothergod` from stdin, wall-clock and peak RSS from `/usr/bin/time`,
  `mozilla` at the `bench/corpus.toml` pin (51,220,480 bytes, three 16 MiB
  frames and a tail): main serial (`taskset -c 0`) 358.1 s and 520,928 KiB;
  two blocks 261.2 s (1.37 times faster) and 879,396 KiB. Output is
  15,488,699 bytes both ways and `cmp`-identical, and the decode of it
  equals the input. `.github/scripts/memory-check` on the branch binary,
  256 MiB plus one byte of zeros: encode peak 775,816 KiB, decode 13,360
  KiB, bound 1,048,576 KiB, round trip ok. Unit tests pin one worker equal
  to two on blocks and flushes, the frames in block order, and a failing
  sink ending the encoder at the oldest block. | Mechanism: blocks are
  independent frames with fresh models (S2-A122), so the bytes are the
  serial bytes by construction; the caller fills block N+1 while N and N-1
  encode, and the oldest is joined before a third starts, which is what
  holds the peak at two working sets. The 1.37 is under S2-A122's 2.02 at
  four workers because `mozilla` is three full blocks and a tail: two
  workers run block 0 beside block 1, then block 2 alone beside the tail's
  few seconds, so the floor is two serial rounds. A pair also contends for
  the shared cache and bandwidth, as S2-A122 saw. Two and not more
  because a third block adds a working set of the order of the serial
  peak, 520,928 KiB, to the pair's 879,396 KiB, past 1 GiB by arithmetic, not
  by a run. | **Not measured:**
  three or four workers' peak, the other Silesia files over 16 MiB, one
  core under `taskset` with the library `compress` (which now takes the same
  path), the trials half of #1322 (the four filter trials still run on one
  core), parallel decode. `research/progress.jsonl` it201.
- S2-A126 | ACCEPTED | Issue #1322, the trials half, two at once. Hypothesis:
  two threads taking the filter trials of a block's `codec::encode` cut encode
  wall-clock on a file of one block with output bytes unchanged, and the peak
  stays under the 1 GiB the CLI states, because the trials are independent
  encodes and the bound S2-A125 set is two working sets. | Measured, release
  build, AMD EPYC 7763 4 logical cores runner, `mothergod` from stdin,
  wall-clock and peak RSS from `/usr/bin/time`, one process at a time.
  `dickens` at the `bench/corpus.toml` pin (10,192,446 bytes, four trials):
  main 89.36 s and 320,096 KiB, two trial threads 49.28 s (1.81 times faster)
  and 543,628 KiB. The first 16,777,215 bytes of `webster` at the pin, one
  byte under a block: `taskset -c 0` 136.75 s and 512,040 KiB, `taskset -c
  1,2` 80.33 s (1.70 times) and 877,156 KiB, under the 1,048,576 KiB bound.
  Both outputs `cmp`-identical to serial (2,956,893 and 3,768,084 bytes) and
  the decode equals the input. Exactly 16,777,216 bytes of the same file:
  130.26 s serial and 130.95 s on two cores, 487,640 KiB, no gain. Unit
  tests pin the payload equal for one to nine trial workers on inputs whose
  winner is each side of the shortlist and on tiny inputs whose trials tie,
  where the earlier candidate must win, and the encoder equal to the serial
  oracle for one to four workers. | Mechanism: a trial is a full encode of the
  filtered block and shares nothing, so each thread takes the next untried
  candidate, keeps its own first smallest, and the merge by candidate
  position keeps the first smallest overall, which is the serial loop's
  strictly-smaller replacement. The 1.81 is under the 1.87 S2-A121's table
  gives for two workers because the pull order puts the 34.3 s `Transpose`
  trial last on `dickens`. The bound is shared, not stacked: a stream's
  blocks and one block's trials never nest, so `write::Encoder` gives trial
  threads only to the last block when none is running, and every other
  block's trials stay serial. A stream past one block therefore peaks as
  S2-A125 measured, and its tail gains only when the earlier blocks are
  joined. A block `write` fills to the byte is cut before `finish` can know
  it is the last, which is why exactly one block gains nothing; deferring
  that cut until the next byte arrives is unbuilt. Four trial threads on
  `dickens` is 1.3 GB by arithmetic from the 320,096 KiB serial peak, past
  the bound, so two stays. | **Not measured:** the tail of a multi-block
  stream, `.github/scripts/memory-check` on the branch, a machine with one
  core under the library `compress` (the one-core path is the old serial
  one, pinned by the unit tests only), a trial list with `Bcj` or `Base64`
  in it on a block this size, the skip-a-losing-trial trade
  S2-A121 lists, decode. `research/progress.jsonl` it202.
- S2-R35 | REJECTED | S1-P4's blanket window bump, re-run under changed
  conditions, plus the one read of the Silesia finals issue #1342 charters.
  Hypothesis: raising the wired parse window from `lz::WINDOW` (1 MiB) to the
  `2^21 - 1` offset-bucket ceiling lowers bits/byte on the Silesia files, all
  of which exceed 1 MiB, and does not regress the sealed set. | Conditions
  changed since S2-R7 (2026-08-29): the codec carries three months of model
  and parse work (the literal, length and offset splits, the filter bank, two
  blocks at once), the train kinds now include `base64_wrapped` and
  `interleaved_audio16`, and the measure is the real bitstream, not ideal cost.
  Premise corrected: the slice is not encoder-only, as #1342's charter reads.
  `codec::ensure_within_window` makes `decode` reject any distance past
  `lz::WINDOW`, and `lz::Window` is a `WINDOW`-byte ring, so a frame holding a
  2 MiB reach needs a `FORMAT_VERSION`, an ADR, a golden, and a streaming
  decode bound of 2 MiB (CLAUDE.md rule 5). | Measured, release build, AMD
  EPYC 7763 4 logical cores runner. Basis: `codec::compressed_len_with_window`
  (left main in #1584)
  summed over 16 MiB blocks of the raw file, real bitstream bytes, no filter
  selection and no trial threads, so the figures are the token stage only and
  sit above `docs/benchmarks/silesia.md` where a filter wins (`ooffice` 3.29
  here against 2.94 there, `x-ray` 4.76 against 4.46). Each file ran once, both
  windows side by side on two of the four cores, so the seconds are a ratio and
  not a rate. Corpus: Silesia at the `bench/corpus.toml` pins, whole files,
  read once and tuned against nothing.

  | file | bytes | b/B at 1 MiB | b/B at 2^21 - 1 | delta b/B | delta bytes | secs old | secs new | peak MiB |
  |---|---|---|---|---|---|---|---|---|
  | `dickens` | 10192446 | 2.322154 | 2.275276 | -0.046878 | -2.02% | 15.4 | 19.3 | 231 |
  | `mozilla` | 51220480 | 2.434476 | 2.412161 | -0.022315 | -0.92% | 58.9 | 64.6 | 459 |
  | `mr` | 9970564 | 2.455507 | 2.443035 | -0.012472 | -0.51% | 12.2 | 14.0 | 232 |
  | `nci` | 33553445 | 0.469856 | 0.463437 | -0.006419 | -1.37% | 34.1 | 34.7 | 380 |
  | `ooffice` | 6152192 | 3.291007 | 3.272991 | -0.018015 | -0.55% | 8.1 | 8.8 | 153 |
  | `osdb` | 10085684 | 2.354303 | 2.323704 | -0.030599 | -1.30% | 12.9 | 13.5 | 240 |
  | `reymont` | 6627202 | 1.683773 | 1.643959 | -0.039814 | -2.36% | 8.0 | 8.7 | 149 |
  | `samba` | 21606400 | 1.574440 | 1.545568 | -0.028872 | -1.83% | 23.4 | 24.5 | 389 |
  | `sao` | 7251944 | 5.417021 | 5.403709 | -0.013313 | -0.25% | 14.2 | 16.0 | 224 |
  | `webster` | 41458703 | 1.797425 | 1.758580 | -0.038845 | -2.16% | 49.8 | 56.3 | 414 |
  | `x-ray` | 8474240 | 4.761206 | 4.760693 | -0.000513 | -0.01% | 12.4 | 13.8 | 220 |
  | `xml` | 5345280 | 0.699620 | 0.699630 | +0.000010 | +0.00% | 4.6 | 4.7 | 118 |
  | **12 files** | 211938580 | 2.055643 | 2.032150 | **-0.023492** | -1.14% | 254.0 | 278.9 | |

  Peak MiB is the larger of the two windows, which agree to 1 MiB: the match
  finder's arrays are per position in the block, so reach costs no memory,
  as #1342's charter predicted. Encode time grew 1.02x to 1.25x per file,
  1.10x over the corpus. Train, 4,000,000 bytes per case at seed
  `0xC0FFEE123456789A` (S2-R7's key), the same basis: `markov_h8_2_trap`
  -0.019518, `sqlite_like_records` -0.005138, `x86_dense_code` -0.001004,
  `json_records` -0.000060, `base64_wrapped` +0.001690,
  `interleaved_audio16` **+0.099434**; mean **+0.012567**. Sealed, same
  length at `sealed_seed` of that key: `access_log` +0.000768,
  `gradient_image` +0.000322; mean +0.000545. | Verdict: **rejected**. Both
  sealed kinds regress, and the train mean now regresses too, where S2-R7's
  was a gain, because `interleaved_audio16` is in the set: S2-R3, S2-R4 and
  S2-R7 apply, a sealed regression fails the accept rule whatever the net.
  The finals are not an accept signal (`research/corpus/POLICY.md`: never
  inside the experiment loop) and are recorded because the charter commissions
  one read. | Mechanism: the finals win is reach, repeats between 1 and 2 MiB
  back that real text, sources and databases have and the generators do not,
  largest on the text files (`reymont`, `dickens`, `webster`, `samba`). The
  `interleaved_audio16` loss is not diagnosed; the candidate cause, matches
  between unrelated samples that the DP buys against the fixed bucket-20
  distance tax of S2-A95 and that cost more than they save, is untested. |
  **Open, for the operator:** the policy's sealed set is synthetic and has no
  real long-range structure, the finals have it, and the two disagree in sign.
  Adopting the bump means either a sealed kind drawn from real data, a policy
  change that is the operator's to make, or a gate that keeps the bump off
  `interleaved_audio16`-like inputs, which S2-R9 and S2-R11 found hard for
  other shapes. **Not measured:** a window past the ceiling (a wider
  `OFFSET_BUCKETS`, xz's reach), a block wider than 16 MiB, the shipped path
  with filter trials, the real decoder (its bound rejects the frames), decode
  time. `research/progress.jsonl` it203.
- S2-A127 | ACCEPTED | Issue #1342 step 3, the gate S2-R35 left open, wired.
  Hypothesis: a frame that declares its reach, 1 MiB or `2^21 - 1`, with the
  encoder keeping the wide parse of the winning filter candidate only when
  strictly smaller, shrinks real files with repeats between 1 and 2 MiB back
  and leaves every input where the wide parse loses byte-identical to a
  standard encode, so the sealed set cannot regress. | Mechanism: the gate is
  the trial, not a detector. S2-R9, S2-R11 and S2-A95 each built a signal for
  "far matches pay" and each failed on a data class the signal did not see;
  the encode of the winner at both reaches measures what they guessed, at the
  price of one more parse. `lz::Reach` rides the selector's `kind` top bit
  (ADR-0075, `FORMAT_VERSION` 17), `decode` rejects a distance past the
  declared reach and sizes the streaming ring to it. Input of 1 MiB or less
  has nothing to reach and pays no trial. | Measured, release build, AMD EPYC
  7763 4 logical cores runner, the shipped `compress` path with filter trials
  and the real decoder, every case decoded back and compared. Train, 4,000,000
  bytes at seed `0xC0FFEE123456789A`, bytes main to branch: `markov_h8_2_trap`
  1,127,305 both, `json_records` 230,811 both, `base64_wrapped` 188,253 to
  188,091, `interleaved_audio16` 2,769,000 both, `sqlite_like_records`
  1,611,103 to 1,610,698, `x86_dense_code` 1,155,229 to 1,154,147; mean
  **-0.000550** b/B. Sealed, same length at `sealed_seed` of that key:
  `access_log` 350,417 both, `gradient_image` 2,848,674 both; mean
  **0.000000**. Finals, read once under the charter and not a verdict input
  (`research/corpus/POLICY.md`), whole files at the `bench/corpus.toml` pins,
  bytes main to branch, encode seconds main to branch, one run each: `xml`
  467,470 both, 12.9 to 19.6 s; `reymont` 1,394,850 to 1,361,868 (-2.36%),
  38.3 to 51.6 s; `ooffice` 2,263,365 to 2,246,969 (-0.72%), 40.7 to 53.0 s;
  `mr` 3,060,361 to 3,044,817 (-0.51%), 46.0 to 67.1 s; `x-ray` 4,719,651 to
  4,695,620 (-0.51%), 54.4 to 68.4 s; `sao` 4,909,232 to 4,896,324 (-0.26%),
  58.1 to 80.4 s; `dickens` 2,956,893 to 2,899,385 (-1.94%), 45.2 to 68.4 s;
  `osdb` 2,967,352 to 2,923,188 (-1.49%), 46.5 to 68.0 s; eight files
  22,739,174 to 22,535,641 bytes (-0.90%). Peak RSS within 1% on every file
  (237 to 556 MB). | Verdict: **accepted**. Sealed delta is zero by
  construction and was measured zero, the train mean falls, and no train case
  grows, which S2-R35's blanket bump could not say. Encode costs 1.26x to 1.52x
  wall-clock on these files because the second parse runs after the trials,
  where S2-R35's token-stage 1.10x had no trials to wait behind. The token
  stage's train gains (S2-R35: `markov_h8_2_trap` -0.019518, `sqlite_like_records`
  -0.005138) did not carry to the shipped path: `compress` picks a filter first,
  and the far matches of the raw input are not the far matches of the filtered
  one, `markov_h8_2_trap` shrinking by nothing here. The `interleaved_audio16`
  loss stays undiagnosed and is now unpaid: the gate declines it. | **Not
  measured:** `samba`, `nci`, `webster` and `mozilla` (the shipped path on
  the four largest finals, one block of 16 MiB each or more), decode time of a
  wide frame (the streaming ring's modulus is now dynamic, `baseline_gate --
  speed` owns it), a reach past the offset code's ceiling, running the wide
  trial beside the narrow ones on idle cores to hide the 1.26x to 1.52x.
  `research/progress.jsonl` it204.

- S2-A128 | ACCEPTED | Issue #1342, the four finals S2-A127 left unread, and
  the wide frame's decode time. Hypothesis: the trial's gain carries to the
  four largest Silesia files, and a wide frame decodes no slower than a
  standard one. | Measured, release build, AMD EPYC 7763 4 logical cores
  runner, whole files at the `bench/corpus.toml` pins (SHA-256 verified),
  `compress` and `decompress` of main at `8313225` against its parent
  `73ad3b8`, every output decoded and compared, one run each, sequential.
  Bytes narrow to wide, encode seconds narrow to wide, decode seconds
  narrow to wide, peak RSS KiB narrow to wide: `samba` 4,252,271 to
  4,174,293 (-1.83%), 116.0 to 149.1 s, 8.1 to 8.0 s, 539,680 to 539,708;
  `nci` 1,970,683 to 1,943,762 (-1.37%), 106.8 to 132.9 s, 4.1 to 3.9 s,
  822,468 to 822,636; `webster` 9,314,902 to 9,113,592 (-2.16%), 178.6 to
  229.5 s, 10.4 to 9.7 s, 922,672 to 922,100; `mozilla` 15,488,699 to
  15,349,871 (-0.90%), 300.6 to 385.2 s, 32.9 to 31.6 s, 906,280 to 929,288;
  four files 31,026,555 to 30,581,518 bytes (-1.43%). | Verdict: **accepted**,
  a measurement of S2-A127's accepted gate, not a new candidate; the
  finals are not a verdict input (`research/corpus/POLICY.md`). Every file
  shrinks, encode costs 1.24x to 1.29x, decode time is within 7% either way
  (one run each, so inside the run-to-run noise), peak RSS rises 2.5% on `mozilla`
  and is within 0.1% elsewhere, 929,288 KiB at the highest, under 1 GiB. Against zstd -19 on the same finals
  (`docs/benchmarks/silesia.md` as of 2026-10-19, the narrow numbers
  reproduce its mothergod column to the byte), the gap in b/B closes and
  does not flip: `samba` 0.1324 to 0.1035, `nci` 0.0729 to 0.0665, `webster`
  0.1226 to 0.0837, `mozilla` 0.0651 to 0.0435, `reymont` 0.0560 to 0.0162,
  `dickens` 0.0839 to 0.0388; `xml` unchanged at 0.0213. All seven losses
  to zstd -19 remain, so the reach closes 0.006 to 0.045 b/B of gaps of 0.056
  to 0.132 and the 1 MiB window is part of #1342's correlation, not all of
  it; `nci` gains least in b/B. **Not measured:** a reach past the offset
  code's ceiling, the wide trial beside the narrow
  ones on idle cores, `baseline_gate -- speed` on the wide frame (CI's
  `ratio` and speed gates read it). `research/progress.jsonl` it205.

- S2-A129 | ACCEPTED | Issue #1448, the wide trial beside the narrow ones.
  Hypothesis: a trial thread that finds no candidate left while another
  trial still runs, starting the wide parse of the smallest body finished so
  far, cuts the wall-clock of a file over 1 MiB with output bytes unchanged
  and the peak under the 1 GiB bound, because that thread would otherwise
  idle until the winner is known. | Mechanism: S2-A127's wide parse needs
  the winner, so it ran after every trial and one of two cores idled for
  its whole length. A dry thread cannot know the winner either, but the
  smallest body so far is the winner whenever the running trial loses, and
  then the wide body is ready when the narrow search ends. A wrong guess
  costs the idle thread's time only: the real wide trial starts at once on
  the caller beside the wasted one, so live working sets stay at the
  workers' count, and the payload is the one a serial search writes because
  the guess is only used when it is the winner. No thread starts when every
  trial is finished, so one worker is the old path. | Measured, release
  build, AMD EPYC 9V45 4 logical cores runner (not S2-A128's EPYC 7763; this
  runner encodes `dickens` in 326 s where S2-A127 saw 45 s, so the ratios
  carry and the seconds do not), `mothergod` from stdin, wall-clock and peak
  RSS from `/usr/bin/time`, main at `ead0272` against the branch. A
  3,000,000-byte prefix of Silesia `dickens`, two runs each interleaved: main
  90.68 and 91.17 s, branch 84.03 and 84.18 s (-7.5%); the four trials took
  24.8, 29.1, 28.7 and 33.2 s and the wide parse 28.9 s, so by those times
  one thread runs dry 9 s before the other, which is the 9 s saved. Whole files at the `bench/corpus.toml` pins (SHA-256
  verified), one run each: `dickens` 325.88 to 299.25 s (-8%), 543,604 to
  546,692 KiB; `reymont` 250.60 to 193.60 s (-23%), 353,760 to 400,680 KiB.
  The first 16,777,215 bytes of `webster`, one byte under a block: 479.32
  to 417.62 s (-13%), 877,020 to 877,088 KiB, under the 1,048,576 KiB bound.
  Every output is `cmp`-identical to main's and the decode of the branch's
  equals the input. | Verdict: **accepted**. Output bytes are unchanged by
  construction and by `cmp`, the peak stays under the bound, and none of
  the four inputs slows. The gain is what idle time the schedule leaves, not the whole 1.24x
  to 1.52x: with four equal trials on two threads neither is ever dry before
  the other, and the wide parse still runs alone on one core. Hiding it
  there needs a guess before the narrow trials end, a third working set
  against the 1 GiB bound, or a cheaper wide parse. | **Not measured:** the
  other Silesia files, how often the guess is wrong (the payload cannot show
  it), the tail block of a stream past 16 MiB, one run per file so the
  seconds are inside run-to-run noise on a shared runner, and `reymont`'s
  rise of 47 MB, which the bound permits and no cause was sought for.
  `research/progress.jsonl` it206.
- S2-R36 | REJECTED | Issue #1184, the row kernel as the speed gate's
  calibration. Hypothesis: a kernel shaped like `Literal::mix` (six
  256-entry `u16` rows streamed from a 4.6 MiB table through a
  multiply-accumulate, the next rows chosen from the result) tracks the
  decoder's cost better than S2-A117's dependent-load walk, so the walk's
  33.6% within-model range falls under 10% on the pool's models and
  `speed::MAX_SLOWDOWN` can tighten. | Conditions: #1410 printed the row
  cost beside the walk cost in `baseline_gate -- speed`, both dividing the
  one decode time, so their ratio cancels main's code drift. The table is
  `baseline_gate -- spread` and `spread --rows` over the `ratio` job log of
  the 36 `ci.yml` push runs on main from f505167 through b4ed992 that carry
  both lines. | Measured, per CPU model, runs, median, range: walk, EPYC
  7763 15, 106.64, +26.6%; EPYC 9V74 11, 113.15, +12.9%; EPYC 9V45 6,
  114.69, +4.9%; Xeon Platinum 8573C 1, 110.22; Xeon 6973P-C 1, 106.84;
  Xeon Platinum 8370C 2, 130.94, +2.3%. Rows, EPYC 7763 15, 9.48, +18.0%;
  EPYC 9V74 11, 9.28, +18.0%; EPYC 9V45 6, 9.41, +9.8%; 8573C 1, 7.06;
  6973P-C 1, 6.19; 8370C 2, 8.04, +1.1%. | Verdict: **rejected** on the
  issue's own finish line, a within-model range under 10% on the pool's
  models: of the models with at least 6 runs, rows beat the walk on the
  EPYC 7763 only (18.0% against 26.6%), and are wider on the 9V74 (18.0%
  against 12.9%) and the 9V45 (9.8% against 4.9%). Across models, which is what the one committed
  `BASELINE_DECODE_COST` compares, the row medians span 6.19 to 9.48
  (+53%) against the walk's 106.64 to 130.94 (+23%), so the 8370C problem
  of S2-A117 returns as the 6973P-C at the low end. Waiting for more runs
  cannot rescue it: a range only grows with runs. Reading, untested: the
  4.6 MiB table sits past L2 on some models and inside it on others, so the
  kernel's time follows the cache hierarchy more than the decoder's does. |
  **Not measured:** the 8573C and 6973P-C within-model spread (one run
  each), a profile of where decode time goes, and any other kernel; ten
  `src/` commits landed in the window, so the within-model ranges bound
  noise from above. `Kernel::Rows` is deleted, `MAX_SLOWDOWN` stays 0.25,
  and #1184 stays open on its symptom for the next candidate.
  `research/progress.jsonl` it207.
- S2-R37 | REJECTED | Charter #1688, what an encoder tier ladder buys on
  the Silesia frontier. Hypothesis: some encoder-only tier lands on the
  field's frontier, meaning no gzip, zstd or xz level is both at least as
  good and at least as fast (ROADMAP SPEED's two neighbours). No tier does.
  Journal only, no codec
  change, no flag; the tiers were scratch code, deleted with this verdict. |
  Measured, release build, AMD EPYC 7763 4 logical cores runner (not the
  EPYC 9V74 of `docs/benchmarks/silesia.md`: tier 1 here is 0.156 MB/s
  against its 0.208, so ratios carry and seconds do not), all 12 Silesia
  files at the `bench/corpus.toml` pins, whole, one process at a time under
  `/usr/bin/time -f %M`, every output decoded and compared to its input. The
  same session ran every gzip, zstd and xz level through the bench crate's
  `field::measure`; their sizes equal the published table to the byte.
  Tiers are `codec::encode` variants selected by an environment variable,
  everything else (frames, 16 MiB blocks, two blocks at once, the stored
  floor) the production path. Tier 1 is today's encoder and its 53,117,159
  bytes equal the published 2.005002 b/B.

  | tier | b/B | size vs 1 | encode MB/s | vs 1 | decode MB/s | peak MiB | as good | as fast |
  |---|---|---|---|---|---|---|---|---|
  | 1 today: shortlist trials, wide trial, 3 DP rounds | 2.005002 | 0 | 0.156 | 1.0x | 2.329 | 940 | xz -4 | xz -9e |
  | 5 first filter, wide reach, 3 DP rounds | 2.177389 | +8.6% | 0.655 | 4.2x | 2.042 | 850 | xz -2 | xz -9e |
  | 5b first filter, wide reach, 1 DP round | 2.204857 | +10.0% | 1.114 | 7.2x | 1.967 | 839 | zstd -11 | xz -9e |
  | 2 first filter, narrow reach, 3 DP rounds | 2.205442 | +10.0% | 0.717 | 4.6x | 1.988 | 851 | zstd -11 | xz -9e |
  | 4b first filter, narrow, 2 DP rounds | 2.206924 | +10.1% | 0.915 | 5.9x | 1.973 | 851 | zstd -11 | xz -9e |
  | 4 first filter, narrow, 1 DP round | 2.213141 | +10.4% | 1.216 | 7.8x | 2.000 | 840 | zstd -10 | xz -9e |
  | 3 first filter, `parse_greedy` | 2.361396 | +17.8% | 1.888 | 12.1x | 2.202 | 382 | zstd -6 | xz -9 |

  "First filter" is `select::pick(data)[0]`, the order-1 probe's top
  candidate, one encode and no trial. Tier 4 reads the charter's "next
  largest encode cost after the parse" off S2-A121: the match finder is
  56 to 58% of `parse_optimal` and runs once per DP round, so the cut is
  `DP_ROUNDS` 3 to 1 (4b is 2). Tiers 5 and 5b are not the charter's four:
  they are the attribution rows for tier 2, below. Neighbour speeds on this
  runner, MB/s: xz -4 3.493, xz -2 8.132, zstd -11 26.492, zstd -10 37.535,
  zstd -6 78.187, xz -9e 1.681. | Mechanism, four findings. (1) No rung is on
  the frontier: at its own ratio each competitor neighbour encodes 22.4
  (tier 1 against xz -4), 12.4 (5), 23.8 (5b), 30.9 (4) and 41.4 (3) times
  faster. The ladder buys speed from mothergod's own default and moves no
  neighbour that matters. (2) The floor is the model. Tier 3 spends 112.3 s
  encoding and the decoder, which is the model alone, spends 96 s on the same
  bytes, so the model's cost is 86% of the cheapest tier's encode and no
  parse change goes under it; this is the bound the charter stated, now
  measured. (3) Tier 1 to tier 5 costs +8.6% for 4.2x and is filter
  selection, not reach: of tier 2's +10.0% against tier 1, tier 5 holds
  8.6 points and the narrow reach adds 1.4.
  Per file, 5 against 1: `nci` +50.1%, `mozilla` +21.2%, `ooffice` +12.0%,
  `mr` +1.8%, the other eight within +0.2%. The order-1 probe puts the wrong
  candidate first on those files (`nci` ranks `Delta(70)` first in both
  blocks and a trial beats it by a third; `ooffice` shortlists `Bcj` third),
  which is S1-A1's finding that filter proxies are falsified, priced again.
  (4) The round count is the cheap knob and the wide reach pays for itself:
  3 to 1 rounds is +0.4% of size for 1.7x on the narrow tiers (2 to 4) and
  +1.3% for 1.7x on the wide ones (5 to 5b); the wide reach on top of 4 is
  0.4% smaller for 9% more time (4 to 5b). So 5b is smaller and faster than
  2 and 4b, and 4 buys 9% speed over 5b for 0.4% of size. |
  Verdict: **rejected** as framed, and the ladder's use is as a speed
  dial, not a frontier move. Rungs worth a level flag: 5b (7.2x for +10.0%)
  and 3 (12.1x for +17.8%), one parse each with no trials, both already code
  paths the encoder runs; tier 5 (4.2x for +8.6%) is the cheapest step per
  byte and exists only because trials are expensive, so it waits on the
  lead. Tiers 2 and 4b are beaten by 5b on both axes and 4 is too small a
  step from it to be a rung; none is offered. Decode is the
  same 2.0 to 2.3 MB/s at every rung (the token mix moves it), so a level
  flag changes nothing a decoding user feels. Lead, unrun: choose the filter
  from a trial of a prefix of the block (S2-A121's skip-a-losing-trial), which
  would recover up to the 8.6% tier 5 pays at the cost of one more parse of
  the prefix. | **Not measured:** which candidate won each file under
  tier 1 (the 8.6 points are attributed to the first-ranked pick losing, not to a
  named winner), tier 1's CPU seconds against its wall (it runs two trial
  threads, tiers 2 to 5 run one per block, so a per-core comparison is wider
  than the table), one run per file so seconds sit inside runner noise,
  other corpora, and the 2.9 MB/s decode figure the charter cites against
  this runner's 2.3 (EPYC 9V74 against 7763). The finals were read once as
  a measurement charter and tuned against nothing, so the sealed-validation
  rule has nothing to guard. `research/progress.jsonl` it208.
- S2-A130 | ACCEPTED | Issue #1698, S2-R37's two speed rungs shipped as
  `Level::Fast` and `Level::Fastest`. Hypothesis: the shipped CLI levels
  `-2` and `-1` reproduce S2-R37's tiers 5b and 3 on Silesia, which means the
  library paths carry no cost the scratch tiers did not, and `-3`, the
  default, writes the bytes it wrote before. | Mechanism: the levels are
  encoder-only, so `decode` and `FORMAT_VERSION` are untouched. `Fast` is
  `select::pick(data)[0]`, `Reach::Wide` past `lz::WINDOW` and one DP round;
  `Fastest` is the same filter and `lz::parse_rounds` at zero rounds, which
  is `parse_greedy` itself. The one wire fact a level leaves is the selector's
  reach bit, which a test pins per level. | Measured, release build, AMD
  EPYC 7763 4 logical cores runner (S2-R37's, so its `Best` row carries),
  `mothergod -2 -c` and `mothergod -1 -c` on all 12 Silesia files at the
  `bench/corpus.toml` pins (SHA-256 verified), whole, one process at a time,
  every output decoded and `cmp`-equal to its input. `-2`: 58,411,774 bytes,
  2.204857 b/B, 1.134 MB/s. `-1`: 62,558,853 bytes, 2.361396 b/B, 1.898
  MB/s. Both b/B equal S2-R37's 5b and 3 rows to the last printed digit;
  speeds are 1.02x and 1.01x of its 1.114 and 1.888. `baseline_gate check`:
  12 cases, no regression, output unchanged, so the default level's bytes
  are the ones `bench/baseline.json` records. | Verdict: **accepted**.
  S2-R37's numbers survive the move from scratch code to the shipped path.
  | **Not measured:** `Best` re-timed (its 0.156 MB/s is S2-R37's, same
  runner class), peak RSS of the two levels, decode speed of their frames,
  the levels against the competitor frontier in the published tables (the
  bench crate's reports carry one mothergod row), and any corpus but
  Silesia. `research/progress.jsonl` it209.
- S2-A131 | ACCEPTED | Issue #1710, why `-3` wrote 4,438 bytes where `-2`
  wrote 4,122, and the claim reworded to what holds. Hypothesis: `Best`
  loses to `Fast` on the issue's input because its three DP rounds price
  worse than `Fast`'s one, or because `search` picks the filter at
  `Reach::Standard` and widens only that winner. | Mechanism: the rounds are
  innocent. The filter pick is the cause. The input is 4,000 random bytes,
  1,100,000 zero bytes, the same 4,000 again; only a parse that reaches
  1,104,000 back sees the repeat. `search` ranks candidates by their
  `Reach::Standard` body, and there `Transpose(96)` wins because the
  transposition folds the 1,104,000 distance to 11,500, inside the window,
  while every other candidate is blind to the repeat. `widen` then spends
  the one wide trial on that winner, where the transposed form gains nothing,
  and `Identity` at `Reach::Wide`, the trial `Fast` runs, is never encoded.
  A filter that stands in for reach wins the narrow contest and hides the
  candidate whose wide parse is smaller. | Measured, release build,
  `mothergod -N -c` on the input above (Python `random.seed(7)`,
  `randrange(256)` for the 4,000 bytes; the issue's own draw gave 6,121,
  4,125, 4,439): `-1` 6,121, `-2` 4,122, `-3` 4,438, all `cmp`-equal after
  `-d`. `codec::trial_body` per shortlist candidate, Standard then Wide:
  `Delta(6)` 6,115 and 4,110; `Identity` 6,098 and 4,103; `Reverse` 6,112
  and 4,103; `ReverseDelta(6)` 6,117 and 4,106; `Transpose(96)` 4,426 and
  4,426. `lz::parse_rounds` at `Reach::Wide` on `Identity`, rounds 0 to 5:
  6,092, then 4,103 for every count from one to five, one far match of 128
  bytes at 1,104,000. | Verdict: **accepted**. The three places that promise
  the smallest output unconditionally (the usage line, the module docs and
  `level_digit`'s docs in `src/bin/mothergod.rs`) now say "on real data",
  as `Level::Best`'s docs already did; the encoder is unchanged, so output
  bytes, `FORMAT_VERSION` and `bench/baseline.json` are as before. Fixing
  the selection costs a wide trial per extra candidate, and a wide trial is
  the expensive one (S2-A129: `dickens` 300 s), so the trade is a measured
  experiment of its own, not a docs slice. | **Not measured:** the fix
  itself (widening the shortlist's first candidate too whenever it is not
  the narrow winner, which would make `-3` at most `-2` beyond
  `lz::WINDOW` by construction, filed as #1723), how often the narrow winner is not the
  first candidate on Silesia, and any corpus but this one synthetic input.
  `research/progress.jsonl` it210.
- S2-R38 | REJECTED | Issue #1723, `search` also runs the wide trial of the
  shortlist's first candidate, so `-3` stays at or under `-2` past
  `lz::WINDOW`. Hypothesis: when the narrow winner is not the first
  candidate, the first candidate's wide body beats the winner's best body
  often enough on Silesia to pay for the extra wide trial, and `-3` never
  exceeds `-2` on #1710's input. | Mechanism: S2-A131's cause is a filter
  standing in for reach, `Transpose(96)` folding a 1,104,000 repeat into
  the window. On real data the stand-in does not occur: no Silesia frame
  has a `Transpose` winner, and the 11 frames whose winner is not the first
  candidate (a `Reverse` or `Bcj` or `Delta` where `-2`'s candidate is
  `Identity`, or the reverse) lead by more than reach separates, so the
  first candidate's wide body almost never beats them; that reading is
  untested beyond the one `dickens` flip. The extra trial pays a full wide
  parse on 11 of 19 frames to find that out. | Measured,
  release build, AMD EPYC 9V45 4 logical cores runner (not S2-A130's EPYC
  7763: `-3` over all 12 Silesia files took 834 s here, so ratios carry and
  seconds do not), all 12 Silesia files at the `bench/corpus.toml` pins
  (SHA-256 verified), whole, one process at a time, `mothergod -N -c` from
  stdin under `/usr/bin/time`, main at `9956272` against the branch.
  Champion: `-3` 53,117,159 bytes, no frame larger than `-2`'s, winner not
  the first candidate on 7 of 12 files (`sao`, `ooffice`, `dickens`, `mr`,
  `osdb`, `nci`, `mozilla`) and 11 of 19 frames, read off each frame's
  selector against `-2`'s. Try 1, the extra wide trial whenever the winner
  is not the first candidate, run serially: 53,116,615 bytes, one file
  changed (`dickens` 2,899,385 to 2,898,841, `Reverse` narrow to `Identity`
  wide), -544 bytes or -0.001%, and encode wall 834 to 987 s summed (+18%,
  +27% to +31% on the files that pay it, one run each, so noise is not
  separated); #1710's input `-3` 4,438 to 4,122. Try 2, the extra trial only
  when the winner is a `Transpose`, the mechanism's one case: #1710's input
  4,122, `xml`, `mr` and `dickens` byte-identical to the champion, so no
  Silesia file pays; the other nine have no `Transpose` winner in the
  champion's selectors and are unchanged by construction, not measured.
  `baseline_gate -- delta` on both: train mean +0.000000 bits/byte over 11
  cases, because every case is under `lz::WINDOW` and the widening is gated
  on longer input. | Verdict: **rejected** under the corpus policy's rule,
  accepted only with train improvement: try 1 buys 0.001% of Silesia for
  18% of its encode time, try 2 moves no measured byte. Neither is kept;
  the code is deleted, and `-3` still exceeds `-2` on #1710's input, which
  S2-A131's wording fix already states. | **Not measured:** the sealed set
  (no try fell on train, so none was generated), a corpus with a
  `Transpose` winner over 1 MiB (try 2 stays a candidate the day one
  exists, under a changed condition), the wide trial run on an idle thread
  instead of serially (try 1's seconds are its upper bound, S2-A129 hid up
  to 23% that way), and peak RSS. `research/progress.jsonl` it211 and
  it212.
- S2-A132 | ACCEPTED | Charter #1763 step 1, the capability slice: a
  whole-stream ideal-cost driver. Hypothesis: a candidate model can be
  priced over every byte of a case, no LZ parse before it, against the
  champion's real bitstream on the same bytes, through one function the
  next tries share. | Mechanism: `mothergod_bench::literal_pairing` prices
  inside the parse's literal stream, the denominator S1-L6 says hides the
  repetition a context-mixing path would model. `whole_stream_bits` walks
  the case once, every byte a literal (`Context::after_literal`, so
  `after_copy` never sets), and hands the closure the byte's context, its
  prefix and the byte, so a match model reads history from the driver, not
  a copy of its own. `case_delta_vs_real_bitstream` divides by the case's
  length and subtracts `compress`'s real bits/byte;
  `train_and_sealed_vs_real_bitstream` runs the 11 `baseline::cases()` and
  both sealed kinds through the report `literal_pairing` already returns.
  The case list and the sealed generators moved into one `pair_cases` that
  both drivers call, so the two cannot read different corpora. | Not netted
  out: the candidate pays no frame header, which favours it, and sees raw
  bytes where the champion may have run a filter first, which biases against
  it by a case-dependent amount: on `base64_wrapped` the six experts cost
  1.2617 bits/byte raw and 0.7169 on the unwrapped bytes over the original
  length, 0.545 of that case's delta, and the train mean below includes it. | Verdict: **accepted** on the focused
  tests passing (prefix and context handed per byte, denominator is the case
  length, empty case, same case list as the literal pairing); null deltas,
  as `research/README.md` allows a patch whose purpose is measurement. The
  driver's first run, the six shipped experts over the whole stream with no
  change, gave a train mean of +0.1005 bits/byte against the champion over
  the 11 `baseline::cases()` at `CASE_LEN` 50,000, release build; that
  figure is the first try's starting reading, not a verdict. That run
  also priced both sealed cases once, before this entry was written, so the
  sealed read of the six-expert model is spent for try 1; the numbers are
  not quoted. | **Not
  measured:** a candidate beyond the six experts (the match model of
  S2-R23, hashed orders 3 to 6), any corpus larger than `CASE_LEN`, and the
  speed of a whole-stream path. `research/progress.jsonl` it213.
- S2-A133 | ACCEPTED, unwired | Charter #1763 step 2, the candidate by
  cheap tries (ADR-0070's loop). Hypothesis: a context-mixing path over
  every byte, the shipped experts plus a match model and hashed orders 3
  to 6 under one outer logistic mixer (lpaq1, Matt Mahoney, 2007), prices
  the train cases at least 0.15 b/B below the hybrid's real bitstream and
  holds on the sealed set. | Mechanism: `cm_path::CmPath` takes the wire
  model's own refined probability per bit-tree node through the new
  `Literal::walk_logit_sse` (the walk `encode_logit_sse` and
  `decode_logit_sse` now share), stretches it beside a match model's and
  four hashed order counters' probabilities, and mixes them under weights
  selected by the match length bucket and the nibble; a fresh mixer weighs
  the wire model 1 and the rest 0, so the candidate starts as the wire
  model. The match model follows the most recent verified earlier
  occurrence of the last 6 bytes, which is the repetition S1-L6 says the
  parse removes before a literal model sees it. Tries in order, train mean
  against the real bitstream over the 11 `baseline::cases()` at
  `CASE_LEN` 50,000, each delta against the champion it was applied to:
  it214 the wire walk in place of `ideal_cost_bits_sse`, which is no
  frame's wire path, +0.100477 to +0.048083 (-0.052394, kept: the wire walk
  halves S2-A132's first reading); it215 the
  outer mixer over that one input, -0.012861, kept; it216 the match model,
  -0.063486, kept, the largest move (across it215 and it216, `base64_wrapped`
  +0.697 to +0.306 and `json_records` +0.313 to +0.022);
  it217 to it220 orders 3, 4, 5, 6 one at a time, -0.010702, -0.004852,
  -0.003492, -0.001929, all kept; it221 mixer rate 0.002 to 0.005,
  -0.002583, kept; it222 rate 0.001, +0.008160, reverted; it223 an APM
  whose bins start at one half and take three quarters of the final
  probability, applied to it220's champion in the same batch as it221,
  +0.128300, reverted, because every cold bin drags a confident mix
  toward one bit; it224 rate 0.01, +0.002942, reverted; it225 the APM with
  bins warm-started at their bucket's own probability and an even blend,
  +0.006760, reverted; it226 counter limit 255 to 1023, -0.000149, kept;
  it227 match minimum length 8, +0.001187, reverted (a first read against
  it221's champion gave +0.001177). The kept code reproduces the scratch
  keeper within 0.0002 per case (the hash seeds differ): train mean
  **-0.051999**, sealed `access_log` **-0.153312** and `gradient_image`
  **-0.145958**, both improving, at `sealed_seed(CASE_SEED)` through
  `cm_path::train_and_sealed_vs_real_bitstream`. Per train case: the
  entropy ladder h1 to h6, `markov_h8_2_trap`, `json_records` and
  `interleaved_audio16` fall by 0.099 to 0.338; `sqlite_like_records`
  +0.547, `base64_wrapped` +0.188, `x86_dense_code` +0.118 and
  `entropy_ladder_h8` +0.002 stay above the hybrid. `gradient_image`, the
  sealed case that sank the matched-byte signal three times inside the
  hybrid (S2-R20, S2-R22, S2-R23), improves here; which component carries
  that is not attributed, because the per-try reads were train only. |
  Verdict: **accepted, unwired** under the corpus policy's rule, train
  improvement and no sealed regression. The hypothesis's magnitude is
  **falsified on train**: -0.052, not -0.15. `access_log`, the sealed
  text-shaped kind, met it. Speed, the
  kept code as measured, release build, AMD EPYC 7763 4 logical cores
  runner, the 11 train cases summed, three runs: the candidate prices
  0.138 to 0.144 MB/s, against `compress` 0.169 to 0.171 and `decompress`
  1.177 to 1.180 on the same bytes, so a wired symmetric path as written
  decodes about 8x slower than the hybrid and encodes no faster, against
  the charter's expectation that encode speeds up. Memory: four
  2^22-slot order tables at 6 bytes a slot, 96 MiB, plus the 4 MiB match
  table and the wire model. | **Not measured:** the real coder (ideal
  cost, no frame header, which favours the candidate), the filter bank in
  front of the candidate (the champion filters, the candidate sees raw
  bytes; S2-A132 measured that bias on `base64_wrapped` only), Silesia or
  any case above `CASE_LEN`, the deterministic `stretch`/`squash` a
  decoder needs (ADR-0024; the candidate uses libm `f64`), where the
  candidate's time goes, and each component's share of the sealed gain.
  `research/progress.jsonl` it214 to it227.
- S2-A134 | ACCEPTED | Issue #1775 question 1, deterministic math under
  S2-A133's candidate. Hypothesis: moving `cm_path`'s `stretch` and
  `squash` from libm `f64` onto the codec's own `logistic` pair (ADR-0024)
  moves neither the train mean nor either sealed case by more than 1e-9
  b/B. | Mechanism: every value a decoder would recompute, the six inputs'
  logits and the mixed probability, now comes from `logistic::stretch` and
  `logistic::squash`, IEEE-754 basic operations only; `cost_bits` keeps
  libm `log2`, because it prices a decision a frame would code instead.
  `logistic` widens from `pub(crate)` to `#[doc(hidden)] pub` for the
  caller. Against main, same driver, both read at 12 decimals: train mean
  -0.051999404484 to -0.051999404472 (+1.2e-11), no train case moving
  more than 3.2e-11; sealed `access_log` -1.5e-11, `gradient_image`
  -4e-12. The summed train bits agree to the third decimal. | Verdict:
  **accepted** on its hypothesis; the moves are float rounding, so the
  corpus rule's train-improvement clause has no ratio claim to grade, and
  the sealed set does not regress. Speed, pricing alone over the 11
  `baseline::cases()`, release build, AMD EPYC 7763 4 logical cores
  runner, three interleaved runs: main 0.1353 to 0.1365 MB/s, the codec
  pair 0.1116 to 0.1158, 14% to 18% slower. Untested reading: the codec's
  `ln` is a 14-term series against libm's table-driven one, called six
  times per bit-tree node. | **Not measured:** a faster deterministic
  `ln` (a table over the clamped domain), and #1775's questions 2 to 5.
  `research/progress.jsonl` it228.
- S2-A135 | ACCEPTED, unwired | Issue #1775 question 2, the filter bank
  in front of S2-A133's candidate. Hypothesis: pricing `cm_path` behind
  every filter `filters::select::pick` shortlists and keeping the cheapest,
  the search `codec::encode` runs, closes the train cases S2-A133 left
  above the hybrid (`sqlite_like_records`, `base64_wrapped`,
  `x86_dense_code`) and lowers the train mean without a sealed regression.
  | Mechanism: `whole_stream::case_delta_vs_real_bitstream` now takes a
  model factory, prices each shortlisted filter's bytes through
  `codec::apply_filter` (widened to `pub` for the caller) with a fresh
  model per trial, keeps the fewest bits and divides by the original
  length, so both sides choose among the same filters and S2-A132's raw-
  bytes bias is gone. One try, it229, against main's candidate, same
  driver, 11 `baseline::cases()` at `CASE_LEN` 50,000: train mean
  -0.051999 to **-0.228326** (-0.176326). Per case, with the filter the
  candidate kept: `x86_dense_code` +0.117994 to -0.758014 (`Bcj`),
  `sqlite_like_records` +0.546981 to -0.061588 (`Delta(80)`),
  `base64_wrapped` +0.187716 to -0.072178 (`Base64`), `markov_h8_2_trap`
  -0.150653 to -0.338417 (`Delta(1)`), `interleaved_audio16` -0.004788
  (`Reverse`); `json_records` unchanged (`Identity`); the entropy ladder
  moves under 0.001 per rung (`Reverse`, `Transpose(96)`, and
  `ReverseDelta(95)` on h8, which stays +0.001492, the one train case
  above the hybrid). Sealed, at `sealed_seed(CASE_SEED)` through
  `cm_path::train_and_sealed_vs_real_bitstream`: `access_log` -0.153312,
  unchanged (`Identity` stays cheapest), `gradient_image` -0.145958 to
  **-0.146934**. | Verdict: **accepted, unwired** under the corpus
  policy's rule, train improvement and no sealed regression. The three
  named cases close, so S2-A133's train shortfall against its own
  hypothesis (-0.052, not -0.15) was the filter bias, not the model.
  Untested reading: a context model gains more from a filter than the
  hybrid does where the filter turns structure into short contexts
  (`Delta(1)` on the trap, `Bcj` on code), because the hybrid's parse
  already captures part of that structure as matches. | **Not
  measured:** pricing time behind the filter trials (each case prices once
  per shortlisted filter, two to six here, the multiple the hybrid's
  `Level::Best` search already pays), a cheaper selection than trialing
  every filter, `Transpose`'s column-coding state, which the candidate
  does not model, and #1775's questions 3 to 5.
  `research/progress.jsonl` it229.
- S2-A136 | ACCEPTED, unwired | Issue #1775 question 3, the speed trade
  under S2-A135's candidate, one idea in two tries (ADR-0070): where
  `cm_path` spends its pricing time, and lpaq1's answers to it.
  Hypothesis: the four order tables (24 MiB each, one random slot per
  bit-tree node) cost most of the time a context-mixing decoder would
  pay, and lpaq1's nibble bucket recovers it without a train or sealed
  regression. | Mechanism, measured by ablation over the 11
  `baseline::cases()`, release build, AMD EPYC 9V74 4 logical cores
  runner (`perf` is not permitted there): the full candidate 4.5 s,
  the shipped wire model alone (`Literal::walk_logit_sse` over every byte)
  1.5 s, `logistic::stretch` at six calls per node 0.47 s, and the same
  candidate with cache-sized order tables (2^16 slots) 2.8 s, so table
  misses were about 38% of pricing. Try it231, kept: per order and nibble,
  one hash picks a 96-byte, 32-aligned `Bucket` holding the nibble's 15
  nodes, two cache lines instead of 16 scattered slots, same 24 MiB per
  order, with a 16-bit check that resets the bucket on a collision instead
  of sharing it. Train mean -0.228325694 to -0.228926073 (-0.000600);
  `entropy_ladder_h8`, S2-A135's one train case above the hybrid, goes
  from +0.001492 to -0.000046, so every train case now prices under it.
  Pricing alone, interleaved with main in one session, three pairs: main
  0.116 to 0.120 MB/s, keeper 0.171 to 0.175, 1.45x to 1.49x. Try it230,
  reverted: a 2^16-step `stretch` table for the five counter inputs (the
  wire input kept the exact `stretch`) moved train +7.0e-8 for about 11%
  more speed (one non-interleaved run of three); the loop keeps only a
  falling train mean, and quantizing a logit to the nearest 2^-16 of
  probability buys speed with a little precision. Sealed, the keeper read
  once through `cm_path::train_and_sealed_vs_real_bitstream`:
  `access_log` -0.153312 to -0.154346, `gradient_image` -0.146934 to
  -0.147981. | Verdict: **accepted, unwired**, train improvement and no
  sealed regression. Untested reading: the decode slowdown #1775 states
  shrinks by about the same factor, since a decoder walks the same
  tables. Remaining time, by the same ablation: the wire model about
  half, `stretch` about a seventh. | **Not measured:** `perf` counters (not
  permitted on the runner), lpaq1's two- or three-way bucket replacement
  by count, a finer or interpolated `stretch` table that holds the train
  mean, the wire model's own cost, and #1775's questions 4 and 5.
  `research/progress.jsonl` it230, it231.
- S2-A137 | ACCEPTED | Lead S1-P4, the reach past the offset code's
  ceiling S2-A128 left unmeasured. Hypothesis: a third reach, `Reach::Far`
  to `2^24 - 1` (every distance in a 16 MiB block) with a 24-bucket offset
  alphabet of its own, trialled on the kept candidate after the wide trial
  on input over `2^21 - 1` bytes and kept only when strictly smaller,
  shrinks real files with repeats between 2 and 16 MiB back, and leaves
  every standard and wide body byte-identical, so no input grows. |
  Mechanism: the alphabet is per reach, `floor(log2(window)) + 1`, in both
  the coder's offset models and the parse's price table, because an
  adaptive model's probabilities depend on its alphabet: a scratch probe
  that widened the one shared alphabet to 24 and the wide window to
  `2^24 - 1` at `-2` (no trial) moved `mr` +0.191% and `x-ray` +0.745%
  beside `nci` -3.591% and `webster` -2.195%, and at `-3` on train it grew
  `x86_dense_code` +360 bytes. With the alphabet per reach, every
  `v17-` golden pair re-encodes to its `v18-` frame with only the version
  byte, the selector byte and the check value changed. The reach becomes a
  2-bit field in the selector's `kind` byte (ADR-0078, `FORMAT_VERSION`
  18). | Measured, release build, AMD EPYC 9V74 4 logical cores runner,
  the shipped `mothergod -3 -c` path with filter trials and the real
  decoder, every output decoded and compared, main at `fc023e0` against
  the branch. Train, 4,000,000 bytes at seed `0xC0FFEE123456789A`
  (S2-A127's length, because no `baseline::cases()` case reaches past
  `lz::WINDOW`), bytes main to branch: `base64_wrapped` 188,490 to 188,465,
  `sqlite_like_records` 1,610,659 to 1,610,408, the other four
  byte-identical; mean **-0.000092** b/B. Sealed, read once, same length
  at `sealed_seed` of that key: `access_log` 352,427 and `gradient_image`
  2,848,584, both byte-identical; mean **0.000000**. `baseline_gate --
  write` moved `bench/baseline.json` by digest only, every `bpb` equal.
  Decode cost, `baseline_gate -- speed`, two runs each: main 112.56 and
  112.90, branch 112.31 and 111.43 steps per byte, a delta of -0.86 inside
  the run-to-run spread. Finals, read once and not a verdict input
  (`research/corpus/POLICY.md`), all 12 Silesia files whole at the
  `bench/corpus.toml` pins, serial, bytes main to branch, encode seconds
  main to branch: `dickens` 2,899,385 to 2,858,017 (-1.43%), 53.4 to
  76.1 s; `mozilla` 15,349,871 to 15,160,411 (-1.23%), 306.2 to 394.5 s;
  `mr` 3,044,817 to 3,025,709 (-0.63%), 39.3 to 59.1 s; `nci` 1,943,762 to
  1,905,148 (-1.99%), 108.5 to 137.9 s; `ooffice` 2,246,969 to 2,236,307
  (-0.47%), 41.2 to 52.0 s; `osdb` 2,923,188 to 2,904,840 (-0.63%), 53.4
  to 77.6 s; `reymont` 1,361,868 to 1,341,954 (-1.46%), 33.7 to 49.2 s;
  `samba` 4,174,293 to 4,095,694 (-1.88%), 131.7 to 166.4 s; `sao`
  4,896,324 to 4,887,701 (-0.18%), 57.1 to 83.9 s; `webster` 9,113,592 to
  8,794,766 (-3.50%), 197.2 to 271.3 s; `x-ray` 4,695,620 to 4,675,717
  (-0.42%), 47.5 to 61.8 s; `xml` 467,470 both, 10.8 to 17.3 s; twelve
  files 53,117,159 to 52,353,734 bytes (-1.44%), aggregate 2.005002 to
  1.976185 b/B. Main's bytes reproduce S2-A127 and S2-A128 to the byte.
  Decode seconds within 12% either way, one run each. Peak encode RSS
  within 1% on seven files, up to 960,832 KiB on `webster` (from 882,036),
  under 1 GiB. | Verdict: **accepted**, train improvement and no sealed
  regression, sealed zero by construction and measured zero. Against
  `zstd -19` (`docs/benchmarks/silesia.md` as of 2026-10-26, whose
  mothergod column main reproduces), `reymont` flips from a loss to a win
  (+0.0162 to -0.0079 b/B), and the Silesia aggregate falls below
  `zstd -19`'s 1.996629; six losses remain, each narrower: `dickens`
  +0.0063, `mozilla` +0.0139, `nci` +0.0573, `samba` +0.0744, `webster`
  +0.0222, `xml` +0.0213 (unchanged, its repeats all inside the wide
  reach). Encode costs 1.26x to 1.60x, the third parse running after the
  wide one. | **Not measured:** Canterbury (every file under 2 MiB, so
  byte-identical by construction), the far trial beside the narrow trials
  on idle cores, a far reach at `-2` behind a trial, `memory-check`'s CI
  reading of the new peak, and a far case in `baseline_gate check` beside
  `wide_reach_repeat`. `research/progress.jsonl` it232.
- S2-A138 | ACCEPTED, unwired | Issue #1775 question 4, memory under
  S2-A136's candidate, one idea in eight tries (ADR-0070): what the four
  24 MiB order tables buy, and lpaq1's answers to spending less.
  Hypothesis: lpaq1's packed `StateMap` entry and set-associative bucket
  replacement shrink the order tables without a train or sealed
  regression. | Mechanism: first an ablation of the champion's table size
  at `CASE_LEN`, direct-mapped as S2-A136 left it, train mean against
  2^18 buckets per order: 2^17 +0.000201, 2^16 +0.000619, 2^15 +0.001018,
  2^14 +0.002014, so a direct-mapped table pays ratio at every halving,
  because each collision evicts a live context. Tries in order, train
  mean through `whole_stream::case_delta_vs_real_bitstream`, each delta
  against the champion it was applied to: it233 one `u32` per slot, 22
  probability bits over a 10-bit count (lpaq1's `StateMap` entry), so a
  bucket is 64 bytes and one cache line, -2.5e-7, kept; it234 two-way
  sets, a context keeping the bucket of its pair it owns or else evicting
  the one whose nibble root was seen less, -0.000359, kept, more than the
  last doubling of the direct-mapped table bought; it235 four-way sets,
  -0.0000048, kept; it236 2^18 to 2^17 buckets, -0.0000041, kept; it237
  2^17 to 2^16, -0.0000162, kept; it238 2^16 to 2^15, +0.0000095,
  reverted; it239 2^16 to 2^14, +0.0000515, reverted; it240 eight-way
  sets at 2^16, +0.0000096, reverted. Keeper train mean -0.228926073 to
  **-0.229310545** (-0.000384). Sealed, read once through
  `cm_path::train_and_sealed_vs_real_bitstream`: `access_log` -0.154346
  to **-0.155078**, `gradient_image` -0.147981 to **-0.148004**.
  Untested reading of it236 and it237: under eviction by visits, a
  smaller table forgets contexts seen once sooner, and a fresh one half
  predicts a once-seen context better than its one-sample probability;
  the two halvings moved `entropy_ladder_h4` and `_h6` most, iid sources
  where no order-3 or longer context carries information. | Verdict:
  **accepted, unwired**, train improvement and no sealed regression.
  Memory: the order tables 96 MiB to 16 MiB; peak RSS of pricing the 11
  train cases, one model live at a time, 115,048 to 33,064 KiB. Speed,
  pricing alone over the 11 `baseline::cases()`, release build, AMD EPYC
  7763 4 logical cores runner, three interleaved pairs: main 0.1496 to
  0.1506 MB/s, keeper 0.1653 to 0.1659, 1.10x. | **Not measured:** any
  input longer than `CASE_LEN`. 2^16 buckets is a load per case byte, not
  a size: a Silesia file is 100x to 1,000x longer and would overload it,
  so the wiring slice sizes the tables to the declared length under a
  cap, and the finals (question 5) read that rule. Also not measured: the
  decoder's fallible allocation, which only a wired path has, and the
  match model's 4 MiB table, untouched. `research/progress.jsonl` it233
  to it240.
- S2-A139 | ACCEPTED, unwired | Issue #1775's first wiring step, a
  capability patch: S2-A138's candidate codes through the range coder.
  Hypothesis: the model moves from `bench/` into the codec crate behind
  one walk that pricing, encoding and decoding share, and the moved
  walk prices every train and sealed case exactly as the bench copy did.
  | Mechanism: `cm_path::CmPath::walk` hands each node's clamped mixed
  probability to a callback, as `Literal::walk_logit_sse` does;
  `cm_path::encode` codes each byte's bits through `coder::Encoder`,
  `cm_path::decode` inverts it given the length, and
  `mothergod_bench::cm_path` prices the same walk at ideal cost. The
  decoder checks its declared length against a caller bound before it
  allocates, allocates every table fallibly, and reads only indices its
  own state derives, never a coded bit, so a damaged stream decodes to
  wrong bytes of the asked length. The match model drops a position
  past `u32::MAX` instead of failing a conversion, on both sides alike.
  A pin on one mixed input's coded stream fixes the model the journal's
  numbers were read through. | Verdict: **accepted**, a capability. The
  S2-A133 driver's train and sealed report, run on main and on the moved
  walk, matched case for case to the last bit, the sealed pair being
  S2-A138's keeper; no decision rests on that read. | **Not measured:**
  the real coder's overhead over ideal cost on train or sealed (a test
  bounds it on one text input only); decode speed; any input past
  `CASE_LEN`. Open for the wiring slice, from S2-A138: tables sized to
  the declared length under a cap, a `Method`, `FORMAT_VERSION` 19, its
  ADR and golden fixture, and the finals read. `research/progress.jsonl`
  it241.
- S2-R39 | REJECTED | Issue #1775 question 4's open rule from S2-A138
  and S2-A139: `cm_path`'s order tables sized by the stream's length
  under a cap. Hypothesis: one bucket per stream byte, rounded up to a
  power of two, between 2^16 and 2^20 buckets per order, both sides
  deriving it from the length alone, lowers the train mean past
  `CASE_LEN` without a sealed regression, and moves nothing at or below
  2^16 bytes, so every recorded `CASE_LEN` number holds by construction.
  | Mechanism: `CmPath::new` took the stream's length; the bench pairing
  took a case length (`baseline::cases()`'s kinds and seed at that
  length) and handed each filter trial's model the trial's own byte
  count, what a decoder of that trial is told. An ablation of the cap,
  each train mean against main's fixed 2^16 through
  `whole_stream::case_delta_vs_real_bitstream`, at 1,048,576 and
  2,097,152 bytes per case: it242 cap 2^18, -0.000069 and -0.002441;
  it243 cap 2^19, -0.000048 at 1 MiB only; it244 cap 2^20, the rule as
  hypothesized, -0.000052 and **-0.003458**; it245 cap 2^21, identical at
  1 MiB by construction and -0.003637 at 2 MiB, a further -0.000179 for
  tables of 512 MiB instead of 256, so the keeper kept 2^20 on memory.
  The keeper's 2 MiB train move is mostly one case: `interleaved_audio16`
  -0.187661 to -0.222247 against the hybrid, `json_records` -0.004825,
  `base64_wrapped` -0.001821, `sqlite_like_records` -0.001286, while
  `entropy_ladder_h4` and `_h6` rise by 0.002107 and 0.002131, S2-A138's
  reading from the other side: a bigger table keeps once-seen contexts
  on iid rungs. Sealed, read once for the keeper at 2,097,152 bytes and
  `sealed_seed(CASE_SEED)` through
  `cm_path::train_and_sealed_vs_real_bitstream`, against main read at
  the same length: `access_log` -0.216195 to -0.218149 (-0.001954),
  `gradient_image` -0.225411 to **-0.225307 (+0.000104)**. | Verdict:
  **rejected**, a sealed regression under the corpus policy, though the
  train mean fell at both lengths. Code, tests and the length-taking
  pairing deleted whole; `ORDER_BUCKET_BITS` stays the constant 2^16 and
  its doc points here. Consequence for the wiring slice: the order
  tables are 16 MiB at every length, so the decoder's table allocation
  does not grow with a declared length. Peak RSS of the pricing process
  at 2 MiB, release build, AMD EPYC 9V74 4 logical cores runner: main
  199,824 to 250,148 KiB, cap 2^20 368,136, cap 2^21 644,712; pricing
  time within 3% across caps 2^16 to 2^20 run side by side. | **Not
  measured:** lengths past 2 MiB,
  where the train gain grew from 1 MiB to 2 MiB and the sealed
  trade may differ; cap 2^19 at 2 MiB; a size keyed
  on anything but length; the finals. Untested reading: `gradient_image`
  is smooth 2-D data whose order-3 to order-6 contexts rarely recur
  exactly, the iid rungs' case, so it pays for retention as they do.
  `research/progress.jsonl` it242 to it245.
- S2-A140 | ACCEPTED, unwired | Issue #1775's measurement S2-A139 left
  unmade: the real coder's overhead over ideal cost on train and sealed.
  Hypothesis: `cm_path::encode`'s stream, behind the shortest of the
  filters `select::pick` shortlists, lands within 0.1% and a few bytes of
  the ideal price on every train and sealed case, so S2-A133 to S2-A138's
  verdicts, read at ideal cost, hold on real bitstreams. | Mechanism:
  `mothergod_bench::cm_path::coded_bits` runs the priced driver's filter
  search with `cm_path::encode`'s length in place of the price, and
  `coded_train_and_sealed_vs_real_bitstream` reports it against
  `compress` over the same cases, so a case's coded delta minus its
  priced delta is the coder's overhead. Read once, release build, AMD
  EPYC 7763 4 logical cores runner: the priced side reproduced S2-A138's
  keeper to the last digit recorded (train mean -0.229310545, sealed
  -0.155078 and -0.148004). Coded against `compress`: train mean
  **-0.229221818**, overhead +0.000089; per case +0.000015
  (`json_records`) to +0.000172 (`base64_wrapped`), at `CASE_LEN` at most
  1.1 bytes, the coder's flush and no fraction of the stream. Sealed:
  `access_log` **-0.155040** (+0.000038), `gradient_image` **-0.147840**
  (+0.000164). | Verdict: **accepted**, the hypothesis holds on every
  case; the path's lead over the hybrid survives the real coder. **Not
  measured:** the bytes a frame through the path adds around its stream
  (header and check value, 10 bytes, plus whatever selector and declared
  length the wiring slice's ADR defines), which `compress`'s side already
  pays, so the coded deltas overstate the path by that constant over
  `CASE_LEN`; decode speed; any input past `CASE_LEN`; the finals. Open
  for the wiring slice: a `Method`, `FORMAT_VERSION` 19, its ADR and
  golden fixture. `research/progress.jsonl` it246.
- S2-A141 | ACCEPTED, unwired | Issue #1775 question 3, the decode speed
  S2-A139 to S2-A140 left unmeasured, in the speed gate's own unit.
  Hypothesis: S2-A136's untested reading, that a decoder walking the same
  tables slows by the pricing ratio, holds: issue #1775's 8.4x (S2-A133's
  pricing against `decompress`), times S2-A134's 1.16 and over S2-A136's
  1.47 and S2-A138's 1.10, puts the path's decode near 6.0x the hybrid's.
  | Mechanism: `mothergod_bench::cm_path::decode_seconds` codes each
  `baseline::cases()` case once behind the shortlisted filter whose
  `cm_path::encode` stream is shortest, the trial `coded_bits` keeps, then
  times `cm_path::decode` of that stream through
  `speed::best_decode_seconds`, the gate's own best-of-five loop, now
  shared by `speed::decode_seconds` and checking the last output against
  the expected bytes outside the timer; `decode_costs_vs_hybrid` divides
  both by one `speed::calibration_seconds` run. Read three times in one
  process, release build, AMD EPYC 7763 4 logical cores runner, hybrid
  and path in calibration steps per byte: 104.02 and 706.04, 99.66 and
  685.05, 105.03 and 704.40; the path costs **6.71x to 6.87x** the
  hybrid. | Verdict: **accepted**, a measurement; the reading holds in
  direction and misses by 11% to 14% in magnitude, unattributed, the coder's
  `decode_bit` against pricing's `log2` being one untested difference.
  Consequence for the wiring slice: every train case prices under the
  hybrid at `CASE_LEN` (S2-A136), so a frame kept only when smaller decodes
  every gate case through the path, and `baseline_gate check` reads
  5.7x to 5.9x `speed::BASELINE_DECODE_COST`, past `MAX_SLOWDOWN`'s margin: the
  slice moves the constant with the trade stated, or is rejected on it
  (#907). | **Not measured:** the inverse filter after the stream, which a
  wired frame adds and `decompress`'s side already pays; any input past
  `CASE_LEN`, where the 16 MiB order tables (S2-R39) miss cache by a
  different share; any other CPU model; where decode time goes beyond
  pricing's. `research/progress.jsonl` it247.
- S2-A142 | ACCEPTED | Issue #1775's wiring slice: S2-A138's candidate
  in a frame. Hypothesis: a `Method::Cm` frame, the path behind the
  shortest of `select::pick`'s filters, kept only where strictly smaller
  than `-3`'s `Lz` frame, makes `-4` smaller than `-3` on every train
  and sealed case where the path won at ideal cost and no larger
  anywhere, by S2-A140's coded deltas less the frame bytes around the
  stream. | Mechanism: `cm_path::encode_payload` trial-codes every
  shortlisted filter, up to `workers` at once, and writes a selector
  without a reach, the filtered length, the coded length and the stream;
  `compress_block` at `Level::Extreme` keeps it where it beats the `Lz`
  body; `cm_path::decode_payload` checks the output against
  `cm_path::MAX_OUTPUT_LEN`, 16 MiB, and the stream's
  4096-bytes-per-byte bound before it allocates
  (`FORMAT_VERSION` 19, ADR-0079). The default level is untouched, so the
  decode ratchet does not move. | Measured through
  `mothergod_bench::cm_path::extreme_frames_vs_real_bitstream`, whole
  `-4` frames against `compress`'s, release build, INTEL XEON PLATINUM
  8573C 4 logical cores runner: train mean **-0.225731**, per case
  `entropy_ladder_h1` -0.222400, `_h2` -0.335200, `_h4` -0.313120, `_h6`
  -0.096480, `_h8` 0.000000 (both `Stored`), `markov_h8_2_trap` -0.334560,
  `json_records` -0.114720, `base64_wrapped` -0.068320,
  `interleaved_audio16` -0.180800, `sqlite_like_records` -0.063360,
  `x86_dense_code` -0.754080. Sealed, read once: `access_log`
  **-0.151200**, `gradient_image` **-0.144000**. Against S2-A140's bare
  coded stream the train mean rises 0.003491, about the 24 bytes a `Cm`
  frame adds around its stream, 0.00384 b/B on a case. `baseline_gate --
  write` moved `bench/baseline.json` by digest only, every `bpb` equal,
  and `check` read 108.10 steps per byte, inside the margin. A 4 MiB
  slice of this repository's `git log -p`, not a corpus and not a verdict
  input, one run each: `-3` 791,578 bytes, 21.5 s encode, 0.74 s decode;
  `-4` 698,351 bytes (-11.8%), 64.0 s encode, 21.0 s decode (28x),
  peak encode RSS 277 MB both. Worst-case decode, `cm_path::decode` on
  pseudo-random streams, same runner, one run each: 1 KiB, 512 KiB and
  4 MiB less 64 bytes, each declaring 4 MiB, 5,348, 5,045 and 5,172 ns
  per output byte; 4 KiB declaring 16 MiB, 88.3 s, 5,265 ns per byte.
  The cost is linear and flat across streams, so the 16 MiB ceiling caps
  a hostile frame at under a third of `Lz`'s 314 s; at
  `codec::MAX_DECODED_LEN` it would be about 1,400 s, extrapolated. | Verdict: **accepted**, train
  improvement and no sealed regression, no case
  larger. | **Not measured:** the finals (issue #1824 owns the `-4`
  report row); decode cost on
  real files, where the 28x on text the hybrid matches well says S2-A141's
  6.7x is no ceiling; running the path's trials beside the `Lz`
  search instead of after it. `research/progress.jsonl` it248.
- S2-A143 | ACCEPTED | Issue #1862's fuzz floor: under the fuzz build an
  empty `roundtrip` execution costs about 150 ms against about 0.56 ms in
  release, so `roundtrip` and `frame_recipe` replay seeds instead of
  mutating (#1859). Hypothesis: `try_filled_vec`'s per-element fill of a
  fresh `literal::Literal`'s 2.4M-entry `freq` table is most of it,
  because trace-compares call into the sanitizer runtime on every loop
  iteration, and a fill that stores one 16 KiB chunk element by element
  and memcpys it across the rest removes it without a release cost. |
  Mechanism: `resize` to at most the chunk, then `extend_from_within` of
  at most the chunk until `n`, so the instrumented loop runs at most 4096
  times per table and every copy reads a cache-resident source. Measured
  on an AMD EPYC 9V74 4 logical cores runner, inputs an empty file and
  512 bytes from Python's `random.seed(1862); random.randbytes(512)`,
  sha256 `61a2c062`. Fuzz build (`cargo fuzz build roundtrip`, 0.13.2,
  ASan defaults), the same file five times per run, warm executions,
  three interleaved rounds: empty main 146 to 149 ms, chunk 23 to 26 ms
  (**about 6x**); 512 bytes main 360 to 405 ms, chunk 132 to 163 ms.
  Release, `compress` then `decompress`, minimum of 200 calls, four
  interleaved rounds: empty main 0.556 to 0.561 ms, chunk 0.530 to 0.550
  ms; 512 bytes main 8.81 to 8.93 ms, chunk 8.84 to 9.06 ms, inside each
  other's spread. | Verdict: **accepted**; codec output is byte-identical
  (`tests/golden.rs` unchanged), so ratio deltas are 0 by construction.
  | What remains of an empty fuzz execution is mostly page faults: 20
  empty executions in one process, `/usr/bin/time -v`, 0.59 s system
  against 0.32 s user, 207,349 minor faults, about 10,400 per execution.
  Untested reading: ASan's quarantine keeps freed tables from reuse, so
  each call faults in fresh pages where glibc in release reuses its heap.
  The floor is still about 40x release, past #1862's "within 10x". |
  **Not measured:** smaller fresh tables, an `ASAN_OPTIONS` quarantine
  size. `research/progress.jsonl` it249.
- S2-R40 | REJECTED | Issue #1862's alternatives to S2-A143's chunk copy.
  Hypothesis: a doubling fill (store one element, then `extend_from_within`
  the whole filled prefix until `n`, about `log2(n)` memcpys) fixes the
  fuzz floor as well at no release cost. | Mechanism: same runner, inputs
  and method as S2-A143, interleaved with it. Fuzz build: empty 21 to 23
  ms, 512 bytes 129 to 151 ms, level with the chunk copy. Release: empty
  **0.669 to 0.677 ms** against main's 0.558 to 0.561 ms (+0.11 ms, about
  20%); 512 bytes 8.99 to 9.11 ms, above both other builds in every
  round. The source of the last copies is megabytes, past cache, so each
  copy reads as much as it writes from memory where a 16 KiB source
  stays in L1. | Verdict: **rejected** on the release cost. A second
  candidate, storing `freq` as count minus one so a fresh table is
  zeros, was rejected unmeasured: without `unsafe`, which the crate
  forbids, a fallible allocation cannot ask the OS for zeroed pages, so
  the memset remains, and every hot read of `freq` gains a `+1`. |
  Conditions: a crate that admits `unsafe` for `alloc_zeroed` reopens
  the second candidate. `research/progress.jsonl` it250.
- S2-A144 | ACCEPTED | Issue #1775 question 5, the finals S2-A142 left
  unread, through #1824's `-4` row. Hypothesis: S2-A142's train and
  sealed lead carries to the finals, `-4` smaller than `-3` on both
  aggregates, at S2-A141's decode cost or worse on real text. |
  Measured by `bench-report.yml` run 41994577267 at `d2c0a92`, the
  frontier sections of `docs/benchmarks/silesia.md` and `canterbury.md`
  as published in `4300dab`, release build, AMD EPYC 7763 4 logical
  cores runner, every process alone, one pass. Per level b/B, encode
  MB/s, decode MB/s, peak MiB. Silesia, 211,938,580 bytes: `-3`
  1.976185, 0.134, 2.363, 951.7; `-4` **1.736011** (-0.240174, -12.2%),
  0.043, 0.163, 951.7. Canterbury, 2,810,784 bytes: `-3` 1.347100,
  0.251, 3.517, 56.6; `-4` **1.143402** (-0.203698, -15.1%), 0.055,
  0.356, 81.9. | Verdict: **accepted**, a measurement of S2-A142's
  accepted level, not a new candidate; the finals are not a verdict
  input (`research/corpus/POLICY.md`). Both aggregates sit under xz
  -9e's, 1.829058 and 1.403395. The price is 3.1x and 4.6x the default's
  encode time and 14.5x and 9.9x its decode time: above S2-A141's 6.7x
  on the gate cases, under S2-A142's 28x on one text slice. Silesia's
  peak RSS is equal at both levels and under 1 GiB. The pass took 170
  minutes, 10 under the 180 cap `bench-report.yml` carried before
  d2c0a92 ("bench-report: the pass cap is 300 minutes, room for the -4
  row (#1857)") and 130 under the 300 it carries now; #1857's
  extrapolated 188 overstated it by 18. | **Not measured:** `-4` per file, which
  the reports do not print, so which files keep a `Cm` frame and whether
  `-4` wins or ties every file against zstd -19 is unread; run-to-run
  spread. ADR-0080 decides the default switch ADR-0079 deferred to this
  read: the default stays `-3`. `research/progress.jsonl` it251.
- S2-A145 | ACCEPTED | Lead S1-P4, the far case in `baseline_gate check`
  that S2-A137 left unmeasured. Hypothesis: a gate input whose repeat sits
  past `lz::WIDE_WINDOW` and inside `lz::FAR_WINDOW`, on an input longer
  than `WIDE_WINDOW`, pins the far trial the way `wide_reach_repeat` pins
  the wide one (#1434), so a far-trial regression fails the `ratio` check
  where every other gate case cannot feel it. | Mechanism: the two long
  cases are one table, `baseline::REACH_CASES`, each a `ReachCase` naming
  the widest reach that cannot see its repeat; the distance derives from
  that reach's window, so `wide_reach_repeat` keeps its 1,376,256 bytes
  and its digest, and `far_reach_repeat` is 2,424,831 bytes. Measured,
  release build, AMD EPYC 9V74 4 logical cores runner, main at `d8f77c2`:
  `far_reach_repeat` compresses to 270,247 bytes (0.891599 b/B) against
  401,454 for the same input with its second block XORed by `0x5A`, the
  131,072-byte block saved by the far reach. With the far trial disabled
  in `codec.rs` (scratch, reverted) `baseline_gate check` fails on it,
  0.891599 to 1.183809 b/B (+0.292210, tolerance 0.02). Gate wall time
  17.4 to 38.7 s, peak RSS 79 to 181 MiB, one run each. | Verdict:
  **accepted**; codec output unchanged, the twelve old cases byte-identical
  in `bench/baseline.json`, so ratio deltas are 0 by construction. |
  **Not measured:** the `ratio` job's time on CI's runner.
  `research/progress.jsonl` it252.
- S2-A146 | ACCEPTED | Lead S1-P4, the far trial beside the narrow and
  wide trials that S2-A137 left unmeasured. Hypothesis: on a block over
  `lz::WIDE_WINDOW` encoded with two workers, the far trial runs beside
  the wide one instead of after it, which cuts encode wall-clock with
  output bytes unchanged and peak RSS under the 1 GiB bound, because the
  far trial ran alone after `widen` while one of two cores idled. |
  Mechanism: `widen` takes the far trial over from the removed
  `reach_far`. A right guess (S2-A129) is already the wide trial, so the
  caller runs the far trial while it finishes. With no guess and two
  workers, the far trial goes to a second thread while the caller runs
  the wide one. A wrong guess still holds a working set until the scope
  ends, so the far trial waits until after the wide one, as before. Live
  trials never pass `workers`, and the payload is the serial one because
  each reach is kept only when strictly smaller, whichever thread ran it.
  A stream's blocks before the last encode with one worker (`write.rs`),
  so only a single-block input gains. | Measured, release build, AMD EPYC
  9V45 4 logical cores runner, `mothergod -3 -c` from stdin, wall-clock
  and peak RSS from `/usr/bin/time`, main at `25054a6` against the
  branch, Silesia files at the `bench/corpus.toml` pins (SHA-256
  verified), two rounds interleaved, the second in reverse order. First
  16,777,215 bytes of `webster`: main 103.41 and 86.33 s, branch 76.21
  and 75.06 s (-26% and -13%); peak 887,012 and 880,812 KiB against
  880,784 and 880,676 KiB. `dickens`: main 61.62 and 58.18 s, branch
  53.25 and 49.71 s (-14% and -15%); peak 546,460 and 543,560 KiB against
  543,536 and 546,500 KiB. Whole `webster`, three blocks, one run each:
  main 201.94 s, branch 208.32 s, inside noise, peak 881,888 and 882,132
  KiB. Every output is `cmp`-identical to main's (`dickens` 2,858,017 and
  whole `webster` 8,794,766 bytes, S2-A137's), and the branch's decodes
  equal the inputs. | Verdict: **accepted**; codec output unchanged, so
  ratio deltas are 0 by construction. Main's two `webster` prefix runs
  differ by 17 s, so the spread is wide and the gain sits between 13% and
  26%. | **Not measured:** the other Silesia files, the tail block of a
  stream when nothing is left in flight, and how often the guess is
  wrong, which the payload cannot show. `research/progress.jsonl` it253.
- S2-A147 | ACCEPTED | Lead S1-P4, the capability S2-A137's unmeasured
  "far reach at `-2` behind a trial" lacks. Hypothesis: `baseline_gate
  measure` and `delta` taking `--level <1-4>`, `--len <bytes>` and
  `--sealed` make a wired change visible only at a level or past
  `lz::WIDE_WINDOW` measurable by the bench crate's try and keeper
  drivers, where S2-A127 and S2-A137 read their 4,000,000-byte cases
  outside it, and leave the default read byte-identical. | Mechanism: a
  `baseline::Probe` names the case set, the level and the length; the
  train cases are `cases()`' generators at that length, and the sealed
  cases have one generator, `baseline::sealed_cases`, which the pairing
  drivers now read at `CASE_LEN` instead of a private copy. Every case in
  one probe has one length, so the mean's denominator stays one length
  (`research/README.md`). A `delta` file records no options, so it is
  read with the options that wrote it. | Measured, release build, AMD
  EPYC 9V74 4 logical cores runner, main at `70725da` against the branch:
  `measure` with no option prints a file `cmp`-identical to main's.
  `measure --level 2 --len 4000000` took 98.70 s at 202,524 KiB peak RSS
  for the eleven train cases; `delta` of that file under the same options
  printed every case at +0.000000, mean +0.000000. `baseline_gate check`
  passes, 13 cases, output unchanged. No sealed case was generated. |
  Verdict: **accepted**, a capability patch with no comparable benchmark,
  so both deltas are null. | **Not measured:** the far reach at `-2`
  itself, and the 4,000,000-byte sealed read's time.
  `research/progress.jsonl` it254.
- S2-A148 | ACCEPTED | Lead S1-P4, a guard on S2-A147's keeper read
  (issue #1892). Hypothesis: `baseline_gate delta` exiting 1 when the
  file lacks a case the probe measured stops a sealed read of a train
  file from printing `sealed mean +0.000000 over 0 cases` and exiting 0,
  a null delta a research loop would read as "no move". | Mechanism:
  `deltas` pairs only names on both sides and `mean_delta` of none is
  `0.0`, so a case-set mismatch printed a mean over a subset or over
  nothing. The mean's denominator is now every measured case or there is
  no mean; a case only the file holds is still skipped, so
  `bench/baseline.json`, which adds the reach cases, still reads. A
  mismatched `--level` or `--len` keeps the case names and stays
  undetected, because the file records no options; recording them
  changes `bench/baseline.json`'s format and is its own decision. |
  Measured, release build, AMD EPYC 9V74 4 logical cores runner, main at
  `8c274d4` against the branch: the issue's repro, `measure --len 20000`
  then `delta` of it with `--sealed --len 20000`, exits 1 naming both
  sealed cases missing; `delta` of it with `--len 20000` and `delta
  bench/baseline.json` each print the train mean over 11 cases, exit 0.
  | Verdict: **accepted**, a capability patch with no comparable
  benchmark, so both deltas are null. | **Not measured:** the far reach
  at `-2` itself, still S2-A147's open measurement.
  `research/progress.jsonl` it255.
- S2-A149 | ACCEPTED | Lead S1-P4, the guard S2-A148 left as its own
  decision (issue #1894). Hypothesis: `measure` recording its probe (set,
  level, length) in the file, and `delta` refusing a file whose record
  differs from its own options, stops a mismatched `--level` or `--len`
  from printing a mean that is the gap between two unrelated reads of
  an unchanged codec. | Mechanism: the case names agree whatever the
  options, so S2-A148's missing-case check had nothing to disagree on.
  `Snapshot` now carries `probe`, written first under the key `"probe"`
  and parsed back, and `delta` compares it before measuring, so a
  refusal costs no measurement. `bench/baseline.json` keeps no record:
  its reach cases are no probe's read, and a record there would be a
  second statement of what `check` always measures, free to drift from
  it. An absent record reads as the default probe, which the gate's
  train cases are. `check`'s comparison is unchanged. | Measured,
  release build, AMD EPYC 9V45 runner, main at `91821ee` against the
  branch: the issue's repro, `measure --len 20000` then `delta` of it
  with `--len 50000`, with `--len 20000 --level 2` and with `--len 20000
  --sealed`, each exits 1 naming both options; with `--len 20000` it
  prints the train mean over 11 cases, exit 0; `delta
  bench/baseline.json` prints the mean over 11 cases and with `--len
  20000` refuses; `baseline_gate check` passes, 13 cases, output unchanged.
  | Verdict: **accepted**, a capability patch with no comparable
  benchmark, so both deltas are null. | **Not measured:** the far reach
  at `-2` itself, still S2-A147's open measurement.
  `research/progress.jsonl` it256.
- S2-R41 | REJECTED | Lead S1-P4, the far reach at `-2` that S2-A137 left
  unmeasured and S2-A147 to S2-A149 built the read for. Hypothesis:
  `Level::Fast` reaching `Reach::Far` on input longer than
  `lz::WIDE_WINDOW` shrinks the train cases at 4,000,000 bytes, either as
  its one parse or as a second parse kept only when strictly smaller. |
  Mechanism: a loop session (ADR-0070), two tries, `baseline_gate measure`
  and `delta` at `--level 2 --len 4000000`, release build, AMD EPYC 9V45 4
  logical cores runner, main at `4a0220c` as champion. Try 1, it257, the
  far reach as `-2`'s one parse: train **+0.000774** b/B, reverted. Nine
  of 11 cases grow (`x86_dense_code` +0.002976, `entropy_ladder_h4`
  +0.002716), `markov_h8_2_trap` falls 0.000302 and the incompressible
  `entropy_ladder_h8` is unchanged: S2-A137's alphabet cost, 24 offset
  buckets where the wide reach has 21, in the parse's prices and the
  coder's models. How much is the alphabet and how much is far matches
  the one-round parse buys was not split. Try 2, it258, the wide parse
  kept and a far parse after it, the far body kept only when strictly
  smaller, so no case can grow: train **-0.000027**, all of it
  `markov_h8_2_trap` (-0.000302); the keeper. Sealed, read once:
  `access_log` unchanged, `gradient_image` -0.000200, mean **-0.000100**.
  Encode cost, the gate's wall time, one run each: train 57.88 to 125.66 s
  (2.17x), sealed 13.63 to 29.17 s (2.14x); peak RSS 202,676 to 218,004
  KiB on train. | Verdict: **rejected** on the encode trade; the corpus
  policy alone would accept. `-2` is S2-R37's tier 5b, one parse and no
  trial, a speed rung (S2-A130). A stream's blocks before a lone last one
  encode with one worker (`write.rs`), so a second parse runs serially on
  every block over 2 MiB, and on the gate's inputs it more than doubled
  encode time for a gain on 2 of 13 cases, none past 0.0003 b/B. Code
  deleted with the verdict. | Conditions: a cheap predictor of a far win
  reopens it, so the second parse runs only where it pays; S2-R11's
  long-range detector is the one such predictor tried, for the wide
  reach, and it failed. **Not measured:** the finals at `-2`, and
  wall time on a single-block input with the far parse on a second
  thread. `research/progress.jsonl` it257, it258.
- S2-A150 | ACCEPTED | ADR-0077's live thread, the model: lpaq1's
  contexts the path lacked. Hypothesis: hashed tables for a word context,
  order 2 and a word pair, mixed beside `cm_path`'s orders 3 to 6, lower
  the train mean against the hybrid's real bitstream without a sealed
  regression, most on the text-shaped cases. | Mechanism: a loop session
  (ADR-0070), each try a change to `CmPath` priced through
  `whole_stream::case_delta_vs_real_bitstream` over `baseline::cases()` at
  `CASE_LEN`, release build, AMD EPYC 9V45 4 logical cores runner, main at
  `ad4c5b9` as champion, train mean -0.229311 against the hybrid. Tries in
  order, each delta against the champion it was applied to: it259 a word
  context, the letters since the last non-letter, case folded, after
  that non-letter (lpaq1), **-0.003538**, kept; it260 hashed order 2,
  **-0.003489**, kept; it261 order 1, +0.000467, reverted, because the wire
  model already carries order 1 and the redundant input costs most where
  nothing is predictable (`entropy_ladder_h8` +0.003130); it262 dropping
  order 5 for lpaq1's own set, +0.000180, reverted, because order 5 carries
  the structured cases (`json_records` +0.004204); it263 a word pair, the
  previous word and the current one with the non-letters between skipped
  (paq8), **-0.003253**, kept. The keeper, main plus it259, it260 and
  it263, against main: train **-0.010280**, `json_records` -0.049766,
  `base64_wrapped` -0.037818, `entropy_ladder_h4` -0.019706, while
  `entropy_ladder_h8` rises 0.005264, `entropy_ladder_h1` 0.003762 and
  `interleaved_audio16` 0.000565. Sealed, read once through
  `cm_path::train_and_sealed_vs_real_bitstream` at
  `sealed_seed(CASE_SEED)`, main read the same way on the same runner:
  `access_log` -0.155078 to -0.181121 (**-0.026043**), `gradient_image`
  -0.148004 to -0.173845 (**-0.025841**). The tries scanned each word back
  from the prefix's end, which is quadratic on a long run of letters; the
  shipped `Words` keeps both hashes as running state, one update per
  byte, and reproduces every train and sealed number above to six
  decimals. Whole `-4` frames through
  `cm_path::extreme_frames_vs_real_bitstream`, same runner, against main:
  train **-0.010764**, both sealed kinds -0.025920; `entropy_ladder_h1`'s
  frame grows 24 bytes and `interleaved_audio16`'s 3, both still smaller
  than `-3`'s. Decode cost through `cm_path::decode_costs_vs_hybrid`, three
  interleaved reads each: the path 738.3 to 739.2 calibration steps per
  byte on main, 871.7 to 872.8 on the keeper (**+133.7**, about 18%); the
  hybrid's 111.4 to 112.3 both ways, and `baseline_gate check` passes with
  `bench/baseline.json` moved by digest only. Worst-case decode,
  `cm_path::decode` on pseudo-random streams, release build, AMD EPYC
  7763 4 logical cores runner: 4 KiB declaring the 16 MiB
  `MAX_OUTPUT_LEN`, main 91.36 and 91.42 s, the keeper 116.39 and
  116.87 s, interleaved (**+27%**, more than the calibration unit's 18%
  says); the keeper at 1 KiB, 512 KiB and 4 MiB less 64 bytes, each
  declaring 4 MiB, one run each, 6,405, 6,783 and 6,887 ns per byte.
  The hostile frame at the cap now costs about 37% of `Lz`'s 314 s at
  `codec::MAX_DECODED_LEN`, a figure read on an earlier build and
  another runner, where S2-A142 left it under a third. | Verdict: **accepted**,
  train improvement and no sealed regression, wired as `FORMAT_VERSION`
  20 (ADR-0081). | **Not measured:** the finals at `-4`; the word
  contexts' share of the sealed gain against order 2's, because the
  per-try reads were train only; a word defined past ASCII letters.
  `research/progress.jsonl` it259 to it263.
- S2-R42 | REJECTED | Lead S1-P4, S2-R41's reopening condition: a cheap
  predictor of a far win. Hypothesis: the rate of matches past
  `lz::WINDOW` in `-2`'s own one-round wide parse predicts where a far
  second parse wins, so gating S2-R41's try 2 on it keeps that try's
  train gain at near-zero encode cost on the cases it cannot help. |
  Mechanism: a loop session (ADR-0070), one try, it264, `baseline_gate
  measure` and `delta` at `--level 2 --len 4000000`, release build, AMD
  EPYC 9V45 4 logical cores runner, main at `865a489` as champion. A
  diagnostic first, on train only: the far parse at one round beside the
  wide one shrinks only `markov_h8_2_trap` (151 bytes) and grows the other
  ten, by up to 1,488 bytes; the far parse at `DP_ROUNDS` shrinks 8 of 11,
  the extra rounds and not the reach. Matches past `lz::WINDOW` per 2,048
  bytes past it: `markov_h8_2_trap` 1.305, every losing case at or under
  `entropy_ladder_h1`'s 0.581. The try: the far parse runs when that rate
  exceeds 1.0, the far body kept only when strictly smaller. Train
  **-0.000027** b/B, all of it `markov_h8_2_trap` (-0.000302), S2-R41's
  try 2 gain in full; gate wall time 72.20 to 65.52 s, one run each,
  because the far parse ran on one case of eleven. Sealed, read once:
  `access_log` and `gradient_image` unchanged, mean **+0.000000**, wall
  time 12.86 to 13.24 s. Read after the verdict, tuning nothing, the
  sealed rates are `access_log` 0.897, where S2-R41 found the far parse
  gains nothing, and `gradient_image` 0.008, the one sealed case it
  shrinks: the statistic ranks them backwards. | Verdict: **rejected**;
  the corpus policy alone would accept, train down and no sealed
  regression. The train gain is the one point the threshold was fit to,
  so it is not evidence, and out of sample the gate found 0 of 1 far
  wins. Mechanism of failure: the 1 to 2 MiB band the wide parse sees
  does not predict the 2 to 16 MiB band it cannot, because structure
  whose recurrence lies past `lz::WIDE_WINDOW` (`gradient_image`) leaves
  no matches inside it, and chance recurrence on a low-order source
  (`markov_h8_2_trap`) fills both bands alike. Code deleted with the
  verdict. | Conditions: a predictor that reads the 2 to 16 MiB band
  itself, a sampled hash of anchors at those distances, is the
  untested form; S2-R11's detector read the 1 to 2 MiB band for the wide
  reach. The prize is small: S2-R41's ungated far parse moved 2 of 13
  cases, none past 0.0003 b/B. `research/progress.jsonl` it264.
- S2-A151 | ACCEPTED | ADR-0077's live thread, the model: lpaq1's
  calibration stage and paq8's record and sparse contexts, which the path
  lacked. Hypothesis: calibration tables after the outer mixer and
  contexts keyed on a detected record length and on byte columns at fixed
  strides lower the train mean against the hybrid's real bitstream
  without a sealed regression, most on the record and sample cases. |
  Mechanism: a loop session (ADR-0070), each try a change to `CmPath`
  priced through `whole_stream::case_delta_vs_real_bitstream` over
  `baseline::cases()` at `CASE_LEN`, release build, AMD EPYC 7763 4
  logical cores runner, main at `6562598` as champion, train mean
  -0.239591 against the hybrid, S2-A150's keeper reproduced. Tries in
  order, each delta against the champion it was applied to: it265 an APM
  keyed on the bit-tree node, blended `(p + 3 a) / 4`, **-0.009852**, kept;
  it266 a second APM keyed on the last byte and the node, averaged in,
  **-0.005259**, kept; it267 a second mixer selected by the node, its
  output averaged in the logit domain, +0.002501, reverted, because 256
  weight sets learn too slowly at `CASE_LEN` and halve the match-selected
  mixer's weight (`json_records` +0.011939); it268 the counter limit 1023
  to 255, +0.000305, reverted; it269 a sparse context of bytes 3 and 2
  back, **-0.003777**, kept; it270 bytes 2 and 4 back, **-0.025355**, kept,
  `interleaved_audio16` -0.250889; it271 the mixer step 0.005 to 0.0035,
  +0.001245, reverted; it272 the step to 0.007, **-0.000427**, kept by the
  loop's rule with 8 of 11 cases rising; it273 bytes 4 and 8 back,
  **-0.005889**, kept; it274 a third APM keyed on 8 bits of the order-2 hash,
  **-0.000194**, kept, nearly all of it the iid `entropy_ladder_h8`; it275
  paq8's record model, a length from three equal gaps between repeats of
  one byte value, keyed with one record above and the last byte,
  **-0.015947**, kept, `sqlite_like_records` -0.118136; it276 one and two
  records above, **-0.012005**, kept; it277 a text column context, the byte
  above in the previous line, +0.000528, reverted, because no train case
  has aligned lines and it collapses to order 1 (it261's redundancy);
  it278 a fourth APM keyed on the match model's state, **-0.001921**, kept;
  it279 and it280 the match minimum length 6 to 8 and to 5, +0.000355 and
  +0.000090, reverted. The keeper, main plus the ten kept tries, against
  main: train **-0.080626**, `interleaved_audio16` -0.299222,
  `sqlite_like_records` -0.279871, `json_records` -0.131476,
  `base64_wrapped` -0.107152, while `entropy_ladder_h8` rises 0.015767.
  Sealed, read once through `cm_path::train_and_sealed_vs_real_bitstream`
  at `sealed_seed(CASE_SEED)`, main read the same way on the same runner:
  `access_log` -0.181121 to -0.260453 (**-0.079332**), `gradient_image`
  -0.173845 to -0.235188 (**-0.061343**). The shipped code names the
  contexts and folds the four tables into one `Calibration`, and
  reproduces every train and sealed number above to six decimals. Whole
  `-4` frames through `cm_path::extreme_frames_vs_real_bitstream`, same
  runner, against main: train **-0.082065**, `access_log` -0.079360,
  `gradient_image` -0.061280, no case growing (`entropy_ladder_h8` stays
  stored). Decode cost through `cm_path::decode_costs_vs_hybrid`, three
  interleaved reads each: the path 710.1 to 777.4 calibration steps per
  byte on main, 1364.6 to 1397.8 on the keeper (**+617.0** at the
  medians, about 80%); the hybrid's 90.6 to 105.9 both ways.
  Worst-case decode, `cm_path::decode` on a pseudo-random 4 KiB stream
  declaring the 16 MiB `MAX_OUTPUT_LEN`, interleaved: main 114.88 and
  114.40 s, the keeper 205.79 and 204.13 s (**+79%**), about 65% of `Lz`'s
  314 s at `codec::MAX_DECODED_LEN`; the keeper at 1 KiB, 512 KiB and 4 MiB
  less 64 bytes, each declaring 4 MiB, one run each, 11,955, 12,077 and
  12,096 ns per byte. | Verdict: **accepted**, train improvement and no
  sealed regression, wired as `FORMAT_VERSION` 21 (ADR-0082). |
  **Not measured:** the finals at `-4`; each try's share of the sealed
  gain, because the per-try reads were train only; whether it272's step
  and it274's table, the two smallest kept gains, pay on the sealed set
  alone. `research/progress.jsonl` it265 to it280.
- S2-A152 | ACCEPTED | ADR-0077's live thread, the model: paq8l's
  indirect and record-position contexts, its linear-domain and bias
  inputs, and its mixer selection by context depth, which the path lacked.
  Hypothesis: contexts of what followed the last bytes' earlier
  occurrences and of the position within a record, each context fed twice
  to a mixer whose weights are chosen by how long a context the hashed
  orders hold, lower the train mean against the hybrid's real bitstream
  without a sealed regression, most on the record and sample cases. |
  Mechanism: a loop session (ADR-0070), each try a change to `CmPath`
  priced through `whole_stream::case_delta_vs_real_bitstream` over
  `baseline::cases()` at `CASE_LEN`, release build, AMD EPYC 9V45 4
  logical cores runner, main at `0804a33` as champion, train mean
  -0.320217 against the hybrid, S2-A151's keeper reproduced. Tries in
  order, each delta against the champion it was applied to: it281
  paq8l's indirect contexts, the last byte and the last two bytes each
  with the two bytes that followed their last two occurrences,
  **-0.003537**, kept; it282 a constant bias input, **-0.000593**, kept;
  it283 hashed order 8, **-0.000160**, kept; it284 each context fed again
  as `2 (p - 1/2)`, paq8's linear-domain input, **-0.001170**, kept; it285
  a second match model with a 24-byte minimum, -0.0000001, below the
  records' six-decimal resolution and counted as no fall, reverted; no
  case moved past 0.00016, consistent with the long model predicting what
  the 6-byte one does at `CASE_LEN`, which was not read; it286 and it287 the linear scale 2 to 4 and to 1,
  +0.000672 and +0.000560, reverted; it288 a sparse context of the last
  four bytes' high nibbles (paq8l), **-0.000686**, kept; it289 bytes 1
  and 3 back, +0.000364, reverted, `interleaved_audio16` +0.001331 and
  `entropy_ladder_h6` +0.001066 outweighing small falls on four cases; it290 weight sets also selected by the
  longest order whose slot has learned, **-0.000769**, kept,
  `sqlite_like_records` -0.020; it291 the 21 length buckets in that
  selector coarsened to three match classes, **-0.000340**, kept, 21 sets
  per nibble half in place of 147; it292 a fifth
  calibration table keyed on that order, **-0.000266**, kept; it293 the
  indirect context for the last three bytes, hashed, **-0.000238**, kept;
  it294 the position within a record with one record above,
  **-0.003479**, kept, `interleaved_audio16` -0.019, `sqlite_like_records`
  -0.021; it295 that position with the last byte, +0.000405, reverted;
  it296 the position alone, **-0.000240**, kept; it297 the mixer step
  0.007 to 0.005, **-0.000485**, kept, the input count having about
  doubled; it298 the step to 0.004, +0.000424, reverted; it299 paq8l's
  distance model, the distances to the last zero, space and newline with
  the last byte, +0.000047, reverted, small rises spread over nine cases,
  most on `entropy_ladder_h2` and `markov_h8_2_trap`, an input with
  little to say costing its learning noise; it300 digits counted as
  letters in words, +0.000190, reverted, `json_records` +0.001486 and
  `base64_wrapped` +0.000439, the two cases whose letter runs meet digits,
  which then join the word and its pair; it301 the position with one and two records above,
  **-0.001095**, kept; it302 dropping S2-A151's record column now that
  it301 keys the same bytes by position, +0.000863, reverted,
  `json_records` +0.004970 and `base64_wrapped` +0.004849, whose rows are
  not fixed width, so a position counted from the stream's start drifts
  where the bytes a record above do not (inferred, not isolated). The
  keeper,
  main plus the thirteen kept tries, against main: train **-0.013058**,
  `sqlite_like_records` -0.072961, `json_records` -0.027382,
  `interleaved_audio16` -0.020995, `base64_wrapped` -0.013434,
  `x86_dense_code` -0.007000, while `entropy_ladder_h8` rises 0.004802,
  `entropy_ladder_h1` 0.000510, `markov_h8_2_trap` 0.000249 and
  `entropy_ladder_h2` 0.000181. Sealed, read once through
  `cm_path::train_and_sealed_vs_real_bitstream` at
  `sealed_seed(CASE_SEED)`, main read the same way on the same runner:
  `access_log` -0.260453 to -0.313554 (**-0.053101**), `gradient_image`
  -0.235188 to -0.310263 (**-0.075075**). The shipped code names the
  contexts, folds the indirect state into one `Indirect` and the column
  into `Records::column`, and reproduces the keeper's train mean to nine
  decimals. Whole `-4` frames through
  `cm_path::extreme_frames_vs_real_bitstream`, same runner, against main:
  train **-0.013513**, `access_log` -0.052880, `gradient_image`
  -0.075200; `entropy_ladder_h1`'s frame grows 4 bytes,
  `entropy_ladder_h2`'s and `markov_h8_2_trap`'s 1 each, and the
  3,000-byte `extreme-delta-samples` golden input 14 (2427 to 2441), the
  warm-up S1-L4 predicts for more inputs on less data. Decode cost
  through `cm_path::decode_costs_vs_hybrid`, three interleaved reads
  each: the path 1478.0 to 1553.7 calibration steps per byte on main,
  1922.7 to 2068.0 on the keeper (**+450.1** at the medians, about 29%);
  the hybrid's 109.8 to 116.2 both ways. Worst-case decode,
  `cm_path::decode` on a pseudo-random 4 KiB stream declaring the 16 MiB
  `MAX_OUTPUT_LEN`, same runner, interleaved: main 143.32 and 136.31 s,
  the keeper 180.90 and 174.71 s (**+27%**); the keeper at 1 KiB, 512 KiB
  and 4 MiB less 64 bytes, each declaring 4 MiB, one run each, 10,692,
  10,868 and 10,600 ns per byte. S2-A151's 205 s on an EPYC 7763 scales
  to about 260 s there, about 83% of `Lz`'s 314 s, an estimate across
  runners and builds. | Verdict: **accepted**, train improvement and no
  sealed regression, wired as `FORMAT_VERSION` 22 (ADR-0083).
  | **Not measured:** the finals at `-4`; each try's share of the sealed gain,
  because the per-try reads were train only; `Lz`'s worst case on this
  runner, so the 83% is a cross-runner estimate. `research/progress.jsonl`
  it281 to it302.
- S2-A153 | ACCEPTED | ADR-0077's live thread, the capability its model
  sessions lacked (issue #1915): the hostile decode of each coded method
  at its ceiling, timed by the bench crate on one CPU. S2-A150 to S2-A152
  each timed `Cm`'s worst case with scratch code and compared it with
  `Lz`'s 314 s from S2-A27, read on a retired literal path, another build
  and another runner. | Mechanism: `mothergod_bench::hostile` builds two
  payloads with `Candidate::Identity`. `Lz` gets an empty range-coded
  stream, read as zero bits, so every flag decodes to a literal, with a
  token count equal to the declared length. `Cm` gets the fewest
  pseudo-random stream bytes `cm_path::MAX_EXPANSION` admits, now `pub`
  for this. `hostile_decode` times one decode of each at its ceiling and
  exits non-zero when `Cm`'s exceeds `Lz`'s. A decode that errs or
  stops short panics, so a rejection is never reported as a time. Before
  the full read, a scratch read through the same `time` with a
  `Transpose` selector at 8 MiB: `Identity` 3,130 and 3,139 ns per byte,
  `Transpose` at 2, 4 and 96 columns 1,571 to 1,582. So `Identity`'s
  `decode_logit_sse` is the dearer literal, and the column path is not
  `Lz`'s worst case. The full read, release build, AMD EPYC 7763 4
  logical cores runner, main at `df405fc`, version 22, one run: `Lz` at
  256 MiB **843.04 s**, 3,141 ns per byte; `Cm` at 16 MiB **267.21 s**,
  15,927 ns per byte; `Cm` is **32%** of `Lz`. | Verdict: **accepted**
  (`kind: "patch"`, null deltas). Two figures were wrong. `Lz`'s worst
  case is 2.7x the 314 s `codec::MAX_DECODED_LEN`'s doc quoted. S2-A152's
  "about 83% of `Lz`'s" was really 32%, because its `Lz` term was stale and
  its `Cm` term (about 260 s, scaled across runners) was close. Both docs
  now quote the bin's read. | **Not measured:** other CPUs; whether a
  non-zero `Lz` stream that still decodes all literals costs more than
  zero bits; a second run of either. `research/progress.jsonl` it303.
- S2-R43 | REJECTED | Charter #1922 question 1, where the default level's
  decode second goes on Silesia. Hypothesis, ROADMAP M9's route as
  written: the decoder is the literal model (S2-R37's 86%), so a new
  literal coder alone at the bar's rate brings `-3` to half of xz -9e's
  decode rate. The first half holds; the second does not. Journal only,
  no codec change; the counting build was scratch, deleted with this
  verdict. | Measured, main at `6283612`, version 22, release build with
  line tables only (codegen unchanged), AMD EPYC 9V45, every process
  pinned to one CPU, all 12 Silesia files at the `bench/corpus.toml`
  pins, 211,938,580 bytes. `mothergod -3` wrote 52,353,734 bytes
  (1.976 b/B, the published figure) and every decode compared equal.
  `-3` decodes the set in **58.97 s** (3.59 MB/s); xz 5.8.3 `-9e -T1`
  in **1.55 s** (136.6 MB/s, 48,456,004 bytes, the published 1.829). The
  bar on this CPU is 3.10 s, a **19.0x** cut. `perf record -F 999`,
  59,319 samples over the 12 decodes, by symbol after inlining; the
  out-of-line `floor`, `round` and `fma` leaves are assigned by call site,
  each one in the literal walk only:

  | stage | share | s |
  |---|---|---|
  | literal: SSE, two `locate`s per node, each `stretch(p)` and a recomputed `stretch_bound()`, plus `floor` | 23.5% | 13.8 |
  | literal: `logistic_mix_node`, six `stretch` per node | 21.5% | 12.7 |
  | literal: `expert_prefix_sums`, 6 x 256 serial adds per byte | 15.7% | 9.3 |
  | literal: walk closure, squash, refine, bin update, gradient, EMAs | 10.9% | 6.4 |
  | literal: `decode_bit` and its `round` | 8.0% | 4.7 |
  | literal: `fma` calls, `exp`, weight and bank update, rest | 6.6% | 3.9 |
  | token and copy: offset raw bits, one range division per bit | 3.7% | 2.2 |
  | token and copy: flag, length, slot, bucket `Model::decode` | 3.0% | 1.7 |
  | token and copy: byte-at-a-time copy loop, `after_copy` | 2.4% | 1.4 |
  | token and copy: libc `memcpy`, output writes | 3.4% | 2.0 |
  | inverse filter, frames, kernel, rest | 1.4% | 0.8 |

  Per byte class, from a scratch build counting tokens in
  `decode_tokens`, whose sums equal each file's length: 21,088,971 literal
  bytes (**9.95%** of output) and 190,849,609 copied bytes in 10,545,518
  match and 2,858,223 rep tokens. The literal path (86.1%) costs
  **2,409 ns per literal byte**; the token and copy path (12.5%) costs
  549 ns per copy token, 38.5 ns per copied byte. | Mechanism, three
  findings. (1) The token and copy path alone takes **7.35 s, 2.4x the
  whole 3.10 s budget**, so a literal coder at zero cost still misses the
  bar. Its cost is coder shape, not memory traffic: `Model::decode` walks
  a frequency table linearly, offsets code their raw bits one range
  division each, the copy pushes one byte per iteration, and token flags
  decode once per literal too. (2) The literal budget is at most 147 ns
  per literal byte with the token and copy path at zero, 16x under
  today's, before any of it is spent on that path. That prices question
  2: eight adaptive binary decisions with no mixing, candidate (a), is
  the class whose per-byte work fits; (b) and (c) stretch and squash per
  expert per bit, and their cost against 147 ns is untested. (3) Part of
  today's literal path is work the format does not require, and cutting
  it leaves the bitstream bit-identical: `stretch_bound()` is a constant
  evaluated twice per node, `refine` and `update` each `locate` the same
  `(context, p)`, the prefix rebuild computes 1,536 serial sums where the
  walk reads three per expert per node, and `floor`, `round` and `fma`
  are calls on the baseline x86-64 target. The SSE and prefix stages
  together hold 39.2% of decode time, so removing them whole bounds the
  win at 1.64x, nowhere near 19x: it does not change the route.
  Condition changed against S2-A78: that entry judged `Literal::mix`'s
  cumulative table, and the logistic walk S1-P8 shipped (S2-A102) reads
  range sums per expert, which need no table. |
  Verdict: **rejected** as framed. M9's wiring slice is an entropy
  back end for the default level, literals and tokens both, and a copy
  loop, not a literal coder alone. Question 2 prices the token coder
  beside the literal class. | **Not measured:** other CPUs; the published
  runner (EPYC 9V74), whose bar reads 34.4 MB/s against 2.447;
  multi-worker decode; Canterbury; whether (3)'s cuts compose to the
  sum of their shares. `research/progress.jsonl` it304. The range
  division on the bit paths: S2-A175. The table at version 23: S2-A178.
  The one-bit refill loop, batched and slower: S2-R47. The table at
  version 25: S2-A189. Class (a) with matched
  literals, the stage table at version 26: S2-R52.
- S2-A154 | ACCEPTED | Charter #1922's measurement, the capability its
  pricing lacked (issue #1930): S2-R43's stage table from one command,
  `cargo run -p mothergod-bench --release --bin decode_profile --
  <file>...`, after `sudo sysctl kernel.perf_event_paranoid=1` on a hosted
  runner. S2-R43 came from `perf record` typed once and a symbol-to-stage
  split done by hand after inlining, and its review could not re-run it.
  | Mechanism: the bin builds the CLI with line tables only into
  `target/profile`, compresses each file at `-3`, decodes it under `perf
  record -g -F 999` pinned to the last CPU, and fails on a decode that
  differs from its file. `mothergod_bench::decode_profile` reads `perf
  script --inline`: each sample goes to the first stage a rule names
  along its leaf's inline chain, innermost first, so `ln` inlined into
  `stretch` lands in `locate` or `logistic_mix_node` by its caller, and
  `expert_prefix_sums` separates from the rest of `decode_logit_sse`.
  Seconds are `task-clock` periods, CPU time. A test holds every rule to
  a function defined in `src/`, so a rename fails CI rather than moving
  time to `rest`. Two departures from S2-R43's hand split: out-of-line
  `floor`, `round` and `fma` are one `libm` row, because a release build
  has no frame pointers and the caller past the leaf is unreliable; libc
  and kernel time are separate rows. | Measured, main at `5e0b369`,
  version 22, AMD EPYC 7763, CPU 3, perf 7.0.14, nine Silesia files at
  the `bench/corpus.toml` pins (all but mozilla, samba and webster, held
  out for the session's time cap), 97,652,997 bytes, every decode equal,
  38,486 samples, 38.52 CPU s: `locate` 19.8%, `logistic_mix_node`
  24.6%, `expert_prefix_sums` 13.8%, walk 7.0%, `decode_bit` 3.7%,
  literal rest 6.5%, libm 5.6%, `Model::decode` and the token loop 3.1%,
  offset bits 3.5%, copy 2.3%, libc 6.9%, kernel 0.6%, rest 2.6%. The
  same top three stages as S2-R43, mix ahead of SSE here where SSE led
  there; SSE plus prefix, the bound on #1928's win, reads 33.6% against
  39.2%, without the `floor` calls S2-R43 counted in SSE. | Verdict:
  **accepted** (`kind: "patch"`, null deltas), the capability tests
  passing. | **Not measured:** all 12 files in one run (about 25 minutes
  on this runner); the per-byte-class split and LLVM's loop-vectorize
  remarks, #1930's other two outputs; a second run or CPU.
  `research/progress.jsonl` it305.
- S2-A155 | ACCEPTED | Issue #1956: the `-4` changelog bullet's train,
  sealed and decode figures re-read at version 22. Hypothesis: S2-A142's
  version 19 figures plus the three model entries since (S2-A150 to
  S2-A152, #1905, #1909, #1912) predict version 22's: about 0.333 b/B
  train, about 0.30 sealed, decode about 18x `-3`'s on the gate cases. |
  Mechanism: S2-A142's and S2-A141's own drivers, unchanged, from a scratch
  test: `cm_path::extreme_frames_vs_real_bitstream` once, then
  `cm_path::decode_costs_vs_hybrid` three times. | Measured, main at
  `6e51dcd`, version 22, release build, AMD EPYC 7763 4 logical cores
  runner: train mean **-0.332073**, `x86_dense_code` -0.792320,
  `interleaved_audio16` -0.500480, `sqlite_like_records` -0.422080,
  `entropy_ladder_h8` 0.000000 (the hybrid's frame kept), every other case
  between -0.113280 and -0.351200; sealed `access_log` **-0.309600**,
  `gradient_image` **-0.306400**. Decode, calibration steps per byte,
  hybrid then path: 119.0 and 2072.0, 119.0 and 2080.3, 116.6 and 2039.7,
  ratios **17.41**, 17.48, 17.50. | Verdict: **accepted**, a measurement:
  the train mean lands within 0.001 of the sum of the four recorded
  deltas, the sealed pair within 0.01, and decode at 17.5x under the
  18.4x to 18.9x that compounding the three entries' decode rises onto
  S2-A141's 6.7x to 6.9x predicts; those rises were read on an EPYC 9V45
  and against different champions, which would explain the gap (inferred,
  not isolated). | **Not measured:** the
  4 MiB `git log -p` slice of S2-A142, which the bullet drops for the
  Silesia report rows; any runner but this one. `research/progress.jsonl`
  it306.
- S2-A156 | ACCEPTED | Issue #1928's first row, the SSE share of S2-R43's
  bit-identical cuts: each literal node locates its calibration bins once,
  against a stretch bound evaluated once per process. Hypothesis:
  `Logit::position` ran two `ln` series per call, `stretch_bound()` and
  `stretch(p)`, and `refine` and `update` each located the same `(context,
  p)`, so a node paid four where one does; cutting three, plus `floor`'s
  out-of-line call, lowers the default level's decode cost on the gate
  cases by a share near S2-A154's `locate` row. | Mechanism:
  `sse::Table::refine_then_update` locates once, reads, hands the refined
  probability to the caller's coder, and writes at the same pair;
  `Literal::walk_logit_sse` and `bittree::walk_sse` call it. The bound is
  a `LazyLock`; `split_position` truncates instead of calling `floor`,
  equal because both spacings clamp `scaled` into `[0, 32]` first. `-4`'s
  five tables still locate per call and gain the bound only. Bit-identity:
  `tests/golden.rs` unchanged and passing, and two unit tests hold the
  fused step to the two calls bit for bit under both spacings. |
  Measured, release build, AMD EPYC 9V45 runner, one process each, three
  reads: `cm_path::decode_costs_vs_hybrid` hybrid **103.5, 103.7, 103.4**
  calibration steps per byte against main's (`45e68eb`) 113.8, 114.9,
  111.5, pooled means 8.7% less; the path 1958.6, 1968.7, 2043.1 against
  2081.8, 2079.0, 1987.4, inside its own spread; so `-4`'s decode reads
  18.92x, 18.98x, 19.76x the hybrid's against 18.29x, 18.09x, 17.82x.
  `baseline_gate -- speed` separately: 101.85, 103.99 against 117.20,
  111.66, 111.38. Five alternating pairs, main `e288f7f` then branch,
  Intel Xeon Platinum 8573C runner: 109.55/101.72, 110.44/99.68,
  114.64/99.54, 107.62/102.87, 107.73/102.82, so 4.4% to 13.2% per pair
  and 7.9% on the pooled means; "about 8%" is what the readings carry. |
  Verdict: **accepted** (`kind: "patch"`, null
  deltas, bytes unchanged).
  | **Not measured:** `decode_profile` on Silesia, which
  needs the runner's sudo; encode, which runs the same walk; the 840 s
  hostile `-3` cap reading the changelog cites; any CPU but this one.
  #1928's second row, the per-byte prefix table, is its own slice.
  `research/progress.jsonl` it307.
- S2-A157 | ACCEPTED | Issue #1928's second row, the per-byte prefix
  table of S2-R43's bit-identical cuts: the literal walk sums each node's
  upper half and carries each expert's range mass down the tree.
  Hypothesis: `expert_prefix_sums` zeroed and filled a 6 x 257 `u64` table
  per literal byte, 1,536 serial additions where the eight nodes read three
  entries per expert, so summing `freq[mid..hi]` per node, 255 entries per
  expert per byte in sums the compiler may vectorize, lowers the default
  level's decode cost on the gate cases by a share near S2-A154's prefix
  row. | Mechanism: `upper_half_masses` sums each expert's bank row over
  `[mid, hi)` in `u32`; the root's range mass is the bank's `total`, its
  row's sum by `Literal::total`'s invariant, and a child's is the parent's
  upper sum or the parent's mass minus it. Each mass is an exact integer at
  most the bank's `u32` total, so `logistic_mix_node` divides the same two
  integers the table gave it. `decode_profile`'s prefix row names the
  helper; written with `array::map` it compiled to an out-of-line
  `try_map` whose samples landed in `rest`, so it is a loop. Bit-identity:
  `tests/golden.rs` unchanged and passing. | Measured, main at
  `74ce960`, version 22, release build, AMD EPYC 9V74 runner.
  `baseline_gate -- speed`, three alternating pairs, main then branch:
  106.96/94.99, 107.90/95.41, 104.16/92.60 calibration steps per byte,
  11.1% to 11.6% per pair, 11.3% on the pooled means; its fp kernel line
  64.88/57.56, 65.22/57.79, 65.65/57.64. `decode_profile` on Silesia
  `xml` and `dickens` at the `bench/corpus.toml` pins, 15,537,726 bytes,
  CPU 3, one run each: main 2.66 CPU s, `expert_prefix_sums` 13.2% (0.35 s),
  libc 7.3% (0.19 s); branch 2.31 s, `upper_half_masses` 5.4% (0.12 s),
  libc 0.3% (0.01 s), 13.2% less in total. The libc row's fall is the
  table's zeroing, a `memset` call on this target (inferred from the row
  alone, not isolated). | Verdict: **accepted** (`kind: "patch"`, null
  deltas, bytes unchanged).
  | **Not measured:** the other ten Silesia files; any CPU but this one; encode, which runs the same walk; the
  column expert's `mix7` path, which builds its own table. Read in the same
  profile, not this slice's: since S2-A156 the SSE row reads near zero,
  `Logit::position` out of line in `rest` and `interpolate` and `learn`
  inlined under the walk's rule. #1928's third row, the out-of-line
  `round` and `fma`, is its own slice. `research/progress.jsonl` it308.
- S2-A158 | ACCEPTED | Charter #1922's per-byte-class split, the second
  of #1930's outputs S2-A154 left unmeasured: `decode_profile` prints the
  stage table's seconds per token class beside it. S2-R43 counted tokens
  in a scratch build of `decode_tokens`, deleted with its verdict. |
  Mechanism: `codec::byte_classes` (`#[doc(hidden)]`) walks a stream's
  frames as `decompress` does and runs each `Lz` frame's token loop
  through a sink that wraps the whole-buffer one and counts literals,
  copies and copied bytes; `decode` and the streaming decode run their
  sinks bare, so their loop is unchanged. `Stored` and `Cm` frames count
  as untokened bytes from their headers. `Stage::class` charges each row
  as S2-R43 did, literal stages and libm to literals, token and copy
  stages to copies, but leaves libc, kernel and rest in neither, because
  since #1972 libc is output writes for both classes and no longer the
  walk's table `memset` (S2-A157). Tests: the counts sum to the header's
  token count and declared length; a `Stored` frame and a two-frame
  stream count whole; the counting decode rejects exactly what `decode`
  rejects over every truncation and bit flip of an Identity payload,
  and fails with the length check deleted. | Measured, main at
  `1eb2599`, version 22, AMD EPYC 7763, CPU 3, perf 7.0.14, one `-3`
  decode of a 3,127,452-byte text file (every tracked `.md` and `.rs`
  concatenated), 663 samples: 176,257 literal bytes at **2,709.0 ns per
  byte**, 237,510 copy tokens writing 2,951,195 bytes at **611.1 ns per
  token**, 49.2 ns per copied byte, 0.04 s in neither; literals and
  copied bytes sum to the file's length. | Verdict: **accepted**
  (`kind: "patch"`, null deltas), the capability tests passing. |
  **Not measured:** Silesia, which S2-R43's 2,409 and 549 ns read;
  LLVM's loop-vectorize remarks, #1930's last bin output; a second run or
  CPU. `research/progress.jsonl` it309.
- S2-R44 | REJECTED | Charter #1922 question 2, class (a): an LZMA-class
  literal coder, one adaptive binary probability per bit-tree node keyed
  by a few context bits, no mixing and no calibration. Hypothesis: the
  class S2-R43 found to fit the bar's per-byte work also fits rung 1's
  room, so its literal cost against the default level's stays near zero
  on train. | Mechanism: after Pavlov's LZMA literal coder (LZMA SDK,
  `lzma-specification.txt`), keyed by `prev1 >> (8 - lc)` and
  `position mod 2^lp`, 256 nodes per key. Each node holds `p`, the
  integer 11-bit probability of a 0 bit, starting at 1024. A shift try
  updates `p += (target - p) >> shift`, `>>` arithmetic (rounding toward
  minus infinity), target 2048 after a 0 and 0 after a 1, then clamps
  `p` to `[31, 2017]`, LZMA's own fixed points at shift 5: the floor
  binds at every shift, the ceiling at shift 4 alone. A count try
  updates `p += (target - p) / (min(n, 30) + c)`, the quotient truncated
  toward zero, `n` the node's earlier updates, same clamp. A bit costs
  `-log2(p / 2048)` as a 0 and `-log2(1 - p / 2048)` as a 1, with no
  cost clamp. LZMA's own `p -= p >> 5` rounds the step after a 1 toward
  zero instead and reads it310 +0.177761, not the figure below (issue
  #1991). A scratch caller priced it through `literal_pairing` against
  `Literal::walk_logit_sse` under a fresh `SurpriseLogisticMix` per
  case, both sides ideal cost, and was deleted with this verdict; the
  rule above was recovered after the fact by reproducing every figure
  below to six digits at `a125fa5`. LZMA's matched-literal mode is
  absent, because `literal_pairing`'s `Context` carries no byte at rep0. |
  Measured, main at `ee8b1ac`, version 22, train mean against main, then
  the try's delta against the champion it was applied to: it310 lc 3, lp
  0, shift 5, xz's default, **+0.178734**, kept as the class's entry
  point; it311 lc 8, +0.240245 (+0.061511), reverted; it312 shift 4,
  +0.201495 (+0.022761), reverted; it313 a count-based rate 1/(n + 1.5)
  down to 1/31.5, `n` capped at 30, +0.195653 (+0.016919), reverted
  (its `progress.jsonl` line says 1/32; the 1/32 floor reads +0.195340);
  it314 the same at 1/(n + 2), +0.187271 (+0.008537), reverted; it315
  lc 8 at it314's rate, +0.247250 (+0.068516), reverted; it316 lp 2,
  **+0.162900**
  (-0.015834), kept; it317 lc 0, lp 2, +0.199894 (+0.036994), reverted.
  The keeper, lc 3, lp 2, shift 5, through
  `literal_pairing::train_and_sealed_delta_bpb`: train +0.162900, sealed
  `access_log` **+0.028675**, `gradient_image` **+0.181632**. Two train
  cases fall, `entropy_ladder_h8` -0.005383 and `sqlite_like_records`
  -0.012262; the largest rises are `interleaved_audio16` +0.903631,
  `markov_h8_2_trap` +0.372171 and `x86_dense_code` +0.332033. Pooled
  over train's literal bytes the keeper costs **+0.407 bits per literal
  byte**. The best of the seven settings per case, what an encoder
  choosing them per frame could reach with its header unpriced, means
  +0.091509, still +0.805025 on `interleaved_audio16` and +0.208716 on
  `x86_dense_code`. | No fixed key covers the set, which is S1-L4's
  bias and variance at 50,000 bytes: lc 8 with a count rate wins the
  markov trap (-0.063024) and loses `entropy_ladder_h8` (+0.582645),
  where lc 8 at shift 5 does the reverse (+0.369078, -0.037888). The mix
  chooses among orders per byte; one bit tree cannot. Audio is not
  explained by key choice: the keeper's key is the alignment expert's
  with one prev-byte bit fewer, and pays +0.90 (inferred: the blend of
  orders carries it, not isolated). Against the room, inferred across
  corpora: rung 1 leaves 0.020 b/B on Silesia's 211,938,580 bytes, 0.201
  bits per literal byte at S2-R43's 21,088,971, before any goes to a
  token coder; the keeper spends twice that on train. | Verdict:
  **rejected**, the corpus policy's, train and sealed both rising. Class
  (a), LZMA's literal coder short of its matched-literal mode, does not
  fit rung 1's room on train; what would is a per-byte choice among
  orders, the work (b) and (c) do. | **Not
  measured:** matched-literal mode, which needs rep0's byte in
  `literal_pairing`'s `Context`; decode cost, the pricer being unwired;
  Silesia's literal stream; real coder against ideal cost.
  `research/progress.jsonl` it310 to it317. The matched-literal mode,
  priced against version 26: S2-R52.
- S2-A159 | ACCEPTED, unwired | Charter #1922 question 2, class (b): an
  lpaq-class bit-level literal coder, three adaptive experts mixed in the
  logit domain and calibrated by one APM. Hypothesis: the per-byte choice
  among orders that S2-R44 found class (a) lacks, done per bit by a small
  mixer, brings the literal cost inside rung 1's room with no per-symbol
  table. | Mechanism, after Mahoney's lpaq1 (2007), cut to three experts:
  `mothergod::literal::bit_mix::BitMix`. Each expert holds one probability
  per bit-tree node of its key, stored `f32`, starting at one half and
  updated `p += (bit - p) / (n + 1.5)`, `n` the slot's earlier updates
  capped at 1023 (`cm_path::Counter`, unchanged). Keys: the previous byte;
  the byte two back; the alignment key, position mod 4 and the previous
  byte's high nibble. 576 keys, no hashing. Per node each expert's `p` is
  clamped to `[1/4096, 1 - 1/4096]` and stretched; with a constant 1/4
  they are four inputs dotted with one of 256 weight vectors, selected by
  depth and the wire model's weight key (the previous byte's high nibble,
  after-copy), every weight starting at 0.2; `p = clamp(squash(dot))`. An
  APM per node, 33 bins over stretch -8 to 8 at 1/2, each starting at the
  `squash` of its own stretch, interpolates at `stretch(p)` held to
  +-7.999; the coded probability is `clamp((p + 3a) / 4)`. After the bit:
  the two bins each move `0.01 * interpolation weight * (bit - bin)`; each
  weight moves `0.04 * (bit - p) * input` (`logistic_gradient_step`);
  each expert's slot updates. `stretch` and `squash` are
  `crate::logistic`'s. `mothergod_bench::bit_mix` prices it against
  `Literal::walk_logit_sse` under a fresh `SurpriseLogisticMix`, both
  sides ideal cost through `literal_pairing`. | Measured, main at
  `944417b`, version 22, train mean against main, then each try's delta
  against the champion it was applied to. Kept: it318 orders 0, 1 and
  exact 2, sets by node, no APM, limit 127, rate 0.02, weights 0.3,
  **+0.063844**, the class's entry point; it319 alignment for order 0
  (-0.027181); it322 sets by depth and weight key (-0.007422); it325 the
  APM by node (-0.011934); it328 limit 1023 (-0.000047); it330 mixer rate
  0.04 (-0.000094); it331 the wire model's 12-bit order-2 key for the
  exact one (-0.042548); it332 the byte two back alone for it (-0.013873);
  it336 APM rate 0.01 (-0.000138); it338 the bias input (-0.000261); it341
  weights 0.2 (-0.000077). Reverted: it320 order 0 as a fourth expert
  (-0.001845, outside the charter's two or three); it321 sets by weight key
  (+0.014700); it323 by node and weight key (+0.027584); it324 one set
  (+0.041530); it326 APM by node and previous byte (+0.012039); it327 limit
  30 (+0.000585); it329 mixer rate 0.01 (+0.002968); it333 the 12-bit
  order 2 as a fourth expert (+0.001284); it334 order 0 for order 1
  (+0.006961); it335 two experts, no alignment (+0.024175); it337 APM rate
  0.04 (+0.003605); it339 weights 0.5 (+0.003513); it340 order 1 keyed by
  after-copy too (+0.001535). it338 to it341 first ran against a stale
  champion, some twice, and were re-run against the champion of their
  time; only the re-runs are recorded. The keeper through
  `bit_mix::train_and_sealed_delta_bpb`: train **-0.039731**, sealed
  `access_log` **-0.001270**, `gradient_image` **-0.250607**. Per train
  case: `entropy_ladder_h1` -0.001326, `h2` -0.004320, `h4` -0.011549,
  `h6` -0.031717, `h8` -0.037297, `markov_h8_2_trap` -0.118683,
  `json_records` +0.000158, `base64_wrapped` -0.005032,
  `interleaved_audio16` -0.206932, `sqlite_like_records` -0.021332,
  `x86_dense_code` +0.000988. Pooled over train's 219,956 literal bytes:
  1,302,565 bits against 1,324,417, **-0.099 bits per literal byte**. The
  scratch try driver and the port agree to six digits on every case. |
  The swing is the key, not the mixer: it331 and it332 together are
  -0.056, and they turn `interleaved_audio16` from +0.38 to -0.21. Exact
  order 2 holds 65,536 keys that stay sparse at 50,000 bytes; the byte two
  back is a 16-bit sample's previous high byte (inferred, not isolated).
  S2-R44's class (a) lacked both the choice among keys and the byte two
  back. Speed, one session's reading on a scratch clock, not the speed
  gate's unit: AMD EPYC 7763, one CPU, three rounds of each pricer's
  replay over the train cases less a no-op pricer's, which takes the
  parse: champion **2,510 ns** per literal byte, keeper **1,650 ns**, both
  including the pricer's per-bit `log2`. The keeper's per-bit work is
  four `ln` series (three experts, the APM) and one `exp`; S2-R43's
  literal budget is 147 ns, read on an EPYC 9V45. | Verdict: **accepted**, the corpus policy's,
  train and both sealed cases falling; unwired, so no format change. The
  class holds ratio inside rung 1's room with room to spare, and misses
  the bar's literal budget about 11x as written: question 2's open half
  for this class is its rate, where lpaq1's table `stretch` and `squash`
  are the first lever and change the numbers above. | **Not measured:**
  decode cost in the speed gate's unit; table `stretch` and `squash`;
  Silesia's literal stream; the real coder against ideal cost; the token
  coder S2-R43 also prices. `research/progress.jsonl` it318 to it341. The decode rate: S2-A160.
  Version 26 drops its APM and alignment expert: S2-A190.
- S2-A160 | ACCEPTED, unwired | Charter #1922 question 2, class (b)'s
  rate: S2-A159's `BitMix` with `stretch` and `squash` read from tables.
  Hypothesis: the five transcendental series per bit (three expert
  stretches, the squash, the APM's stretch) are most of the walk's time,
  and lpaq1's tables replace them within a rounding step of the same
  cost, so train stays within 0.001 of S2-A159's keeper while the walk
  gets several times faster. | Mechanism: three tables built once per
  `BitMix` from `crate::logistic`'s series, so nothing reads libm
  (ADR-0024). The stretch table holds `stretch` at each multiple of
  1/4096, clamped like a coded probability; a probability rounds to the
  nearest entry, lpaq1's 12 bits. The squash table holds `squash` at 1/32
  steps over -9 to 9, 577 entries, read by linear interpolation; past
  the range the coded probability sits on its clamp either way. The
  APM's `stretch(p)` reads the stretch table. The index rounds by an
  integer `min`, because a float clamp in its place read 10% slower on
  the same walk. | Measured, main at `c038cf1`, version 22, train mean
  against main, then each try's delta against the champion it was applied
  to; the driver and corpus are S2-A159's, the champion is its keeper at
  train **-0.039731**. Kept: it342 the experts' stretch by table
  (-0.000008); it343 the squash by table (-0.000001); it344 the APM's
  stretch by table (-0.000013). Reverted: it345 a reciprocal table for
  the counter's `1 / (count + 1.5)` division, 0.000000 on train and no
  faster; it would also move `cm_path`'s match-model confidence, which
  shares `Counter` and is wired in `Method::Cm`, so a format change if it
  had won. The keeper through `bit_mix::train_and_sealed_delta_bpb`:
  train **-0.039753**, sealed `access_log` **-0.001268**,
  `gradient_image` **-0.250598**; each train case within 0.0002 of S2-A159's
  (`entropy_ladder_h6` moves most, -0.000171) and the two sealed cases within 0.00001. Speed, one session's reading
  on a scratch clock, not the speed gate's unit and not S2-A159's
  (that one included the pricer's per-bit `log2`; this one replays the
  train cases' recorded literal contexts through the walk with a closure
  that returns the bit and prices nothing): AMD EPYC 9V74, best of five
  replays, alternated main then keeper twice, main **1,243** and 1,242 ns
  per literal byte, keeper **345** and 346, 3.6x. S2-R43's literal
  budget is 147 ns, read on an EPYC 9V45: the class is about 2.3x over
  it across two CPU models. | Verdict: **accepted**, the corpus policy's,
  train and both sealed cases falling against main and the keeper within
  rounding of S2-A159's; unwired, so no format change and no
  `decode_cost_delta`. Division is not the remaining cost. The 43 ns a
  bit that remains is **unattributed**: `perf` could not open events on
  this runner, so the f64 weight sets and APM rows (67 KB of bins), the
  f32 and u16 `Counter` arrays, bounds checks and the walk closure are
  suspects with no reading. | **Not measured:** the speed gate's unit
  (#1184, #1978); Silesia's literal stream; the real coder against ideal
  cost; the token coder S2-R43 also prices; a layout that vectorizes
  under the loop-vectorize remark (#1930); f32 weights or a packed
  `Counter` slot, the two cuts the class's remaining gap names first.
  `research/progress.jsonl` it342 to it345. The committed rate driver:
  S2-A161. The vectorized loops per stage: S2-A169.
- S2-A161 | ACCEPTED | Charter #1922 question 2, class (b)'s rate
  driver, the capability a rate try needs before it runs (#2013's loop
  rule; the BDFL's direction on #1922 of 2026-11-19). Hypothesis: the walk
  timed against the champion's walk in the same process cancels the
  clock and the machine's load, so one function reads the class's decode
  cost with a margin it states itself, on the CPU model it names. |
  Mechanism: `mothergod_bench::bit_mix::rate_vs_champion` records each
  train case's literal stream once from the parse, then alternates five
  rounds, each timing `Literal::walk_logit_sse` and then `BitMix::walk`
  over every stream, best of five from a fresh model built outside the
  timer, the literal's own byte resolving every node and the probability
  passed through `black_box`, so no walk is optimized past what a decoder
  computes. The reading is the median round's candidate-over-champion
  time, printed with the `/proc/cpuinfo` model it ran on. Its margin is
  the rounds' spread, floored at `RATE_NOISE_FLOOR`, and
  `RateReport::falls_past_margin` is the keep rule: a try's reading below
  the champion build's by more than the wider margin, and no verdict
  (`None`) unless both readings name one CPU model. Costs print in
  S2-A141's calibration unit beside it. | Measured, main at `1b3f6ec`,
  version 22, release build, 219,956 literal bytes. Intel Xeon 6975P-C:
  ratio **0.1812 to 0.1863** in ten readings across three processes,
  champion 309.5 to 313.0 and candidate 56.6 to 57.7 calibration steps
  per literal byte (about 1,750 and 325 ns), each reading's rounds within
  0.9%. AMD EPYC 9V74: 0.1814 to 0.1827 in four readings across two
  processes. AMD EPYC 7763, the reviewer's run on #2026: 0.2237 to
  0.2257 in four readings. **The ratio does not cancel the CPU model**:
  the 7763 reads about 21% above the other two, past any margin, so the
  keep rule compares two readings on one model only. Rounds cannot see
  the noise that matters: a build adding one uncalled function to
  `src/literal/bit_mix.rs`, layout only, read 0.1841 then **0.1946** on
  the Xeon in one process, its candidate 6% slower on every round of the
  second call; a different uncalled function read 0.1796 to 0.1818 on the
  9V74 in four readings, within 1.7% of that model's main. The Xeon's
  reproducible readings span 0.1812 to 0.1946, 7.4%; the floor is that,
  rounded up to 8%. It is a lower bound from two layout perturbations,
  one per model, and a third may move further. A driver variant that
  moved the heap by a different pad each repeat read 0.1802 to 0.1840 in
  twelve Xeon readings, narrowed nothing and was deleted; those readings
  are not reproducible from the tree and the floor does not rest on them.
  Placement is fixed within a call, because each repeat reallocates the
  same sizes (inferred, not isolated). | Verdict: **accepted** (`kind:
  "patch"`, null deltas), the capability tests passing. A rate try must
  cut the ratio by more than 8% on one model to be kept; S2-A160's 3.6x
  would have passed, it345 would not. | **Not measured:** the floor on
  the EPYC 7763; why the 7763's ratio sits apart; pinning to one core;
  Silesia's literal stream. `research/progress.jsonl` it346. The whole
  `-3` decode's layout swing under `baseline_gate pair`: S2-A174.
- S2-A162 | ACCEPTED | Charter #1922's decoder copy loop, the piece of
  M9's route that needs no format bump (the BDFL's direction on #1922 of
  2026-11-07, item 5): a match or rep copies by chunk, not by byte.
  Hypothesis: the CLI's streaming copy paid, per copied byte, two modulo
  divisions into a ring whose capacity need not be a power of two, a
  one-byte `write_all` through the writer and one `after_copy`, so
  copying contiguous runs lowers decode time on copy-heavy input with
  every frame bit-identical. | Mechanism: `lz::Window::copy_back` moves
  each run with `copy_within`, the source a whole number of periods back
  so a distance shorter than the copy doubles its chunk, each run cut at
  the ring's end, and hands the run to the filter undo, the writer and
  `after_copy` in one call each; it rejects a distance past the ring's
  capacity itself, where `Window::get` trusted its caller. `copy_checked`,
  the whole-buffer path and `lz::replay`'s, appends by
  `extend_from_within` in chunks that double from one period. Both hold to
  a byte-at-a-time oracle under proptest. `decode_profile` names
  `copy_back` in its copy row. | Measured, main at `e62ef61`, version 22,
  release build, AMD EPYC 9V74 runner, CPU 3, Silesia `xml` and `dickens`
  at the `bench/corpus.toml` pins, each `-3` frame the same bytes from
  both builds. CLI decode, user plus system time, seven alternating rounds
  main then branch: `xml` **0.621** s mean (0.61 to 0.65) against
  **0.559** (0.55 to 0.56), 10.0% less; `dickens` 2.379 (2.34 to 2.41)
  against 2.374 (2.34 to 2.40), no move. `decode_profile`, one run each,
  15,537,726 bytes: main 2,948 samples, 2.95 CPU s, copy 0.07 s, libc
  0.01, rest 0.14; branch 2,957 samples, 2.96 CPU s, copy 0.04, libc
  0.09, rest 0.05. The three rows fall from 0.22 to 0.18 s, the copied
  bytes' `memmove` and buffer writes now in libc and main's per-byte
  writer calls gone from rest (inferred from the rows, not isolated);
  the total moves inside the table's sampling noise. `baseline_gate --
  speed`, three alternating pairs main then branch: 93.12/93.75,
  93.93/95.18, 93.24/95.55 calibration steps per byte, fp kernel
  58.05/57.87, 57.96/57.72, 58.04/58.16: the gate's synthetic cases
  copy little, and the walk kernel's 1.5% on the means sits inside
  S2-A161's 8% layout floor (inferred, not isolated). | Verdict:
  **accepted** (`kind: "patch"`, null deltas, bytes unchanged). The copy
  loop is no longer per byte; the copy token's decode, `Model::decode`
  and the offset's raw bits, is untouched and is most of the copy class's
  time on both files. | **Not measured:** the other ten Silesia files;
  Canterbury; any CPU but this one; the whole-buffer path on Silesia.
  `research/progress.jsonl` it347.
- S2-A163 | ACCEPTED | Charter #1922 question 2, class (b)'s rate
  driver given an entry point (issue #2035). Hypothesis: S2-A161's keep
  rule compares a reading from the champion's build with one from the
  try's, two processes, while `RateReport::falls_past_margin` takes both
  in one; a binary that writes the first reading to a file and reads it
  back in the second ends the scratch caller each session wrote, and with
  it the hand transcription of a printed report. | Mechanism:
  `RateReport::record` prints every field, one line each, seconds in
  `f64`'s shortest round-trip form, and `RateReport::from_record` reads it
  back to an equal report, refusing a line out of order or format, a time
  not finite and above zero, and a record of no round. The `bit_mix_rate`
  binary's `measure` prints the record on stdout and the report on
  stderr; `verdict <file>` reads the file before measuring, then prints
  the try's report, both ratios with their margins and the keep rule's
  answer, exit 0 whatever it is. It exits 1 when the two readings walked
  different literal byte counts, because their ratios then time different
  streams, a check `falls_past_margin` alone does not make. | Measured,
  main at `bd11af6`, release build, Intel Xeon Platinum 8573C runner,
  219,956 literal bytes: `measure` 15.5 s, ratio 0.1870, spread 0.5%;
  `verdict` of that file on the same build read 0.1877, `Some(false)`,
  exit 0; the file's candidate times scaled by 1.25 by hand read
  0.2337 against 0.1871, `Some(true)`; its CPU line set to the EPYC 7763
  read `None`; a missing file exits 1 before measuring. | Verdict:
  **accepted** (`kind: "patch"`, null deltas), a capability patch with no
  comparable benchmark. | **Not measured:** a reading on the 8573C of a
  layout-only build, so S2-A161's 8% floor is unchecked on this model.
  `research/progress.jsonl` it348. The first rate tries: S2-A164.
- S2-A164 | ACCEPTED | Charter #1922 question 2, class (b)'s rate, the
  first tries on S2-A161's driver (the BDFL's direction on #1922 of
  2026-11-19, item 2). Hypothesis: the walk's per-bit time is arithmetic
  width, so f32 weights and inputs, four lanes of baseline SSE where f64
  has two, cut it past the driver's margin with train held within 0.001
  of S2-A160's keeper. | Mechanism of the failure and the find: it349's
  f32 walk read no faster, so the arithmetic was not the cost. Main's
  `bit_mix_rate` disassembly then showed `BitMix::walk` calling
  `clamp_probability` three times a bit, `table_squash`, `apm_position`
  and `bittree::sse_context` through the GOT: the bench crate
  instantiates the generic walk, `mothergod` builds with no LTO, and
  those helpers are non-generic and were not `#[inline]`, each call
  spilling the walk's live values (read from the disassembly; `perf`
  cannot open events on this pool, so the split between spill, call and
  decode is inferred, not isolated). `#[inline]` on the three helpers
  private to `src/literal/bit_mix.rs` and on `clamp_probability` and
  `sse_context`, which the default level's walk shares, leaves no call in
  the walk but one integer `div` and the counters' `divsd`. The keeper
  moves no bit: every train case and both sealed cases equal S2-A160's. |
  Measured, main at `51f0998`, version 22, release build, AMD EPYC 9V74
  runner, 219,956 literal bytes, every verdict against one `measure`
  file of main's build, which read ratio **0.1817** (a second reading,
  0.1826). Train mean against S2-A160's keeper, which held at
  **-0.039753** (0.000000 on every try): it349 f32 walk, ratio 0.1843 and
  0.1823, `Some(false)`, rejected; it350 `#[inline]` on the three local
  helpers, 0.1744, 0.1724 and 0.1765, `Some(false)`, 3% to 5% under main and
  short of the margin, rejected; it351 those three and `#[inline]` on
  `clamp_probability` and `sse_context` as well, **0.1611, 0.1603 and 0.1612**, `Some(true)`,
  candidate 50.9 to 52.0 calibration steps per literal byte against main
  walk's 59.5 to 59.9, kept; with `clamp_probability` alone, 0.1643,
  0.1670 and 0.1654, on the margin's edge (0.1672), so `sse_context`
  stays; it352 the node prefix by shift in place of `lo / width`, 0.1628,
  0.1604 and 0.1592, no move past it351's readings, rejected: the
  division sits off the critical path (inferred, not isolated), and the
  change was to a function the default level shares. The keeper through
  `bit_mix::train_and_sealed_delta_bpb`: train **-0.039753**, sealed
  `access_log` **-0.001268**, `gradient_image` **-0.250598**, each
  case equal to S2-A160's to six digits, as `#[inline]` must give. |
  Verdict: **accepted**, the corpus policy's, train and both sealed cases
  unchanged and the rate keep rule `Some(true)` on one CPU model; unwired,
  so no format change and no `decode_cost_delta`. The class reads about
  13% fewer calibration steps a literal byte, and the rest, 51 to 52,
  stays unattributed. | **Not measured:** any CPU but this one, so
  S2-A161's 8% floor is unchecked here; the default level's decode with
  `clamp_probability` and `sse_context` inline (bits equal by
  construction, speed unread); whether a walk instantiated inside
  `mothergod` pays those calls at all, which the wiring slice reads; the
  packed `Counter` slot, the next cut, which `Counter`'s two arrays (an
  `f32` and a `u16` a slot) name first. `research/progress.jsonl` it349
  to it352.
- S2-R45 | REJECTED | Charter #1922 question 2, class (b)'s rate, the
  packed counter slot S2-A164 named as the next cut. Hypothesis: `Counter`
  keeps a slot's `f32` probability and `u16` count in two arrays, two
  loads and six bytes a slot per expert per bit; one `u32` a slot, the
  `Slot` word `cm_path`'s buckets already use, halves the loads and cuts
  the tables by a third, so the walk's decode time falls past the driver's
  margin with train held within 0.001 of S2-A160's keeper. | Mechanism of
  the failure: the packing costs more than it saves. Two tries, each a
  `BitMix`-only table over `Slot` so the wired `-4` path's `Counter`
  stayed untouched: it353 reused `Slot::update`, whose `f64::round` is a
  libm call on baseline x86-64 (issue #1979), ratio 0.3359, 0.3401 and
  0.3456 against main's 0.2065; it354 replaced it with truncation after
  half a unit, ratio 0.2374, 0.2449 and 0.2440, still 15% to 19% slower
  than main. The remainder is work the two arrays never do: a shift and an
  integer-to-float conversion on every read, a mask, a checked
  `u16::try_from`, a float-to-integer conversion and a repack on every
  write (read from the source, not the disassembly). The load saved buys
  nothing because the tables are cache-resident at this corpus's size
  (inferred, not isolated: `perf` cannot open events on this pool). |
  Measured, main at `7d61abe`, version 22, release build, Intel Xeon
  Platinum 8370C runner, 219,956 literal bytes, each verdict against one
  `measure` file of main's build (ratio **0.2065**, spread 0.5%), three
  `verdict` runs a try, all `Some(false)`. Train mean through
  `mothergod_bench::literal_pairing::case_delta_bpb` over
  `baseline::cases()`: **-0.039753**, equal to S2-A160's keeper to six
  digits, so the 22-bit probability costs no bits on these cases. No
  sealed read: neither try is a keeper. | Verdict: **rejected**, on
  rate; both tries deleted whole.
  | **Not measured:** a literal stream past L2,
  Silesia's, where two arrays missing the cache could cost what the
  packing saves; any other CPU model; the packed slot with a fixed-point
  update in place of `adapt`'s `f64` division, which also changes bits.
  `research/progress.jsonl` it353 and it354.
- S2-A165 | ACCEPTED | Issue #1979, the `round` half of #1928's third
  row: the default level's decode called `f64::round` through the GOT at
  every probability quantization and every `exp` range reduction.
  Hypothesis: `src/round.rs`'s `nearest`, a truncating cast and one exact
  subtraction, returns `f64::round`'s integer bit for bit and compiles
  inline on baseline x86-64, so the libm row falls and the gate cases'
  decode cost falls with it. | Mechanism: `Decoder::decode_bit`'s
  `quantize_probability` and `literal::exp` call `nearest`. For `|x| <
  2^52` the truncation is exact, so `x - trunc(x)` is exact and its
  comparison with `0.5` is `round`'s ties-away-from-zero rule; a NaN casts
  to 0 and fails both comparisons, as `round(NaN) as i64` gives 0. `exp`'s
  only other change is that `k` stays an integer, so `k as f64` replaces
  the rounded float: the one bit that can differ is a zero's sign in
  `r` at `x = -0.0`, which `1.0 + r * (...)` erases. Bit-identity:
  `tests/golden.rs` unchanged and passing; `nearest` against `f64::round`
  at every half integer to 2000 and its neighbours, at the `2^52` edge, and
  over random bit patterns and ties at every magnitude; `exp` against its
  `f64::round` form on the bits at every range-reduction tie, its
  neighbours, the clamp, a dense sweep, `-0.0`, NaN and the infinities.
  Both flip tests were mutated (`>=` to `>`, `<=` to `<`) and fail. |
  Measured, main at `28c21d6`, release build, AMD EPYC 9V45 runner.
  Call sites through the `round` GOT slot in the `baseline_gate` binary,
  from `objdump` and `readelf -r`: 16 to 3, the three left being
  `cm_path::Contexts::update` (`Slot::update`, the `-4` path) and the bench's
  `hold_at_best` twice; the 20 `fma` sites unchanged. `decode_profile` on
  Silesia `xml` at the `bench/corpus.toml` pin, 5,345,280 bytes, CPU 3, one
  run each: libm row 4.4% to 1.5% of the samples (15 of 344 to 5 of 342),
  total 0.34 s both. `baseline_gate -- speed`, four alternating pairs, main
  then branch: 94.90/93.87, 94.36/94.75, 91.42/93.64, 90.70/91.76
  calibration steps per byte, means 92.85 and 93.51; its fp kernel line
  51.77/50.34, 51.76/51.93, 51.62/51.37, 51.17/50.31. | Verdict:
  **accepted** (`kind: "patch"`, null deltas, bytes unchanged), as a call
  removed and not as a speedup: the gate cases read no move past the pairs'
  spread (4.5% on main alone), and 342 samples resolve no share under about
  3%. | **Not measured:** any CPU but this one; Silesia past `xml`;
  encode, which runs the same sites; whether the libm row's remaining 1.5%
  is `fma` alone (the row names three functions); `Slot::update`'s `round`,
  left because `-4` stays untouched (ADR-0080). The `fma` half stays a libm
  call: `mul_add`'s single rounding is what `src/sse.rs` relies on, so
  `a * b + c` is a format change under hard rule 5 and an inline FMA needs
  the `#[target_feature]` dispatch ADR-0053 keeps closed.
  `research/progress.jsonl` it355.
- S2-A166 | ACCEPTED | Charter #1922 question 2, class (b)'s rate driver
  corrected: S2-A161's closure read each node's bit from the literal's own
  byte, so the walk's nodes could overlap in the core, and a decoder's
  cannot. Hypothesis: the decoder's bit is a function of the node's
  probability, and the next node's slot index hangs on the bit, so the
  walk's 8 nodes are one serial chain; a bit that depends on `p` in the
  data times that chain, and reads the class slower than the driver did
  while the champion, whose per-node work is long, moves little. |
  Mechanism: `bench/src/bit_mix.rs`'s `resolve` returns `(byte >= mid) ^
  p.is_nan()`. `p` is never NaN, so no bit moves and every walk still
  lands its byte; the compiler cannot prove it, so the bit keeps a data
  dependency on the probability, the shape of a range coder's compare. The
  `xor` is a lower bound on a decoder's chain (an unordered compare, a set
  and an xor; a decoder's quantize, multiply and compare is longer), so
  the reading is still an under-read, now by less. | Measured, release
  build, AMD EPYC 9V74 runner, 219,956 literal bytes, `bit_mix_rate
  measure`, main at `79176fb`. Old closure: champion 2,056 to 2,057 ns a
  literal byte, candidate 326.7 to 327.2, ratio **0.1588 to 0.1591**
  (calibration steps 322.7 and 51.3). New closure: champion 2,135 to 2,141,
  candidate **456.6 to 457.2**, ratio **0.2134 to 0.2140**, and 0.2147 and
  0.2155 in two later processes (steps 339.2 and 72.8). The class's walk
  costs 40% more than S2-A161 to S2-A164 read, the champion's 4% more.
  Against S2-R43's literal budget (147 ns, read on an EPYC 9V45) the class
  is about **3.1x over**, where S2-A160 and S2-A164 read about 2.2x.
  Floor, a layout-only build (an uncalled non-inline function added to
  `src/literal/bit_mix.rs`) against the new champion file: ratio 0.2145,
  0.2150 and 0.2157 against 0.2147, `Some(false)` each, within 0.5%, so
  S2-A161's 8% floor is not contradicted on this model (a lower bound, as
  there). Ablations, each deleting one part from the walk (a scratch
  edit, no try), ns a literal byte of the candidate, old closure then new:
  no APM 264.9 then 339.1 (-62, **-117**); no counter updates 251.0 then
  368.3 (-76, -88); no mixer update 317.4 then 423.5 (-10, -32); the whole
  walk 327.1 then 456.0. Under the chain the APM is the largest single
  part, 26% of the walk: its stretch of the squashed `p` waits on the
  squash, and its row interpolation on that. | Verdict: **accepted**
  (`kind: "patch"`, null deltas), the capability test passing: a NaN
  probability flips the bit and a real one equals the byte split. No codec
  code moved, so no bits and no `decode_cost_delta`. Consequence: every
  ratio S2-A161 to S2-A164 and S2-R45 printed was read under the old
  closure; their verdicts stand as measured, and none is re-read here.
  Rate tries after this one are judged against a champion file measured
  under the new closure. | **Not measured:** the chain in a real decoder
  (a range coder's compare in place of the `xor`); the Xeon and 7763
  floors under the new closure; S2-A164's it351 under it; the APM's
  position from the mixer's `dot` (which equals `stretch(p)` before the
  squash and the clamp) in place of a second table lookup after the
  squash, the first cut the ablation names, which moves bits and so needs
  the train bound. `research/progress.jsonl` it356.
- S2-A167 | ACCEPTED | Charter #1922 question 2, class (b)'s rate, the
  APM cut S2-A166 named first. Hypothesis: the walk's 8 nodes are one
  serial chain, so reading the APM's bin position from the mixer's
  weighted sum, `stretch(p)` before the squash and the clamp, in place of
  a table stretch of the squashed and clamped `p`, takes the squash and a
  lookup off the chain and lowers decode time past the rate driver's
  margin with train held within 0.001 of S2-A164's keeper. | Mechanism:
  `apm_position` takes the stretch as an argument and `BitMix::walk` passes
  `dot`. Before, the APM's index waited on the squash, the clamp, a
  float-to-integer cast and a table load, and the coded probability waited
  on the index; now the APM's row load and the squash run side by side
  from `dot`. The saving, about 150 ns a literal byte, is more than
  S2-A166's ablation of the whole APM (-117), because the ablation left
  the squash and the clamp on the chain, so the lookup after them was
  worth more than the row read (inferred, not isolated: `perf` cannot
  open events on this pool). `p` and `dot` differ only where the clamp
  binds, so bits move by rounding: train mean **-0.039739** against
  S2-A164's keeper at **-0.039753**. | Measured, main at `c2fc406`,
  version 22, release build, AMD EPYC 9V74 runner, 219,956 literal bytes,
  under S2-A166's closure, every verdict against one `measure` file of
  main's build, which read ratio **0.2138**, spread 0.2%. Kept: it357,
  ratio **0.1448, 0.1439 and 0.1439**, `Some(true)` each; the candidate
  walk costs 308.7 to 308.9 ns a literal byte (a second `measure` of the
  keeper, ratio 0.1442) against 457.2 to 457.9. The keeper through
  `bit_mix::train_and_sealed_delta_bpb`: train **-0.039739**, sealed
  `access_log` **-0.001268**, `gradient_image` **-0.250620** (S2-A164's:
  -0.001268, -0.250598); the eleven train cases each within 0.00016 of
  S2-A164's (`entropy_ladder_h6` moves most, +0.00015). Reverted, each
  against it357's file: it358 the dot summed as a balanced tree, ratio
  0.1416, 0.1436 and 0.1427, `Some(false)`, train equal; it359 the squash
  read at the nearest entry with no interpolation, 0.1424, 0.1427 and
  0.1434, `Some(false)`, train +0.000005. Against S2-R43's literal budget
  (147 ns, read on an EPYC 9V45) the class is about **2.1x over**, from
  3.1x. | Verdict: **accepted**, the corpus policy's: train within the
  bound, both sealed cases no worse, the rate keep rule `Some(true)` on
  one CPU model; unwired, so no format change and no `decode_cost_delta`.
  The two reverts say the remaining chain is not add latency or
  interpolation; the squash, the counters' reads and the closure's bit
  stay unattributed. | **Not measured:** any CPU but this one, so
  S2-A161's 8% floor is unchecked here; Silesia's literal stream; the
  chain in a real decoder (a range coder's compare in place of the
  `xor`); whether the champion's own walk, which the default level
  decodes through, has the same lookup after its squash (a candidate for
  a bit-changing rate try there, not this class). `research/progress.jsonl`
  it357 to it359.
- S2-R46 | REJECTED | Charter #1922 question 2, class (b)'s rate, five
  cuts to the walk's per-node time after S2-A167, none past the driver's
  margin. Hypothesis: the walk is a serial chain per node, so shortening it
  by speculation (both children's inputs before the bit), by a cheaper
  counter update, or by a cached stretch lowers decode time past the
  margin with train unmoved. | Mechanism of the failure: none of the five
  moves the time the way the chain model says. Speculation costs more than
  it saves: it360, both children predicted in full, ran 37% over main's
  ratio (0.1933 to 0.1950 against 0.1427); it361 and it362, only the
  children's counter reads and stretches, ran 0.2202 to 0.2314 in the form
  with a prediction helper and 0.1686 and 0.1816 flattened into the
  closure (one reading each), so the narrower speculation is slower than
  the full one in one form and the select (array index or `if bit`) is not
  what separates them (the generated code is inferred, not read). Two cuts
  to off-chain work moved nothing: it363, a reciprocal table in place of
  `adapt`'s division, 0.1432 to 0.1446, and it364, a stretch cached per
  slot, 0.1413 to 0.1414, a 1% gain. So the divisions and the stretch
  lookup are not what the walk waits on, and the remaining time is the
  squash, the mixer's dot, the APM blend and the closure's bit, which
  S2-A166's ablation prices as parts and no cut here isolates. | Measured,
  main at `1151c15`, version 22, release build, AMD EPYC 9V74 runner,
  219,956 literal bytes, every verdict against one `measure` file of
  main's build (ratio **0.1427**, spread 0.9%, margin 8.0%), three
  `verdict` runs a try except where noted, all `Some(false)`. Train mean
  through `mothergod_bench::literal_pairing::case_delta_bpb` over
  `baseline::cases()` for it360, it361/it362 (flattened form), it363 and
  it364: **-0.039739** each, equal to S2-A167's keeper to six digits, so no
  try moves a bit on these cases (it363 multiplies where main divides and
  still lands on the same mean). No sealed read: no try is a keeper. |
  Verdict: **rejected**, on rate; all five deleted whole, `Counter` and
  `BitMix` as main has them. | **Not measured:** any CPU but this one; a
  decoder's real range-coder compare in the closure's place; the squash
  and the mixer's dot isolated by ablation under S2-A166's closure (the
  next cut is the squash, S2-A166's second largest part after the APM, or
  a layout with fewer dependent loads per node); a literal stream past L2,
  Silesia's. `research/progress.jsonl` it360 to it364. The integer walk:
  S2-A168.
- S2-A168 | ACCEPTED, unwired | Charter #1922 question 2, class (b)'s
  rate: the walk in lpaq1's integer fixed point. Hypothesis: S2-R46's
  chain model was the wrong model; the walk is bound by its instruction
  count, roughly 250 a node counted by hand in `bit_mix_rate`'s
  disassembly at `9df4445`,
  most of it float-to-integer conversions and their saturation, so
  integer slots, mixer and APM cut decode time past the rate driver's
  margin with train held within 0.001 of S2-A167's keeper. | Mechanism:
  a slot is one `u32`, a 22-bit probability over a 10-bit count, moved
  `1 / (count + 1.5)` of the way by a rounded reciprocal table and an
  arithmetic shift; the stretch table is read at a shift of it. Stretch,
  weights and the dot are fixed point (8 and 16 fraction bits); the dot
  indexes the squash table, 4,608 entries at 1/256 with no
  interpolation, and the APM bin directly. The squash table, the APM's
  bins and the coded probability are 24-bit units, and the coded
  probability becomes an `f64` once, for the coder. The evidence for the
  model: two bit-identical cuts to the chain's latency (it365, it366)
  and one to bounds checks (it368) moved nothing, while every cut that
  removed conversion instructions moved past the margin. A floored step
  stalls a run of ones about 2^10 units short of the top, one stretch
  entry; a run of zeros reaches zero. | Measured, main at `9df4445`,
  version 22, release build, AMD EPYC 9V74 runner, 219,956 literal bytes,
  under S2-A166's closure, each verdict against one `measure` file of its
  champion's build, three `verdict` runs a try unless noted. Main's ratio
  **0.1412** (spread 0.5%, margin 8.0%). Kept: it367, the five
  float-to-index casts through `u32` rather than `usize`, whose unsigned
  64-bit conversion costs two `cvttsd2si`, a mask sequence and two
  branches, ratio 0.1296, 0.1284 and 0.1279 against main, train equal;
  it369, the integer slots, 0.1076, 0.1072 and 0.1081 against it367's
  0.1288, train +0.000002; it371, the integer mixer and squash index,
  0.0940, 0.0918 and 0.0938 against it369's 0.1078, train -0.000031;
  it372, the integer APM and coded probability, 0.0800, 0.0791 and 0.0810
  against it371's 0.0923, train +0.000013. Reverted: it365, a nibble's
  nodes in one 64-byte line per expert key, 0.1424, 0.1426 and 0.1451
  against main, so the slots' dependent loads are not the cost; it366,
  the node's heap index in place of `walk_nodes`'s `lo / width`, 0.1437,
  0.1455 and 0.1432 against main (S2-A164's it352, re-run because
  S2-A166's closure put the division on the chain); it368, the stretch
  and squash tables as fixed-size arrays, 0.1303, 0.1323 and 0.1325
  against it367 (a first build that put the squash index back through
  `usize` read 0.1296, 0.1289 and 0.1287 and is not the try); it370, the
  walk as a plain loop over fields destructured once a byte, 0.1123,
  0.1119 and 0.1134 against it369; it373, it366's heap index on it372,
  five runs, 0.0759, 0.0731, 0.0733, 0.0735 and 0.0773 against 0.0815,
  `Some(true)` three times and `Some(false)` twice, on the margin's edge.
  Every reverted try is bit-identical, train equal to its champion's to
  six digits. The keeper through `bit_mix::train_and_sealed_delta_bpb`:
  train **-0.039755**, sealed `access_log` **-0.001262**,
  `gradient_image` **-0.250631** (S2-A167's: -0.039739, -0.001268,
  -0.250620). The landed keeper read ratio **0.0841** twice against
  main's file, `Some(true)`, about 180 ns a literal byte against main's
  walk at 309; the try build's own `measure` read 0.0815, a 3% gap inside
  S2-A161's 8% layout floor. Against S2-R43's literal budget (147 ns,
  read on an EPYC 9V45) the class is about **1.2x over**, from 2.1x. |
  Verdict: **accepted**, the corpus policy's, train and both sealed cases
  falling against main, train within the bound of S2-A167's keeper, and
  the rate keep rule `Some(true)` on one CPU model for each kept try;
  unwired, so no format change and no `decode_cost_delta`. | **Not
  measured:** any CPU but this one; Silesia's literal stream; a real
  range coder's compare in the closure's place, which would take the
  24-bit probability without the `f64` (the wiring slice's choice); the
  ones-run stall's cost on data that sits near one; the heap index past
  the driver's noise, which needs a narrower margin than 8%.
  `research/progress.jsonl` it365 to it373. The heap index past the
  margin, with the signed remainder: S2-A170.
- S2-A169 | ACCEPTED | Issue #1930's last output, the proof ADR-0053 asks
  of a layout before charter #1922 question 2 prices it: which loops LLVM
  vectorized, per stage, from one command, `cargo run -p mothergod-bench
  --release --bin decode_profile -- --vectorized`. Hypothesis: the
  optimized IR names every vectorized loop and, through its latch's inline
  chain, the function it sits in, where the loop-vectorize remark names
  neither: rustc prints none above one codegen unit, and each names only
  the innermost inlined location. | Mechanism: the bin emits the library's
  and the CLI binary's IR with line tables at one codegen unit into
  `target/profile-ir`, the one unit count at which rustc writes the IR to
  the file `--emit` names, and demangles its symbols with `c++filt`.
  `mothergod_bench::decode_profile::Vectorized` takes each latch whose loop
  ID lists `llvm.loop.isvectorized`, walks its `!dbg` location's
  `inlinedAt` chain innermost first through S2-A154's `RULES`, and counts
  one loop per distinct location, because a vector body and its scalar
  remainder share one. A count per `define` would drop every inlined
  function. | Measured, main at `39c028e`, version 22, rustc 1.100.1,
  x86-64 baseline: 35 distinct vectorized loops, every latch with a
  `!dbg`. `upper_half_masses` 3, each the `sum` over `row[mid..hi]` at
  `src/literal.rs:431`; `Literal::update` 1 and `Model::decode` 1, each
  `rescale_bank`'s halving at `src/lib.rs:578`; `rest` 30, no ruled
  function in their chains. None in SSE, the mix, the walk, the bit
  decode, the token and offset decode, or the copy. #1930's reading at
  `9df4445` named no vectorized loop in `upper_half_masses`. | Verdict:
  **accepted** (`kind: "patch"`, null deltas), the capability tests
  passing. | **Not measured:** the shipped 16-unit build, whose inlining
  can differ; loops that stayed scalar, which LLVM leaves unmarked;
  whether a vectorized loop is hot, which the stage table's seconds
  answer. `research/progress.jsonl` it374.
- S2-A170 | ACCEPTED | Charter #1922 question 2, class (b)'s rate, the
  heap index S2-A168 left on the margin's edge, re-read on a second CPU
  model. Hypothesis: the integer walk is one serial chain per node
  (S2-A166's closure), and `walk_nodes`'s `lo / width` division sits on
  it, so `BitMix::walk` carrying the node's heap index by shifts in its
  own loop lowers decode time past the rate driver's margin with every
  bit unchanged. | Mechanism: the heap index starts at one and becomes
  `2h + bit`; the slot is `h - 1`, which is `sse_context` of the node's
  depth and prefix, and the midpoint is the right child's leftmost leaf
  less the alphabet. In the disassembly main's `walk_nodes`, monomorphized
  for `BitMix`, holds a `div` a node (LLVM's 32-bit fast path beside
  it) and the keeper's walk holds none; `sse_context`'s two asserts go
  with it. The champion's walk still takes `walk_nodes`, so the
  driver's ratio moves on the candidate's side alone. | Measured, main
  at `14aadb5`, version 22, release build, Intel Xeon 6973P-C runner,
  219,956 literal bytes, under S2-A166's closure, each verdict against
  one `measure` file of its champion's build. Main's ratio **0.0744** in
  three `measure` runs (0.0744, 0.0745, 0.0745), about 127 ns a literal
  byte, spread 11.6% to 19.1%: one round in five of each run read the
  candidate about 15% slow, so the spread is one slow round, not
  jitter. Kept: it378, three verdicts at **0.0594, 0.0593 and 0.0594**,
  `Some(true)` each, about 101 ns a literal byte, train equal to six
  digits. The try as run also masked `apm_position`'s signed remainder;
  the two forms compile to the same walk, registers and one `lea`'s
  place apart, so the keeper keeps main's `%`, and the keeper as landed
  read **0.0592 to 0.0598** in five verdicts, `Some(true)` each. **The
  layout floor on this model is wider than S2-A161's 8%**: a third
  build of the same instructions, the remainder restored on it378's
  source before the comments changed, read 0.0667 and 0.0669, 12% above
  the other two. The cut stands past it: 0.0667 is still 10% under
  main's reading, though not past main's file's 11.6% margin. Reverted:
  it375, lpaq1's APM update, the nearer bin alone moved 1/128 by a
  shift in place of both bins by their interpolation weights, train
  -0.038478, outside the 0.001 bound of S2-A167's keeper before any rate
  read; it376 the same at 1/64, -0.038621; it377 at 1/32, -0.035737,
  past the optimum, so no shift rate brings the one-bin rule inside the
  bound. it379, it365's nibble layout re-run on it378 (condition
  changed: the conversions S2-A168 removed no longer dominate the
  node), a nibble's nodes in one 64-byte line per key, ratio 0.0677,
  0.0675 and 0.0676 against it378's 0.0593, `Some(false)`, 14% slower,
  inside the swing above, so the layout is not shown slower, only not
  faster; the slot reads are still not shown to be the wait. The keeper
  through `bit_mix::train_and_sealed_delta_bpb`: train **-0.039755**,
  sealed `access_log` **-0.001262**, `gradient_image` **-0.250631**,
  S2-A168's to six digits, as a bit-identical change must read. |
  Verdict: **accepted**, the corpus policy's, train and both sealed
  cases falling against main, train within the bound of S2-A167's
  keeper, and the rate keep rule `Some(true)` on one CPU model in eight
  verdicts over two builds; unwired, so no format change and no
  `decode_cost_delta`. The walk's chain now holds no integer division
  and no conversion but the coded probability's hand-off to `f64`. |
  **Not measured:** any CPU but this one, so the class's place against
  S2-R43's literal budget (147 ns, read on an EPYC 9V45) is not re-read;
  the 9V74, where it373 read the heap index alone on the margin's edge;
  what moves a build of one instruction stream by 12%, and so a floor
  for this model; a real range coder taking the 24-bit probability with
  no `f64`, the wiring slice's choice; Silesia's literal stream.
  `research/progress.jsonl` it375 to it379. The class on the budget's
  CPU model, and the floor there: S2-A171. This model's 12% did not
  reproduce under S2-A173's driver: S2-A176.
- S2-A171 | ACCEPTED | Charter #1922 question 2, class (b)'s rate read
  on the CPU model S2-R43's literal budget was read on, and the rate
  driver's layout floor there (S2-A170's first and third gaps; issue
  #2089). Hypothesis: on an AMD EPYC 9V45, after S2-A170, `BitMix::walk`
  reads under S2-R43's 147 ns a literal byte on `bit_mix_rate`, and
  builds of one walk, layout-only, stay inside `RATE_NOISE_FLOOR`'s 8%
  there. | Mechanism: a measurement, no code. Every reading is
  `bit_mix_rate` against one `measure` file of main's build; a
  perturbation is a scratch build, its walk's disassembly
  (`<BitMix as RateWalk>::walk_byte`, 347 instructions) compared to
  main's with branch targets normalized, deleted after its reading. |
  Measured, main at `007b286`, version 22, rustc 1.100.1, release build,
  AMD EPYC 9V45 runner, 219,956 literal bytes, under S2-A166's closure.
  Main's build, three `measure` processes: ratio **0.0668, 0.0664,
  0.0664**; candidate rounds 107.9 to 116.3 ns a literal byte, one round
  at 128.9; champion rounds 1,651.8 to 1,734.1; candidate 22.8 to 24.2
  calibration steps a literal byte. Two `verdict` runs per build after
  that, all `Some(false)`: main's own binary 0.0667, 0.0665; an uncalled
  function appended to `src/literal/bit_mix.rs` (S2-A161's shape, the
  binary changed, the walk's address did not) 0.0661, 0.0663;
  `apm_position`'s remainder as a mask, #2089's repro, the register and
  `lea` differences #2089 describes 0.0669, 0.0667; an exported uncalled
  function in `bench/src/bit_mix.rs`, the walk moved from offset 32 to 48
  in its 64-byte line with the same instructions, 0.0668, 0.0668; a
  second such function 0.0668, 0.0671; the first one's body grown
  0.0674, 0.0654. Main's binary with the environment padded by 0, 100,
  1,000, 2,500 and 4,000 bytes, which moves the stack (Mytkowicz et al.,
  ASPLOS 2009): 0.0666, 0.0666, 0.0681, 0.0676, 0.0675. Twenty readings
  over six builds, two walk addresses, two instruction streams and five
  stack offsets span **0.0654 to 0.0681, 4.1%**. Two readings carried one
  round 15% to 19% slow (spread 17.0% and 18.8%), the median unmoved, as
  S2-A170 saw on the Xeon. | Verdict: **accepted**, both halves. The
  walk reads about **114 ns** a literal byte against the 147 ns budget,
  **0.78x**, on the budget's own model, where S2-A168's 1.2x was read on
  the 9V74 against a budget read here. That
  removes class (b)'s walk as the literal path's obstacle and does not
  meet the bar: the reading leaves out the range decoder's per-bit work
  and the gap between the closure's `xor` and a decoder's compare
  (S2-A166), and the budget assumes a token and copy path at zero, which
  S2-R43 read at 2.4x the whole bar alone. The 8% floor holds on this
  model, the widest layout swing 4.1%; #2089's 12% on the Xeon 6973P-C
  does not reproduce here under its own perturbation, so the swing is
  the model's (inferred from one model each, not isolated). | **Not
  measured:** the Xeon 6973P-C's floor (#2089's step 1); the 9V74 and
  the 7763 under the new walk; Silesia's literal stream, whose tables
  may sit past the cache the train cases' do; the token coder, question
  2's other half. `research/progress.jsonl` it380. The walk with the range
  decoder's per-bit work: S2-A172.
- S2-A172 | ACCEPTED | Charter #1922 question 2, class (b)'s rate driver
  given a real range decoder (S2-A166's and S2-A171's first unmeasured
  gap). Hypothesis: S2-A166's `xor` on the probability timed the walk's
  chain without the coder, so each node's bit read from
  `Decoder::decode_bit` over a stream coded under the walk's own
  probabilities reads both walks slower by the coder's per-bit work, the
  candidate by a larger share than the champion, whose long node hides
  more of it. | Mechanism: `bench/src/bit_mix.rs`'s `encode_stream`
  range-codes each train case's literal stream once per walk, outside the
  timer, through `Encoder::encode_bit` from a fresh model, as a frame
  codes its literals; `lands_stream`, the timed loop, walks the stream's
  contexts with every bit from a `Decoder` over that stream and checks
  each landed byte against the stream's. The bit now waits on the
  probability through the coder's quantize, division and compare, and
  each node pays the coder's renormalization and bit reads. `coder` is
  `#[doc(hidden)] pub` so the bench reaches it, as `cm_path` and
  `literal` are. The record's first line names the range-decoded walks,
  so a champion file from the `xor` driver is refused, not compared. |
  Measured, main at `005d888`, version 22, rustc 1.100.1, release build,
  AMD EPYC 7763 runner, 219,956 literal bytes, three `measure` processes
  per driver. `xor` driver: ratio **0.0725, 0.0741, 0.0745**, champion
  2,405.5 to 2,463.7 ns a literal byte, candidate **175.2 to 180.1**.
  Range-decoded driver: ratio **0.1517, 0.1503, 0.1507**, spread 0.8% to
  2.1%, champion 2,569.4 to 2,590.8, candidate **387.4 to 395.2**. The
  coder adds about **210 ns a literal byte to the candidate**, about 26 ns
  a coded bit, more than the walk itself, and about 165 ns to the
  champion, so the ratio doubles. | Verdict: **accepted** (`kind:
  "patch"`, null deltas), the capability tests passing: each walk lands
  the stream its own model coded and lands other bytes from the other
  walk's, which a loop reading the literal's own byte fails. No codec
  code moved, so no bits and no `decode_cost_delta`. Consequence: under
  today's coder the class's literal path is not the walk alone; the
  coder's per-bit work is its larger part on this model, so a back end
  that meets S2-R43's literal budget replaces the coder with the model
  (inferred from this model's reading; the budget was read on an EPYC
  9V45, where the coder is unread). Rate tries after this one are judged
  against a champion file measured under this driver; every ratio
  S2-A166 to S2-A171 printed stands as measured under the `xor`. | **Not
  measured:** the coder's cost on the 9V45, so the class's place against
  the 147 ns budget with the coder; which part of `decode_bit` costs the
  26 ns (the 64-bit division by the range, the per-bit renormalization
  loop and its branches, `next_bit`'s bounds check, the probability's
  quantize), which an ablation under this driver would split; a binary
  coder taking an integer probability with no division, LZMA's shape;
  the layout floor under this driver on any model.
  `research/progress.jsonl` it381. The coder without the division:
  S2-A173.
- S2-A173 | ACCEPTED, unwired | Charter #1922 question 2, class (b)'s
  rate: the range decoder S2-A172 read costing more than the walk,
  replaced by a binary coder in LZMA's shape. Hypothesis: the 64-bit
  division in `Decoder::target` and the one-bit-a-turn refill are most of
  S2-A172's 26 ns a coded bit, so a coder that splits a 32-bit range by
  one multiply and refills a byte a turn, then takes the walk's 24-bit
  probability as an integer, lowers class (b)'s decode time past the rate
  driver's margin with train unchanged. | Mechanism:
  `mothergod::coder::binary`'s `BinaryEncoder` and `BinaryDecoder`. The
  bit-`1` side is `(range >> 16) * threshold`, the threshold the
  probability's top 16 bits clamped to `1..2^16`, so each side keeps at
  least `range >> 16` and the refill under 2^24 takes at most two byte
  shifts; the encoder carries through held `0xFF` bytes as LZMA's
  `ShiftLow` does and never writes the leading zero byte. `BitMix::walk`
  hands the coded probability as the `u32` it computes, in the coder's
  `PROBABILITY_BITS`, which `UNIT_BITS` now is, so no bit converts a
  float. The rate driver decodes each walk through its class's coder
  (`RateWalk::Coder`): the champion through the frame's `Decoder`, the
  candidate through `BinaryDecoder`. The pricer stays ideal cost on the
  same probability, exact in `f64`, so no train or sealed figure can
  move, and a coder that wasted range would hide from it; a driver test
  bounds that instead, and on its 20,000 synthetic literals the class
  coder wrote 13,514 bytes to the frame coder's 13,510 at the same
  probabilities, the flush's difference. | Measured, main at `0b7ea4d`,
  version 22, rustc 1.100.1, release build, AMD EPYC 7763 runner,
  219,956 literal bytes, each verdict against one `measure` file of its
  champion's build. Main's ratio **0.1507** (spread 2.0%), candidate
  387.7 to 389.5 ns a literal byte, S2-A172's reading reproduced. Kept:
  it382, the binary coder at `quantize_probability`'s `f64` threshold,
  ratio **0.1293, 0.1293 and 0.1303** against main's file, `Some(true)`
  each, candidate 332.2 to 332.6 ns; it383, the integer probability on
  it382, 0.0920, 0.0922 and 0.0926 against it382's file (0.1299),
  `Some(true)` each, and 0.0917 and 0.0920 against main's. The keeper as
  landed, its methods renamed `encode` and `decode` because
  `decode_profile`'s `RULES` names `decode_bit` once, read 0.0978, 0.0973
  and 0.0977 against main's file, `Some(true)` each, 6% above the try
  build and inside S2-A161's floor; its `measure` read 0.0971, candidate
  **248.5 to 248.8 ns** a literal byte. The keeper through
  `bit_mix::train_and_sealed_delta_bpb`: train **-0.039755**, sealed
  `access_log` **-0.001262**, `gradient_image` **-0.250631**, S2-A170's
  to six digits, as a coder change under an ideal-cost pricer must read.
  The division and the bit refill were about 56 ns a literal byte; the
  float hand-off, a conversion, a clamp and a rounding on the chain
  between the walk's probability and the coder's compare, about 75 more.
  Against S2-A172's `xor` reading of the walk alone (175 to 180 ns, the
  same model, another build) the coder now adds about 70 ns a literal
  byte where it added 210, about 9 ns a coded bit (inferred across
  builds, not isolated). | Verdict: **accepted**, the corpus policy's:
  train and both sealed cases equal to S2-A170's keeper and falling
  against main, and the rate keep rule `Some(true)` on one CPU model for
  each kept try; unwired, so no format change and no
  `decode_cost_delta`. The wiring slice codes class (b)'s literals with
  this coder, which is a bitstream change under its own `FORMAT_VERSION`
  bump. | **Not measured:** any CPU but this one, so the class with its
  coder against S2-R43's literal budget (147 ns, read on an EPYC 9V45);
  the coder's size on the train streams, which no driver reads; the
  champion's walk through it, which hands an `f64`; the frame's token
  coder through it, question 2's other half; a `decode_profile` rule for
  it, which the wiring slice adds; Silesia's literal stream.
  `research/progress.jsonl` it382, it383.
- S2-A174 | ACCEPTED | Issue #2100's measurement: the whole `-3`
  decode's layout floor under `baseline_gate pair`, which borrows
  `RATE_NOISE_FLOOR` from S2-A161's walk. Hypothesis: on an AMD EPYC
  9V74, layout-only builds of main read against main through `pair`
  stay inside 8%. | Mechanism: a measurement, no code. Each
  perturbation is a scratch build of main with one uncalled function
  of straight-line multiply-rotate statements, kept through the link by
  a `#[used]` static holding its pointer: a plain uncalled `pub fn` in
  the library is dropped by the linker and leaves every function where
  it was, and `#[unsafe(no_mangle)]` is refused by the crate's
  `forbid(unsafe_code)`. Every function's disassembly, addresses and
  branch targets stripped, is compared with main's; each build is
  deleted after its readings. Every reading is `pair <main's binary>`,
  7 pairs, the head the perturbed build. | Measured, main at
  `ddd1707`, version 22, rustc 1.100.1, release build, AMD EPYC 9V74
  runner, the 11 train cases at `CASE_LEN`, 550,000 bytes decoded a
  timing. Main against a byte copy of itself, process noise alone:
  median **1.0057**, pairs 0.9938 to 1.0233. P1, a 112-byte function
  before `codec::decode`'s docs in `src/codec.rs`, all 1,109 functions
  the same instructions and each moved, `codec::decode` by 208 bytes
  (line offset 0 to 16): **1.0014**, 1.0011. P2, a 1,116-byte function
  at the end of `src/literal.rs`, all functions the same, the function
  order changed (`Literal::update` 6,016 bytes earlier): **1.0008**,
  0.9998. P3, a 335-byte function at the end of `src/coder.rs`, the
  same apart from three functions off the `-3` decode path, two of
  `cm_path`'s `-4` walk instances and the encoder's `rank_by_delta`
  (codegen unit placement, inferred, not isolated): **1.0017**, 1.0024. The six layout
  readings span **0.9998 to 1.0024, 0.3%**; with the control 0.6%.
  Their 42 pairs span 0.9884 to 1.0099, and one run's own pairs at
  most 2.2%, the control's 3.0%. | Verdict: **accepted**. On this
  model the whole decode's layout swing sits under its process noise,
  so `pair`'s margin here is set by the run's spread: the borrowed 8%
  sits 27x over the 0.3% layout swing, 13x over the 0.6% with the
  control, and 2.7x over the widest run's 3.0% spread (inferred from
  three perturbations on one model, a lower bound as S2-A161's was). On
  this model the walk alone swung 1.7% (S2-A161), more than the whole
  decode's 0.3%. The walk alone swung 4.1% on an EPYC 9V45 (S2-A171),
  7.4% on a Xeon 6975P-C (S2-A161) and 12% on a Xeon 6973P-C (#2089);
  no whole decode was read on those models, so this model's figure is
  not a floor for them, and whether the whole decode there swings as
  its walk does remains to be tested. |
  **Not measured:** any CPU but this one, the Xeon 6973P-C and 6975P-C
  first; a moved stack, which `pair` gives both children alike and so
  cannot perturb one build; `-4`, `-1`, `-2` decode; Silesia, whose
  tables sit past the cache the train cases' do.
  `research/progress.jsonl` it384. The Xeon 6973P-C under `pair` and
  the walk's driver: S2-A176.
- S2-A175 | ACCEPTED | Charter #1922's bit-identical decode cuts
  (S2-R43's third finding): the range decoder's bit decision without its
  64-bit division, the first suspect S2-A172 named in `decode_bit`'s
  26 ns a coded bit. Hypothesis: `Decoder::decode_bit` and `decode_bits`
  computed `target(BIT_SCALE)`, a division by the interval's width, only
  to compare it with a threshold; the comparison needs no quotient, so
  taking the division off every coded bit lowers the default level's
  decode time with every frame bit-identical. | Mechanism:
  `Decoder::target_below` answers `target(total) < cum` as
  `(value - low + 1) * total <= cum * range`, exact because `floor(x / r) < c` holds
  exactly when `x < c * r` for integers `x >= 0`, `r >= 1`; both products
  are at most 2^48. `decode_bit` and `decode_bits` call it. `Model::decode`,
  which needs the quotient to scan its frequency table, still divides.
  The `baseline_gate` binary holds 101 `div` and `idiv` instructions
  against main's 105. Bit-identity: `tests/golden.rs` unchanged and
  passing; a test at every threshold on both sides of the one value where
  the division is exact; a property over arbitrary intervals; `<=`
  mutated to `<` fails two tests, the negation in `decode_bits` dropped
  fails three. | Measured, main at `aa59727`, version 22, rustc 1.100.1,
  release build, AMD EPYC 9V74 runner. `baseline_gate pair`, 7 pairs,
  the head the branch: **1.0015**, range 0.9909 to 1.0132, no reading
  inside the borrowed 8%. CLI `-3` decode, CPU seconds (user plus
  system), pinned to CPU 3, main and branch alternating, each frame the
  same bytes from both builds, Silesia files at the `bench/corpus.toml`
  pins: `dickens`, 7 rounds, main 1.834 to 1.843 s, branch 1.802 to
  1.822, per-round ratio 0.9788 to 0.9933, median **0.9863**, every round
  below main; `xml`, 11 rounds, main 0.430 to 0.441, branch 0.426 to
  0.436, ratio 0.9740 to 1.0126, median **0.9828**, eight of eleven below
  main. | Verdict: **accepted** (`kind: "patch"`, null deltas, bytes
  unchanged), as S2-A165 was: a division removed from every coded bit,
  not a speedup past a margin. The two Silesia readings, 1.4% and 1.7%
  less CPU, sit under the 8% floor `pair` borrows, and the gate cases
  read no move; S2-A174's 0.3% layout swing on this model was read on
  the gate cases, not these files, so it does not certify them. On this
  model the division is a small part of the frame coder's per-bit work,
  which leaves the one-bit refill loop as the larger suspect (inferred,
  not isolated). | **Not measured:** any CPU but this one; the other ten
  Silesia files; `Model::decode`'s division, which every token flag,
  length bucket, rep slot, offset bucket and residual tree node pays;
  the refill loop. `research/progress.jsonl` it385.
- S2-A176 | ACCEPTED | Issues #2089 and #2100 on the Intel Xeon
  6973P-C: the layout floor of `bit_mix_rate`'s walk and of the whole
  `-3` decode under `baseline_gate pair`, read on one set of builds.
  Hypothesis: on this model, layout-only builds of main stay inside
  `RATE_NOISE_FLOOR`'s 8% on both drivers, and S2-A170's 12% does not
  reproduce under the driver as it stands since S2-A172 and S2-A173
  (condition changed: each bit is now range-decoded, the candidate's
  through `BinaryDecoder` from an integer probability, where S2-A170's
  12% was read on S2-A166's `xor`). | Mechanism: a measurement, no
  code. Each perturbation is S2-A174's shape, one uncalled function of
  multiply-rotate statements kept through the link by a `#[used]`
  static, built into both binaries at once and deleted after its
  readings. Every function's disassembly, addresses and branch targets
  stripped, is compared with main's. Six builds, sizes to the next
  symbol: S1 96 bytes before `codec::decode`'s docs in `src/codec.rs`;
  P1 192 at the end of `src/literal/bit_mix.rs`; Q2 144 and Q7 240
  after the imports of `bench/src/bit_mix.rs`; P3 608 at the end of
  `src/coder.rs`; P2 1,824 at the end of `src/literal.rs`. In
  `bit_mix_rate` all 707 functions keep their instructions and every
  one moves; the timed walk,
  `<BitMix as RateWalk>::walk_byte::<lands_stream<BitMix>::{closure#0}>`,
  349 instructions, sits at line offset 0 on main and Q7 and 32 on
  the other five, at three addresses besides main's. In `baseline_gate` all 1,109
  functions keep their instructions and move, `codec::decode` at line
  offsets 0, 16, 32 and 48 across the six, save P3's two
  `refine_then_update` instances on `cm_path`'s `-4` walk, off the
  `-3` path. | Measured, main at `1cdb219`, version 22, rustc 1.100.1,
  release build, Intel Xeon 6973P-C runner. Walk, 219,956 literal
  bytes, every verdict against one `measure` file of main: main's three
  `measure` processes **0.0899, 0.0895, 0.0916** (round spreads 4.9% to
  7.9%), candidate about 175 ns a literal byte, champion about
  1,950; main's binary against its own file 0.0900, 0.0902. Three
  verdicts a build, all `Some(false)`: S1 0.0924, 0.0894, 0.0896; P1
  0.0905, 0.0902, 0.0903; Q2 0.0887, 0.0895, 0.0890; Q7 0.0890,
  0.0888, 0.0888; P3 0.0909, 0.0909, 0.0911; P2 0.0897, 0.0899,
  0.0899. The 18 readings span **0.0887 to 0.0924, 4.2%**, the build
  medians 0.0888 to 0.0909, 2.4%; S1's 0.0924 and one Q7 reading
  carried one slow round (spreads 20.3% and 19.3%), as S2-A170 and
  S2-A171 saw.
  Whole decode, `pair <main's binary>`, 7 pairs, the 11 train cases at
  `CASE_LEN`, about 0.27 s a timing: main against a byte copy of
  itself **1.0033** and 1.0009; S1 1.0039, 1.0050; P1 0.9913, 0.9810;
  Q2 0.9995, 1.0117; Q7 1.0114, 1.0045; P3 0.9935, 1.0021; P2 1.0093,
  1.0150. The 12 layout readings span **0.9810 to 1.0150, 3.5%**;
  their 84 pairs 0.9099 to 1.0668. One run's own pairs spread up to
  14.1%, the control's 11.8%, so on this model `pair`'s margin is
  often the run's spread and not the floor. | Verdict: **accepted**,
  both halves. The walk's layout swing on this model is 4.2%, inside
  8%: S2-A170's 0.0667 is **not reproduced** under the current driver,
  and its build's source is on no branch, so whether the `xor` driver
  swung or that build did is not separable now. `RATE_NOISE_FLOOR`
  stands. The whole decode swings 3.5% here against 0.3% on the EPYC
  9V74 (S2-A174): narrower than 8% on both models, so #2100's rule
  admits `pair` a floor of its own, which is that issue's step 3 and
  its own PR. Both figures are lower bounds from six perturbations on
  one model, as S2-A161's was. | **Not measured:** the Xeon 6975P-C
  and the EPYC 7763; S2-A166's `xor` driver on this model; a moved
  stack; `-1`, `-2`, `-4` decode; Silesia, whose tables sit past the
  cache the train cases' do. `research/progress.jsonl` it386, it387.
- S2-A177 | ACCEPTED | Charter #1922 question 2, class (b) wired into the
  default level's frames (issue #2124, `FORMAT_VERSION` 23, ADR-0085).
  Hypothesis: `Method::Lz` literals coded through `BitMix` into a stream of
  their own, read by `BinaryDecoder`, leave rung 1's room on train and
  sealed untouched, as S2-A159 priced the walk with ideal cost, and take
  the literal path's decode time from the six-expert mix to the walk's
  integer rate. | Mechanism: the payload header gains the literal stream's
  byte length; the coded bytes are the token stream, which codes as before
  through the dividing `Decoder`, then the literal stream, which the
  encoder codes through `BinaryEncoder` from `BitMix::walk`'s integer
  probabilities and leaves out when the frame codes no literal (the flush
  alone is four bytes). The decoder reads both in token order, so the
  literal walk meets the same `Context` it did. Every filter selector codes
  literals the same way: the column-keyed seventh expert of a transposed
  frame has no wire path left, and `Literal`'s two `Lz` paths
  (`encode_logit_sse`, `encode_column` and their decoders) are unused by any
  frame. Tokens are unchanged (ADR-0080). | Measured, main at `c4becf7`
  (version 22) against this build (version 23), release, AMD EPYC 9V45,
  `baseline_gate delta` over `bench/`'s 11 train cases at `CASE_LEN` 50,000
  and the 2 sealed cases, read once: train mean **-0.022473** b/B,
  `interleaved_audio16` -0.206720, `entropy_ladder_h6` -0.024320,
  `sqlite_like_records` -0.011040, `entropy_ladder_h4` -0.010560;
  `x86_dense_code` **+0.007360**, `json_records` +0.002080,
  `base64_wrapped` +0.000640, `entropy_ladder_h1` +0.000480; sealed mean
  **-0.125120**, `access_log` -0.001280, `gradient_image` -0.248960. The
  Stored floor and every case under `TOLERANCE_BITS` 0.02. Whole `-3`
  decode in the speed gate's unit, the gate cases on the same runner:
  95.92 to **14.55** calibration steps a byte. Real files, `-3`, the
  repository's working tree at `c4becf7`, sizes main to this build:
  `LICENSE` 630 to 652 (+3.49%), `README.md` +0.68%, `ROADMAP.md` +0.33%,
  `Cargo.lock` -0.45%, `research/JOURNAL.md` +0.75%, the 890,152-byte
  `mothergod` executable -0.04%; the 12 files total 602,441 to 604,251
  bytes (+0.30%). Decode of `JOURNAL.md` best of five 0.171 to 0.047 s, the
  executable 0.381 to 0.071 s, `Cargo.lock` 0.026 to 0.008 s, each
  round-tripped byte for byte. A 3,000-byte golden input grows 14 bytes at
  most (`tabular-columns` 112 to 120), the field and the flush. A 20,000
  byte run: 33 to 45 bytes at `-3`, so `-4` now writes the `Cm` frame (36)
  where it wrote the `Lz` one. `hostile_decode`: `Lz` at 256 MiB 45.49 s
  (169 ns a byte) on this CPU, `Cm` at 16 MiB 213.49 s, **469%**: ADR-0079's
  ordering inverts, issue #2133. A scratch timing of 1,000,000 match tokens
  of length 4 at a 4 MiB distance read 61 ns a byte, so a literal is still
  the dearest byte and the bound still reads the all-literal frame. |
  Verdict: **accepted**, the corpus policy's: train mean and both sealed
  cases fall, and no case rises past the gate's tolerance. The cost is
  real and sits on text: the class has no order-0, word or fast and slow
  experts, so source and prose files grow 0.3% to 0.75% and a 1 KB file
  3.5%, against train's synthetic kinds, which gain. Silesia and Canterbury
  are the instrument rung 1 is held on, and they are **not read here**: the
  next finals pass reads both, and a rung 1 loss on either reverts this
  entry's wiring, not the class. | **Not measured:** the finals, at any
  level; `-1`, `-2` and `-4` frames' decode time in the speed gate's unit
  (`-4` carries `Cm` frames, which this change leaves alone); encode time;
  a trimmed `BinaryEncoder` flush, which would return about three bytes a
  frame; whether the gate's `BASELINE_DECODE_COST` 120.0 should fall with a
  gate case now at 14.55. `research/progress.jsonl` it388. The fixture
  `repeated_sentence()` moved from "the quick brown fox ..." to "a quick
  brown fox ...", because `Delta` and `ReverseDelta` code a repeated
  sentence within a few bytes and the new literal coder swapped which is
  smaller.
- S1-P9 | LEAD | Speed of `-4`, the context-mixing path over every byte
  (charter #1763, ADR-0079, S2-A142, S2-A144): on Silesia the one level no
  gzip, zstd or xz level beats on size (on Canterbury the default level
  stands unbeaten too), at a rate no user waits for. Charter and bar
  are issue #2131: at least 1 MB/s encode and decode on both finals, with
  each aggregate at least 10% under xz -9e's. | Evidence, the `-4`
  frontier sections of `docs/benchmarks/silesia.md` and `canterbury.md`
  as of 2026-12-16, AMD EPYC 7763 CI runner, one pass: Silesia 1.521331
  b/B against xz -9e's 1.829058 (-16.8%), encode 0.023 against 1.865 MB/s
  (81x slower), decode 0.071 against 66.867 MB/s (about 940x slower);
  Canterbury 1.047952 against 1.403395 b/B (-25.3%). Both reports print
  `fastest level at least as good as mothergod -4: none`. Silesia at 0.023
  MB/s encodes in about 2.5 hours. A context-mixing decoder runs at its
  encoder's rate, so decode, not encode, is where the bar is hard; that is
  an argument, not a measurement. Candidates, priced in #2131: a prefix
  trial of the real model to pick the filter (S1-A1
  falsified histogram and order-1 proxies, not this); block-split streams
  decoded in parallel (S1-A6 read about 2.3% on the hybrid at 2 MB blocks,
  the tax at 16 MiB and up unmeasured); an integer mixer and calibration
  under ADR-0024's determinism (S1-A5 bought 1.5x to 4x on the hybrid);
  bits saved per nanosecond per input, dropping the tail of the 22; a BWT
  front end with a CM back end, which the journal has no entry for. | Each
  candidate tried gets its own entry with its finals reading; this bullet
  keeps one pointer sentence per slice. The filter picked on a sample of
  the real model is rejected in S2-A188, because near-equal filters rank
  the other way on 1 MiB. Dropping the weakest inputs, candidate 4, is
  rejected in S2-R53: the contexts are 44% of the walk, and a 32%
  remainder no pruning touches is 4x the bar's budget. That remainder is
  the five calibration tables, 26% of the walk, and the mixer about 3%;
  S2-A201 locates a probability once per node for them, byte-identical.
  Candidate 3's `ln` as a bucket table is accepted in S2-A205 (version
  27): -15% encode, -10% decode at equal size, full record in its own entry.
  The same cut for `exp` is accepted in S2-A207 (version 28): about -4%
  both ways at equal size, full record in its own entry.
  `stretch` as an interpolated table, no divide and no `ln`, is accepted
  in S2-A208 (version 29): about -32% encode and -35% decode at equal
  size, full record in its own entry.
  `baseline_gate pair --level 4`, the line a `-4` decode claim pastes in
  place of hand-run CLI seconds, is accepted in S2-A210 as a capability
  patch, full record in its own entry.
  `Slot::update` on `round::nearest` in place of libm `round` is accepted
  in S2-A211 as work removed by construction, bit for bit, no speed
  claimed, full record in its own entry.
  Reading every bucket set before claiming any, and the `sse` `fma`
  priced as a ceiling, are rejected in S2-R55: no reading either way,
  full record in its own entry.
  The literal input swapped for the `Lz` literal walk, `BitMix`, is
  accepted in S2-A212 (version 30): about -15% decode and -13% to -17%
  encode, train and sealed means falling, full record in its own entry.
  The six-expert model that left no frame is deleted in S2-A213, every
  frame unchanged, full record in its own entry.
  Block-split streams decoded in parallel, candidate 2, are rejected as
  the route in S2-R56: 2.1x to 2.8x at 4 MiB blocks for +1.73% of size,
  with today's 16 MiB frames decoded concurrently left as a free 1.5x to
  1.6x (#2266), full record in its own entry.
  Those frames decoded up to four at once in `decompress_bounded` are
  accepted in S2-A214, decoder only: 1.7x to 2.2x on `mozilla` at the
  default level and `-1`, `-4` not timed, full record in its own entry.
  Shorter frames at the default level, charter #2273, are rejected in
  S2-R57: 4 MiB reads 0.49 to 0.51 of xz -9e's Silesia decode rate and
  fails rung 1, full record in its own entry.
  A BWT front end with a context-mixing back end, candidate 5, is read
  as a ceiling in S2-R58: bsc and bzip3 at whole-file blocks clear
  1 MB/s by 5x or more but sit 5.8% over the bar's size on Silesia and
  2.4% on Canterbury, so those two tools miss it; a heavier back end
  over the BWT, which that unspent rate would buy, stays open, full
  record in its own entry.
  Ranked behind M9's #2124 and
  #2125 because release 0.1 waits on M9. **Not measured:** `-4` per file;
  decode cost of any candidate.
- S2-A178 | ACCEPTED | Charter #2125 step 1, S2-R43's stage table re-read
  after class (b)'s literals were wired (S2-A177, `FORMAT_VERSION` 23).
  Hypothesis, the charter's premise: with literals on the integer walk,
  the token stages alone (`Model::decode`, `decode_tokens`, `decode_bits`,
  `decode_offset`) still take more than the bar's whole decode budget on
  Silesia, so a literal path at zero cost would still miss it. |
  Mechanism: a measurement, no code. `decode_profile` (S2-A154) over all
  12 Silesia files in three runs of 4, 2 and 6 files, each under the
  session's 30-minute foreground cap; the stage seconds are `task-clock`
  CPU time, so the three tables add row by row. xz's time is user plus
  system, `taskset -c 3`, each `.xz` decoded to `/dev/null`. | Measured,
  main at `82cfd72`, version 23, rustc 1.100.1, Intel Xeon 6973P-C, CPU
  3, perf 7.0.14, the 12 files at the `bench/corpus.toml` pins,
  211,938,580 bytes, every decode equal, 10,684 samples, **10.70 CPU s**
  (19.8 MB/s):

  | stage | share | s |
  |---|---|---|
  | literal: `BitMix::walk` | 39.1% | 4.18 |
  | literal: `BinaryDecoder::decode` | 3.0% | 0.32 |
  | token: `Model::decode`, `decode_tokens` | 22.2% | 2.38 |
  | token: `decode_bits`, `decode_offset` | 20.3% | 2.17 |
  | copy: `StreamingSink::copy`, `copy_back`, `after_copy` | 5.0% | 0.53 |
  | libc | 5.6% | 0.60 |
  | kernel | 2.0% | 0.21 |
  | rest | 3.0% | 0.32 |

  The six-expert stages, the `Literal` rows and libm read 0.00 s. Per
  class: 21,058,588 literal bytes at **214 ns** each (4.50 s); 13,409,052
  tokens and 190,879,992 copied bytes in 5.08 s, 379 ns a token with every
  literal's flag in it, 26.6 ns a copied byte. xz 5.8.3 `-9e -T1`, the
  same 48,456,004 bytes as S2-R43: 1.92, 1.92, 1.93 CPU s (110 MB/s), so
  the bar on this CPU is **3.84 s** and `-3` sits **2.79x** over it,
  against S2-R43's 19.0x on an EPYC 9V45. | Verdict: **accepted**, the
  premise holds: the token stages take **4.55 s, 1.18x the whole
  budget**, 5.08 s with the copy (1.32x). The new finding is the other
  half: the literal path alone takes 4.50 s, 1.17x the budget, against
  182 ns a literal byte with tokens and copy at zero, so neither path fits
  alone and the 2.79x cut falls on both. Literals are 9.9% of the output
  and 42% of the time; tokens are the other 42%. `decode_bits` has had
  no division in its bit decision since S2-A175, so #2125's "one range
  division per bit" is stale for the decision; each raw bit still runs
  `narrow` and the one-bit renormalization loop, and which of the two
  costs more is not isolated. | **Not measured:** an unprofiled `-3`
  decode time (the table is CPU time under `perf` at 999 Hz); any CPU
  but this one, so the 9V45 figures of S2-R43 compare in shares, not
  seconds; Canterbury; the per-file split. `research/progress.jsonl`
  it389.
- S2-R47 | REJECTED | Charter #2125, the one-bit refill loop S2-A175
  named the larger suspect in the dividing `Decoder`'s per-symbol work.
  Hypothesis: `Decoder::decode`'s renormalization, one input bit per loop
  turn, runs as at most two batches, the leading bits `low` and `high`
  share and then the underflow run where `low` reads `01..` and `high`
  `10..`, each counted with one leading-zero or leading-one count and
  filled from one multi-bit input read; every token symbol and raw bit
  of `-3` decodes faster, every frame bit-identical. | Mechanism of the
  failure: the loop it batches averages under one turn a symbol, so
  there are no turns to save and the batch's fixed work lands on every
  call. A scratch counting build of main, deleted with this verdict, read
  **3,041,440** turns over **3,384,720** `decode` calls in one
  `decode-seconds` run of the gate cases, five decodes of each,
  **0.90** a call, identical on two runs of a recount (#2158): the
  one-bit loop's common case is one compare that exits or one turn. The
  batched form pays two counts, a min, three masked shifts and an 8-byte
  big-endian window load with its bounds check on every call. The
  rewrite was exact: a property held it to the one-bit loop as an oracle,
  state for state over arbitrary intervals, values and input positions,
  and two mutants each failed it. Three tries, each against main's
  binary: it390, two input reads a call, one a run; it391, one read of
  both runs' bits, which fit 32 because the second run counts at most
  `31 - shared` ones; it392, it391 with a return before any read when
  neither run drops a bit. | Measured, main at `ccaaf89`, version 23,
  rustc 1.100.1, release build, AMD EPYC 7763 runner, `baseline_gate
  pair <main's binary>`, 7 pairs a reading, the 11 train cases at
  `CASE_LEN` 50,000; output bytes unchanged by construction, so train
  delta 0. Control, main against a byte copy of itself: `head/base decode
  time 0.9985, median of 7 pairs, range 0.9939 to 1.0064, margin 4.0%
  (PAIR_NOISE_FLOOR): no reading (inside the margin)`. it390: `head/base
  decode time 1.0614, median of 7 pairs, range 1.0583 to 1.0645, margin
  4.0% (PAIR_NOISE_FLOOR): head decode time +6.1%`. it391: `1.0503,
  range 1.0421 to 1.0556 ... +5.0%`. it392: `1.0437, range 1.0381 to
  1.0513 ... +4.4%`. | Verdict: **rejected**, every try slower past the
  margin and every pair above 1; all code deleted. The renormalization
  is not where a token symbol's time goes on these cases: what remains
  per `Model::decode` symbol is `target`'s division, `narrow`'s two, and
  the linear frequency scan, which only #2125's move to `coder::binary`
  removes. S2-A178's open split between `narrow` and the loop on raw
  bits now leans to `narrow`, inferred and not isolated. | **Not
  measured:** turns a call on Silesia, whose raw offset bits each take a
  turn of their own; any CPU but this one; `-4`'s `Cm` frames, which
  decode through the same loop. `research/progress.jsonl` it390 to
  it392.
- S2-A179 | ACCEPTED | Charter #2125 step 2, first slice (the
  2026-12-17 direction): raw bits leave the range coder
  (`FORMAT_VERSION` 24, ADR-0087). Hypothesis: every raw bit, a
  distance's residual bits and a length's below its tree's four, costs
  one bit in any coder, so writing them into a plain bit stream read
  with shifts removes S2-A178's `decode_bits` work from `-3`'s token
  decode on Silesia and moves ratio by the new header field and its
  padding alone. | Mechanism: the payload header gains `raw_len`, a
  `u64`; the coded bytes are the token stream, the raw bit stream, then
  the literal stream. `coder::raw::BitWriter` packs each field most
  significant bit first; `BitReader::read` takes a field of up to 32
  bits as one 8-byte big-endian load and two shifts, zero past the end.
  The range coder's `encode_bits` and `decode_bits` lost their last
  callers and are deleted. | Measured, main at `a4df815` (version 23)
  against this build (version 24), release, AMD EPYC 7763 runner.
  `baseline_gate delta` over `bench/`'s 11 train cases at `CASE_LEN`
  50,000: train mean **+0.001251** b/B, every case +0.001280 or
  +0.001440 (8 or 9 bytes) but `entropy_ladder_h8`, a `Stored` frame,
  0; sealed, read once, mean **+0.001360**, `access_log` +0.001280,
  `gradient_image` +0.001440. `baseline_gate speed`, same runner: 12.63
  to **10.61** calibration steps a byte. `baseline_gate pair <main's
  binary>`: `bench speed pair: head/base decode time 0.9230, median of 7
  pairs, range 0.9113 to 0.9358, margin 4.0% (PAIR_NOISE_FLOOR): head
  decode time -7.7% on AMD EPYC 7763 64-Core Processor`. Silesia `xml`
  and `samba` at the `bench/corpus.toml` pins, 26,951,680 bytes,
  `decode_profile` once per build, CPU 3, perf 7.0.14: main 1,136
  samples, 1.14 CPU s, this build 978 samples, **0.98 CPU s**; the raw
  stage (`decode_bits` then `BitReader::read`, with `decode_offset`)
  0.13 to **0.01** s, `Model::decode` with `decode_tokens` 0.25 to 0.22
  s, the copy class 0.46 to 0.29 s, **405.0 to 257.7 ns a token** with
  every literal's flag in it; the literal class 0.57 s on both, 266.8
  and 267.8 ns a byte. Unprofiled decode, best of five, `taskset -c 3`:
  `samba` 0.97 to **0.85** s, `xml` 0.10 to 0.08 s; each round-tripped
  byte for byte. Sizes: `xml` 470,454 to 470,462 bytes, `samba`
  4,110,667 to 4,110,685, two frames. Golden frames grow 8 or 9 bytes
  each, every selector the same. | Verdict: **accepted**, on ADR-0084's
  trade and not on the corpus policy's ratio rule: train and sealed
  both rise, by the field and the padding and by nothing else, so the
  ratio experiment's rule ("train improvement and no validation
  regression") is not met; ADR-0084 admits spending rung 1's room for
  the bar, and the slice spends 8 or 9 bytes a frame for the pair's line
  above and two Silesia files' decode at 0.98 CPU s where main's took
  1.14. The token path is still over budget: `Model::decode`'s
  division and linear scan, 0.22 s here, are the direction's next
  slice, flag, length, slot and bucket through `coder::binary`. | **Not
  measured:** the other 10 Silesia files and Canterbury, so the finals
  share and rung 1 wait on the next report pass; whether `xml` and
  `samba` are the token-heaviest files, which no per-file split ranks;
  `hostile_decode`, whose dearest frame is all literals and carries no
  raw bit; encode time; any CPU but this one. `research/progress.jsonl`
  it393.
- S2-A180 | ACCEPTED | Charter #2147 step 1, the encode reading S2-R43 gave
  decode, and step 2's first try, the cheapest cut it ranks: the match
  finder's suffix scan compares eight bytes a step. Hypothesis: the byte
  loop in `suffix_common_len` is the largest single cost of `-3`'s encode,
  and a word loop leaves every output byte as it was and cuts encode CPU
  on text and binary alike. | Mechanism: the scan sits under
  `BinaryTreeMatchFinder::insert_and_find` and `match_len`, so every
  position of every DP round pays it. Two 8-byte loads, one XOR and a
  `trailing_zeros` replace up to eight compares and branches, and a byte
  loop finishes the tail, so the result equals the byte loop's by
  construction. The release binary gains three `tzcnt` or `bsf`
  instructions (32 to 35 by `objdump`). | Measured, main at `f2e980b`
  (version 23), release build with line tables, AMD EPYC 9V45 4 logical
  cores runner, Silesia at the `bench/corpus.toml` pins (SHA-256
  checked), `mothergod -3 -c` one file at a time. **Stage reading**,
  `perf record -e cpu-clock -F 499`, `perf report --sort srcline` with
  each `lz.rs` line mapped to its enclosing function, so a sample inside
  inlined `core` code (`index.rs`, `cmp.rs`) or on `lz.rs` line 0 is
  unattributed and every share is a floor. Share of encode CPU on `xml`,
  `dickens`, `ooffice`: binary-tree match finding **54.1%, 68.1%,
  59.4%**, of which the byte loop in `suffix_common_len` alone is 35.0%,
  35.2%, 28.5%; the DP's relax and reconstruct 11.0%, 5.3%, 6.5%; the
  greedy seed's `MatchFinder` and `parse_greedy` 2.5%, 7.0%, 8.2%; the
  coder (`Encoder::encode`, the literal walk) under 2% on `xml`. Pricing
  and the filters are under 1%. **Trial reading**, a temporary
  `eprintln!` in `codec::trial_body` printing each trial's input length,
  candidate, reach, body size and seconds, deleted after the run, every
  Silesia file once: 81 narrow trials, 17 wide and 17 far, thread time
  991 s, 261 s and 329 s of 1,581 s, so the narrow trials are 62.7%, the
  wide 16.5% and the far 20.8%. A trial costs 12.2 s narrow, 15.3 s wide
  and 19.4 s far on average, so one far trial is 1.6x a narrow one. On the
  seven single-block files that print whole (`dickens`, `mr`, `ooffice`,
  `osdb`, `reymont`, `sao`, `x-ray`): the narrow winner is `Identity` on
  two, `Reverse` on three, `Bcj` on one and `Delta(1)` on one; the narrow
  trials that did not win hold **79%** of narrow thread time (263.7 of
  331.9 s) and 49% of all trial time; the far trial beats the narrow
  winner on all seven, by 0.45% to 3.79%; `Transpose(96)` and
  `ReverseDelta` never win and `Delta(1)` wins on `x-ray` alone, by 5.9%
  over `Identity`; `Reverse` against `Identity` differs by at most 0.5% on
  every file where either wins. `xml` runs five trials of about 4.3 s
  (`Identity` narrow, wide and far differ by 5 bytes), 12.9 s wall for
  21 s CPU. **The try**, main at `84a76ee` (version 24) against this
  build, `mothergod -3 -c`, alternating, one run each, eight files under
  10 MB: every output `cmp`-equal; wall time summed 324.0 s to **273.3 s**
  (-15.7%), user time 568.2 s to **471.5 s** (-17.0%), per file wall from
  -5.1% (`x-ray`) to -30.6% (`reymont`) with runner noise showing in the
  champion's `reymont` (59.5 s against 36.7 s in the trial run). The
  first pass, `xml` 11.8 and 11.7 s to 9.4 and 9.0 s, `ooffice` 25.7 and
  22.3 s to 23.7 and 20.5 s, `dickens` 43.0 and 44.0 s to 38.6 and 44.3
  s, shows the same direction and the same noise. `baseline_gate check`:
  13 cases, no regression, output unchanged, so train and sealed deltas
  are 0 by construction. | Verdict: **accepted** as work removed by
  construction, bytes identical on 8 Silesia files, 11 train and 2
  sealed cases, a unit test and a property test each pinning the word
  loop to the byte loop (a mutant shifting by 4 instead of 8 fails both).
  Encode only: `decode`, `FORMAT_VERSION` and the golden frames are
  untouched. The reading ranks the next tries, unrun: (1) trials, 79% of
  narrow time spent on candidates that lose, so a screen on a block prefix
  that runs the full parse only on the prefix's best candidate, priced on
  `--len` cases and Silesia against the 0.7% room rung 1 leaves; trial
  parallelism hides part of it, since `xml`'s five trials cost 12.9 s wall
  for 21 s CPU; (2) the reach trials, 37% of thread time for a 0.45% to
  3.79% gain, so a cheaper test of whether a wide or far parse can win;
  (3) the tree walk's own loop (`lz.rs` line 642, 8% to 23% of samples),
  pointer chasing through `left`, `right` and `data` per candidate, where
  prefetching or a narrower node layout is untried. | **Not measured:**
  `nci`, `webster`, `mozilla` and `samba` under the clock (their blocks
  interleave in the trial log and each runs minutes), Canterbury, any CPU
  but this one, run-to-run spread beyond the two passes above, and the
  suffix scan's share of the far trial alone. `research/progress.jsonl`
  it394.
- S2-A181 | ACCEPTED | Charter #2125 step 2, second slice (the 2026-12-17
  direction): flag, length bucket, distance bucket and rep slot code
  through `coder::binary` (`FORMAT_VERSION` 25, ADR-0088). Hypothesis:
  the token symbols' order-0 frequency tables cost a division for the
  target, two to narrow and a linear scan a symbol, so coding each as
  binary decisions through the division-free coder cuts S2-A178's token
  stage on Silesia, at a ratio cost the new adaptive rule decides. |
  Mechanism: a flag and a rep slot are unary runs, a bucket symbol a
  five-decision tree, a length's modeled residual bits one slot each as
  before; every slot is `literal::bit_mix::Slots`, the literal walk's
  counter (moves `1 / (count + 1.5)` of the way, count to 1023), read as a
  24-bit probability. The decoder rejects a bucket past its alphabet. The
  frequency table `Model` and its tests are replaced by `Decisions`; the
  header and the three streams are as at version 24. `decode_profile`
  gains a rule for `decode_length` and one rule of attribution: the binary
  coder's `decode` now serves tokens too, so a chain that reaches
  `Decisions::decode` moves its sample from the literal row to the token
  row. | Measured, main at `7d77116` (version 24) against this build,
  release, Intel Xeon 6975P-C 4 cores, rustc 1.100.1. `baseline_gate
  delta` over `bench/`'s 11 train cases at `CASE_LEN` 50,000: train mean
  **-0.003040** b/B, from -0.010880 (`x86_dense_code`) to +0.000160
  (`interleaved_audio16`); sealed, read once, mean **-0.000560**,
  `access_log` -0.001440, `gradient_image` +0.000320 (2 bytes). `baseline_gate
  speed`: 12.58 to **11.68** calibration steps a byte. `baseline_gate pair
  <main's binary>`: `head/base decode time 0.9264, median of 7 pairs, range
  0.9236 to 0.9304, margin 4.0% (PAIR_NOISE_FLOOR): head decode time
  -7.4%`. Silesia `xml` and `samba` at the `bench/corpus.toml` pins
  (SHA-256 checked), `mothergod -3`, 26,951,680 bytes: `xml` 470,462 to
  **466,533** (-0.84%), `samba` 4,110,685 to **4,090,217** (-0.50%);
  unprofiled decode, best of 7, `taskset -c 3`, each round-tripped byte for
  byte: `xml` 0.0727 to **0.0598** s (-17.7%), `samba` 0.6672 to
  **0.5914** s (-11.4%). `decode_profile` once per build over both files,
  `decode_length` ruled in both: 757 samples, **0.76 CPU s** to 664
  samples, **0.66 CPU s**; token row (`Model::decode`, `decode_length`,
  `decode_tokens` at 0.23; `Decisions::decode`, `decode_unary`,
  `decode_tree`, `decode_length`, `decode_tokens` at 0.13); raw-bit row
  0.00 to 0.01; copy class **248.9 to 164.8 ns a token** with every
  literal's flag in it; literal class 191.7 to 196.3 ns a byte, `BitMix::walk`
  0.32 to 0.33 s. Golden frames move by 0 to 4 bytes. | Verdict:
  **accepted**: train and sealed means both fall, so the ratio experiment's
  rule is met on the means (`gradient_image` rises 2 bytes), and the token
  stage's time falls by 43% of its row on these two files. The binary
  coder's `decode` is not always inlined into `Decisions::decode`
  (`nm` on the profile build shows both out of line), so a token bit
  sampled inside it with no caller in the chain reads as a literal bit; the
  literal row's 0.09 s on both builds bounds that leak. The two builds'
  literal counts differ (2,130,846 and 2,131,031), because a trial's
  winner follows body size, so the class rows are not over one token
  sequence. The next lead is the token stage's 0.13 s: the slot rate is the
  literal walk's, never tuned for tokens, and the two coded streams could
  share one. | **Not measured:** the other 10 Silesia files and
  Canterbury, so rung 1 and the finals' decode share wait on the next
  report pass; `-4`; `hostile_decode`, whose dearest frame is all
  literals (a flag is now one decision); encode time; any CPU but this
  one; `cargo mutants` on `src/model.rs` (cut off by the session's
  time at 1 of 43). `research/progress.jsonl` it395. Token slot limit
  at 30, rejected: S2-R50.
- S2-A182 | ACCEPTED | Charter #2147 step 2, second try, the first of
  S2-A180's ranked cuts: on a block of 4 MiB or more `-3` scores each
  shortlisted filter on a sample and runs the narrow, wide and far trials
  on the best one alone. Hypothesis: 79% of narrow trial time went to
  candidates that lose (S2-A180), a sample parse ranks them well enough
  that the winner is the full search's on most inputs, so `-3`'s encode CPU
  falls by about the losers' share while ratio moves by the rare mispick.
  | Mechanism: `codec::screen` parses four 256 KiB slices of each
  candidate's filtered stream, evenly spaced from byte 0 to the last byte,
  as one input at `Reach::Standard`, and scores the body size scaled by the
  filtered stream's length; the first smallest wins, the serial rule's tie.
  A candidate then costs a fixed 1 MiB of parse where a trial costs the
  block. Input under 4 MiB, one candidate, and `-4` (`Level::Extreme`,
  whose `Method::Cm` trial sets its size) keep the full search. Encoder
  only: `decode`, `FORMAT_VERSION` 25 and the frame layout are untouched,
  the default gate's 50,000-byte cases and every golden frame are
  unchanged because nothing under 4 MiB is screened. | Measured, main
  `540647b` (version 25) against this build, release, Intel Xeon 6975P-C 4
  cores. **Train**, `baseline_gate measure` then `delta`, `--len 4194304`
  so every case is screened (11 cases): mean **+0.000026** b/B, from
  `interleaved_audio16` +0.000251, `entropy_ladder_h6` +0.000022 and
  `h4` +0.000013, the other eight cases 0. **Sealed**, read once,
  `--len 4194304 --sealed`: `access_log` and `gradient_image` 0.000000.
  **Silesia**, the eight files under 10 MB, `mothergod -3 -c`, champion
  and try alternating per file, one run each: wall time summed 290.2 s to
  **178.7 s** (-38.4%), user time 500.8 s to 262.1 s (-47.7%), per file
  wall from -20.6% (`xml`) to -49.8% (`x-ray`); output bytes summed
  22,387,538 to 22,404,998 (+0.078%): `osdb` **+17,987 (+0.62%)**, the
  one mispick, `reymont` -346, `x-ray` -181, five files byte-identical.
  The parameters (four slices, 256 KiB, the 4 MiB threshold) were fixed
  before any Silesia read and are not tuned on it. | **First build
  rejected**, it396: the score was the sample's body alone, and
  `Candidate::Base64`, whose stream is a quarter shorter, covers more of
  the input per sample and lost every comparison it should have won:
  train +0.003208 b/B, `base64_wrapped` +0.034925. Scaling by the filtered
  length is the fix. | Verdict: **accepted** as a trade on the charter's
  rule (cheap tries priced in b/B on train against rung 1's 0.7% room on
  Silesia), not on the corpus policy's ratio rule: train rises by 0.000026
  and sealed does not move. Rung 1's room on Silesia was 0.7% in the
  2026-12-16 pass; the aggregate over all twelve files is read by the next
  report pass, not here.
  `Level::Best`'s doc and the changelog state it. Ranks the next tries,
  unrun: (1) `osdb`'s mispick, a screen that keeps two candidates when
  their scores sit within a margin, the margin set on train cases at
  `--len` and never on a final; (2) S2-A180's reach trials, now the larger
  share since the narrow search is one trial, a cheaper test of whether a
  wide or far parse can win; (3) the tree walk's loop in `lz.rs`.
  | **Not measured:** `mozilla`, `nci`, `webster`, `samba` and Canterbury
  under the clock or in bytes, any CPU but this one, run-to-run spread
  beyond one run each, and whether `osdb`'s loss is the sample's slices or
  the metric. `research/progress.jsonl` it396, it397.
- S2-A183 | ACCEPTED | Charter #2147 step 2, third try, a schedule cut S2-A182
  opened: with a shortlist of one, which every screened block of 4 MiB or
  more now is, the reach trials' candidate is known before the narrow
  trial ends, so the far trial starts beside the narrow one. Hypothesis:
  after S2-A182 a screened block runs its narrow trial alone while the
  second worker idles, then wide beside far, so starting far at once
  cuts `-3`'s wall time on single-block files with every output byte as
  it was. | Mechanism: `codec::lone` spawns the longest trial (far, or
  wide on input with no far trial) on the second worker and runs narrow
  then wide on the calling thread; `codec::settle`, now shared with
  `widen`, keeps the serial rule. A block's wall time goes from narrow
  plus the larger reach trial to the larger of far and narrow plus wide,
  so the saving is far's excess over wide, at most the narrow trial: on
  `xml`, whose three trials cost about the same (S2-A180), it is near
  zero. Live trials stay at `workers`, so the 1 GiB bound is untouched;
  one worker runs the three in `widen`'s order. | Measured, main
  `a58828c` (version 25) against this build, release, rustc 1.100.1,
  AMD EPYC 7763 4 logical cores runner, Silesia's eight files under 10 MB
  at the `bench/corpus.toml` pins (SHA-256 checked), `mothergod -3 -c`,
  every output `cmp`-equal. Pass 1, champion first per file: wall summed
  196.63 s to **174.61 s** (-11.2%), user 291.49 to 286.56 s; pass 2, try
  first per file: wall 203.88 to **182.16 s** (-10.7%), user 302.51 to
  299.15 s. Per file wall, pass 1 then pass 2: `xml` -1.3%, -2.8%;
  `ooffice` -8.3%, -5.3%; `reymont` -8.0%, -8.0%; `sao` -9.4%, -16.0%;
  `x-ray` -17.4%, -13.2%; `mr` -12.1%, -10.2%; `osdb` -11.4%, -14.2%;
  `dickens` -13.4%, -9.0%. Peak RSS within 13 MB of the champion's on
  every file, never above it by more than 0.1 MB. `baseline_gate measure`
  then `delta` at `--len 4194304`, so every case is screened and takes
  the new path: train mean **0.000000** over 11 cases, sealed, read once,
  **0.000000** over 2. `baseline_gate check`: 13 cases, no regression,
  output unchanged. | Verdict: **accepted** as work moved off the
  critical path by construction, bytes identical on 8 Silesia files and
  13 gate cases at 4 MiB. Encoder only: `decode`, `FORMAT_VERSION` and
  the golden frames are untouched. S2-A182's ranked tries (1) to (3)
  stand unrun. | **Not measured:** `mozilla`, `nci`, `webster`, `samba`
  (their blocks encode one trial at a time beside the other block, except
  the last, which takes this path), Canterbury (no file reaches 4 MiB;
  a one-candidate shortlist over 1 MiB takes it), any CPU but this one,
  spread beyond the two passes. `research/progress.jsonl` it398.
- S2-A184 | ACCEPTED | Charter #2147 step 2, fourth try, S2-A182's ranked
  try (2), a cheaper test of whether a wide or far parse can win: on input
  past `lz::WIDE_WINDOW` the search runs one reach trial, far, and drops
  the wide one. Hypothesis: far's window holds wide's, so on far-sized
  input the far body is nearly always the smaller and the wide trial is
  work whose body is never kept; dropping it cuts `-3`'s encode by about
  the wide trial's share, 16.5% of trial thread time in S2-A180, more in
  wall time where it sat on the critical path, at a train cost confined to
  inputs where wide beat both narrow and far. | Mechanism:
  `codec::reach_trial` names the one reach a length tries (far past 2 MiB,
  wide past 1 MiB, none below); `search`'s early guess, `widen`, `lone`
  and `settle` carry that one reach, and `settle` keeps its body only when
  strictly smaller than the narrow one. A screened block on two workers now
  costs the larger of the narrow and far trials, where S2-A183 left the
  larger of far and narrow plus wide; a block encoded on one worker, every
  block of a multi-block stream but the last (`write.rs`), drops one of
  three trials. Input from 1 to 2 MiB is unchanged. Encoder only, and
  `Level::Extreme`'s `Method::Lz` search takes the same rule. | Measured,
  main `a64e7e6` (version 25) against this build, release, rustc 1.100.1,
  Intel Xeon 6975P-C 4 cores. **Train**, `baseline_gate measure` then
  `delta` at `--len 4194304`, so every case is past the wide window: mean
  **+0.000031** b/B over 11 cases, all of it `x86_dense_code` +0.000343
  (the one case where wide was kept), the other ten 0. **Sealed**, read
  once, `--len 4194304 --sealed`: `access_log` and `gradient_image`
  **0.000000**. `baseline_gate check`: 13 cases, no regression, output
  unchanged. **Silesia**, all twelve files at the `bench/corpus.toml`
  pins (SHA-256 checked), `mothergod -3 -c`, every output `cmp`-equal to
  the champion's and the try's decoded to its input. Pass 1, champion
  first per file: wall summed 535.03 s to **382.10 s** (-28.6%), user
  852.77 to 603.82 s (-29.2%); pass 2, try first: wall 533.22 to **373.59
  s** (-29.9%), user 842.56 to 591.75 s (-29.8%). Per file wall, pass 1
  then pass 2: `xml` -41.5%, -41.4%; `ooffice` -33.2%, -31.7%; `reymont`
  -27.6%, -29.2%; `sao` -22.4%, -24.0%; `x-ray` -16.6%, -27.3%; `mr`
  -21.3%, -29.1%; `osdb` -26.9%, -28.4%; `dickens` -26.9%, -24.1%; `samba`
  -32.5%, -31.9%; `nci` -30.5%, -30.4%; `webster` -27.0%, -31.2%;
  `mozilla` -31.0%, -30.0%. Peak RSS within 160 KiB of the champion's on
  every file. | Verdict: **accepted** as a trade on the charter's rule, as
  S2-A182 was: train rises by 0.000031 and sealed does not move, and on
  Silesia the wide trial's body was never the kept one, so its whole cost
  goes with no byte moved. `Level::Best`'s doc and the changelog state it.
  S2-A182's ranked tries (1), `osdb`'s mispick, and (3), the tree walk's
  loop, stand unrun. | **Not measured:** Canterbury (no file reaches 1
  MiB, so byte-identical by construction), `-4`'s encode time and bytes,
  any CPU but this one, spread beyond the two passes.
  `research/progress.jsonl` it399.
- S2-A185 | ACCEPTED | Issue #1862's fuzz floor, the half S2-A143 left:
  an empty `roundtrip` execution under the fuzz build still cost about
  25x release. Hypothesis: at version 25 an empty `compress` no longer
  builds `literal::Literal` (78 allocations, 3.8 MB, against 1,720 and
  30.9 MB at filing), and the floor is now `lz::MatchFinder::new`'s
  `vec![NO_POSITION; 1 << HASH_BITS]`, a 512 KiB `u32::MAX` fill paid on
  every `parse_greedy` call however short the input. Release lowers it
  to a memset; trace-compares instruments it as a 128 Ki-iteration loop.
  `perf record -e cpu-clock` on the fuzz build put the two hottest
  instructions of `parse_greedy` on that fill, and `parse_greedy` at 57%
  of an empty execution. | Mechanism: the hash chain stores
  `Option<NonZeroU32>`, position plus one, so "no position" is the
  all-zero pattern and std's zero-niche specialization of `vec![None; n]`
  allocates through `alloc_zeroed` (checked with a counting allocator:
  main `alloc 524288`, this build `alloc_zeroed 524288`). S2-R40's
  objection to a zeroed `freq` was a fallible allocation that cannot ask
  for zeroed pages without `unsafe`; `MatchFinder::new` was already an
  infallible `vec!`, so that condition does not hold here. A
  compile-time assert keeps a link at 4 bytes. | Measured, main `a64e7e6`
  (version 25) against this build, AMD EPYC 9V74 4 logical cores runner.
  Fuzz build (`cargo fuzz build roundtrip`, cargo-fuzz 0.13.2, rustc
  1.102.0-nightly 2026-12-16, ASan defaults), `-runs=200` per process,
  three interleaved rounds, per execution: empty main 9.13 to 9.18 ms,
  this build **2.96 to 3.00 ms**; S2-A143's 512 bytes (sha256 `61a2c062`)
  main 58.2 to 59.6 ms, this build 49.1 to 50.6 ms; 180 bytes of English
  text main 51.7 to 52.7 ms, this build 39.4 to 39.9 ms. Release (rustc
  1.100.1), `compress`, `decompress`, `decompress_to_writer` as the
  target runs them, minimum of 200 calls, three interleaved rounds: empty
  345.4 to 346.4 us against 345.4 to 345.8 us; 512 bytes 2.262 to 2.281
  ms against 2.276 to 2.281 ms; 180 bytes 1.166 to 1.204 ms against
  1.167 to 1.174 ms, inside each other's spread. `parse_greedy` alone on
  2.75 MB of mixed source text and binary, best of 7, two interleaved
  rounds: 439.1 and 444.2 ms against 438.8 and 442.4 ms, token count
  equal. The empty floor is now **8.6x** release, inside #1862's 10x. |
  Verdict: **accepted**; encoder internals only, `baseline_gate check`
  13 cases with output unchanged, `tests/golden.rs` unchanged, so ratio
  deltas are 0 by construction. | Not finished: on non-empty input over
  `OPTIMAL_MIN_LEN` the fuzz floor is `BinaryTreeMatchFinder::new`'s
  same 512 KiB `head` fill, inlined into `parse_rounds` and 65% of its
  samples at 180 bytes, still about 34x release. That finder is the
  `dp_round` hot path at 16 MiB, so its change needs an encode-speed
  reading of its own. **Not measured:** any CPU but this one, the
  `frame_recipe` and `frame_mutate` targets. `research/progress.jsonl`
  it400.
- S2-A186 | ACCEPTED | Charter #2147 step 2, fifth try, S2-A182's ranked
  try (3), the tree walk's loop: each `BinaryTreeMatchFinder` node keeps
  its two children in one `[u32; 2]`, read before the compare. Hypothesis:
  a walk step pays two dependent cache misses, the compare's word load of
  `data` and then, behind the compare's branch, the chosen child's link in
  one of two arrays; loading both children at the top of the step makes
  the link load independent of the compare, so the two misses overlap and
  `-3`'s encode CPU falls with every output byte as it was. | Mechanism:
  `left` and `right` become one `links` vector of pairs indexed by `Side`;
  a `Chain` carries the side it links through. The walk still visits each
  node once and `link` writes only the previous tail's slot, so reading
  the pair before `link` reads what the old order read. The finder holds
  the same 8 bytes a position. **Profile**, `perf record -e cpu-clock -F
  499 --sort srcline`, `ooffice`, line tables: main's loop condition, where
  the child load is consumed, 25.0% of samples and the word load 15.8%;
  this build's pair load 21.3% and the word load **6.6%**, the two
  together 40.7% to **27.9%**. | Measured, main `ba330b1` (version 25)
  against this build, release, rustc 1.100.1, AMD EPYC 9V45 4 logical
  cores runner, all twelve Silesia files at the `bench/corpus.toml` pins
  (SHA-256 checked), `mothergod -3 -c`, alternating per file, every output
  `cmp`-equal. Pass 1, champion first: wall summed 340.79 s to **311.04
  s** (-8.7%), user 536.08 to 493.25 s (-8.0%). Pass 2, try first: wall
  321.12 to **305.98 s** (-4.7%), user 502.25 to 485.38 s (-3.4%). The
  try is faster on 22 of 24 file pairs; `ooffice` and `reymont` in pass 2
  read +4.5% and +2.1%. Peak RSS under glibc's default policy reads up to
  25 MB higher on four files (`sao` 380,800 to 405,312 KB) and equal on
  the other eight; with `MALLOC_MMAP_THRESHOLD_=131072` both builds read
  within 0.2 MB (`xml` 234,832 and 234,716 KB, `sao` 356,412 and 356,272
  KB), so the live bytes are equal and the shift is the allocator's
  dynamic threshold meeting one `8n`-byte block where there were two of
  `4n`. `baseline_gate check`: 13 cases, no regression, output
  unchanged. | **Second try rejected**, it401: on top of the pair, a
  `black_box` read of each child's `data` at `start` before the compare,
  the safe stand-in for a prefetch under `forbid(unsafe_code)`, against
  the pair alone on `ooffice`, `dickens`, `samba`, `webster`, one pass
  with the try second: wall 119.42 to 129.02 s (+8.0%), user 181.48 to
  197.60 s (+8.9%), slower on all four. Two extra bounded loads and
  branches and a stack store under `black_box`'s memory clobber each step
  cost more than the miss they warm. | Verdict: **accepted** as work
  removed by construction, bytes identical on twelve Silesia files and 13
  gate cases. Encoder only: `decode`, `FORMAT_VERSION` and the golden
  frames are untouched. S2-A182's ranked try (1), `osdb`'s mispick, stands
  unrun. | **Not measured:** `-2` and `-4`, whose `Lz` trials walk the
  same tree; Canterbury; any CPU but this one; spread beyond the two
  passes; whether the run order, which moved the gain from 8.7% to 4.7%,
  is the runner or the cache. `research/progress.jsonl` it401, it402.
- S2-A187 | ACCEPTED | Charter #2147 step 2, sixth try, from S2-A180's
  stage reading (binary-tree match finding 54% to 68% of `-3`'s encode
  CPU): the DP rounds share one match search. Hypothesis:
  `BinaryTreeMatchFinder::insert_and_find` reads `data`, the reach's
  window and the two per-pass constants alone, never a price, so each of
  `lz::DP_ROUNDS`'s three `dp_round` calls rebuilt the finder and walked
  the same tree to the same candidates; one walk recorded for all three
  cuts about two thirds of the match finding with every output byte as it
  was. Not S2-R2's condition: that entry is the fused walk's cost on a
  long run, and this changes how often the walk runs, not the walk. |
  Mechanism: `lz::find_matches` records one `MatchCandidate`,
  `Option<(u32, Distance)>`, a position and drops the finder;
  `dp_round` reads the slice. `parse_rounds` calls it once, lazily, after
  the greedy seed's list is freed and before the first round allocates
  `parent`, so the finder's 8 bytes a position and the candidates' 8
  never live beside `parent` together and the peak is the one a round
  walking its own finder had; a compile-time assert holds a candidate at
  a node's width. Zero rounds (`-1`) never pay the walk; one round (`-2`)
  pays it once, as before, plus the slice. | Measured, main `59be3a4`
  (version 25) against this build, release, rustc 1.100.1, AMD EPYC 9V74
  4 logical cores runner, all twelve Silesia files at the
  `bench/corpus.toml` pins (SHA-256 checked), `mothergod -3 -c`,
  alternating per file, every output `cmp`-equal and every try output
  decoded back to its input. Pass 1, champion first: wall summed 426.93 s
  to **249.79 s** (-41.5%), user 680.26 to 401.29 s (-41.0%). Pass 2,
  try first: wall 417.44 to **246.07 s** (-41.1%), user 663.97 to 395.08
  s (-40.5%). Per file wall, pass 1 then pass 2, from `nci` -34.3%,
  -33.5% and `xml` -37.8%, -36.7% to `samba` -46.2%, -45.2%; faster on
  24 of 24 pairs. Peak RSS under glibc's default policy equal or lower
  on eleven files in both passes (`sao` 405,312 to 357,664 KB,
  `samba` 506,692 to 446,128 KB); `mozilla` read 850,120 to 871,276 KB in
  pass 1 and 850,288 to 848,820 KB in pass 2, and with
  `MALLOC_MMAP_THRESHOLD_=131072` 818,904 to 817,140 KB (`sao` 356,348 to
  322,508 KB), so live bytes do not grow. **`-2`**, one round, two runs
  each, outputs `cmp`-equal: `xml` 1.83 to 1.82 s, `dickens` 8.40 to
  8.42 s, `osdb` 6.24 to 6.14 s, `samba` 10.83 to **11.31 s (+4.4%)** in
  both runs; the four summed +1.4%. The slice is a second 8-byte array a
  one-round parse writes and reads once, and its page faults on four
  16 MiB parses are the likely cost, not measured. `baseline_gate check`:
  13 cases, no regression, output unchanged; `tests/golden.rs` passes
  unchanged. | Verdict: **accepted** as work removed by construction,
  bytes identical on twelve Silesia files and 13 gate cases. Encoder
  only: `decode`, `FORMAT_VERSION` and the golden frames are untouched.
  S2-A182's ranked try (1), `osdb`'s mispick, stands unrun; `-2`'s
  `samba` cost is the price of one code path for every round count. |
  **Not measured:** `-4`, whose `Lz` trial runs the same three rounds;
  Canterbury; `.github/scripts/memory-check`'s two inputs (the session's
  token ran out first; `tests/encode_memory.rs`' two bounds pass); any CPU
  but this one; a stage profile after the change.
  `research/progress.jsonl` it403.
- S2-A188 | REJECTED | Charter #2131 candidate 1, the filter chosen on a
  sample of the real model: on a block of 4 MiB or more,
  `cm_path::encode_payload` ranks the shortlist by `codec::screen`, its
  four 256 KiB slices coded through a fresh `CmPath` and scaled to the
  filtered length, and codes only the winner whole. Hypothesis: `-4`'s
  `Method::Cm` search pays one whole coding a shortlisted filter, three
  to seven, and a sample of the real model ranks them as S2-A182's sample
  parse ranks `Method::Lz`'s, so `-4`'s encode CPU falls by about the
  losers' share while ratio moves only by a rare mispick. S1-A1
  falsified histogram and order-1 proxies, not this. | Mechanism:
  `codec::screen` took the sample coder as an argument, so both methods
  shared one screen; its parameters (four slices, 256 KiB, the 4 MiB
  threshold) are S2-A182's, not tuned here. Every candidate the screen
  keeps is coded whole and decodes as before, so a size that moves is a
  candidate whose whole coding is larger than the full search's winner.
  | Measured, release, rustc 1.100.1, Intel Xeon 6975P-C 4 cores.
  **Train**, `baseline_gate measure` on main `59be3a4` then `delta` on
  the try, `--level 4 --len 4194304`: mean **+0.000008** b/B over 11
  cases, all of it `entropy_ladder_h4` +0.000084, the other ten 0.
  (`59be3a4` against main `949af05`, whose one change between them,
  #2181, is byte-identical.) **Sealed**, read once, main `949af05` against
  the try, `--level 4 --len 4194304 --sealed`: `access_log` 0.000000,
  **`gradient_image` +0.000756**, mean +0.000378; the gate's run time
  251.85 s to 171.61 s wall (-31.9%), 407.00 to 220.14 s user (-45.9%).
  **Silesia**, `xml` and `ooffice` at the `bench/corpus.toml` pins
  (SHA-256 checked), `mothergod -4 -c`, one run each, main first on
  `xml` and second on `ooffice`, every output decoded to its input:
  `xml` 119.85 to 84.90 s wall (-29.2%), 183.11 to 99.67 s user, output
  356,244 to **358,849 bytes (+0.73%)**, a `Method::Cm` frame in both,
  the selector `Identity` on main and `Reverse` on the try; `ooffice`
  229.05 to 121.14 s wall (-47.1%), 453.68 to 169.57 s user, output
  1,854,803 bytes in both. | Verdict: **rejected** on the corpus policy's
  accept rule: train rises and sealed regresses, and "no validation
  regression" is binary (S2-R3, S2-R4, S2-R7), whatever the encode time
  bought. The mechanism of failure is resolution: a context-mixing
  coding of 1 MiB is mostly the model's warm-up, where candidates that
  differ only in order or by a small transform code alike, and the
  whole-block gap between them is below what the sample can rank;
  `xml`'s `Identity` and `Reverse` are 0.73% apart whole and ranked the
  other way on the sample. The code is deleted whole; this entry is its
  trace. The wall times bound what a mispick-free variant of the
  candidate could buy on these two files, 29% to 47%; a screen that keeps
  every candidate within a margin of the best sample, the margin set on
  train alone, is the unrun variant S2-A182's ranked try (1) also names.
  | **Not measured:** the other ten Silesia files, Canterbury (no file
  reaches 4 MiB, so byte-identical by construction), any CPU but this
  one, spread beyond one run, which candidate the sealed and train
  mispicks kept. `research/progress.jsonl` it404.
- S2-A189 | ACCEPTED | Charter #2183 step 1, S2-A178's stage table re-read
  at version 25, after #2125's two slices took the token path off the
  dividing coder (S2-A179, S2-A181). Hypothesis, the charter's premise:
  the literal class is now the larger part of `-3`'s Silesia decode and
  alone still takes more than the bar's whole budget, so a token path at
  zero cost still misses the bar. | Mechanism: a measurement, no code.
  `decode_profile` over all 12 Silesia files in two runs of 4 and 8
  files, the stage seconds `task-clock` CPU time added row by row; then
  the same CLI build, unprofiled, `-3 -c` per file, every output decoded
  and compared to its input, the 12 decodes timed as one loop under
  `taskset -c 3`, user plus system, three runs; xz as S2-A178 timed it. |
  Measured, main at `e03edf4`, version 25, rustc 1.100.1, AMD EPYC 9V74
  4 cores, CPU 3, perf 7.0.14, the 12 files at the `bench/corpus.toml`
  pins (SHA-256 checked), 211,938,580 bytes, every decode equal, 7,824
  samples, **7.84 CPU s** (the rows sum to 7.83 by rounding):

  | stage | share | s |
  |---|---|---|
  | literal: `BitMix::walk` | 59.1% | 4.63 |
  | literal: `BinaryDecoder::decode` | 4.3% | 0.34 |
  | token: `Decisions::decode`, `decode_tokens` | 18.9% | 1.48 |
  | token: `BitReader::read`, `decode_offset` | 0.6% | 0.05 |
  | copy: `StreamingSink::copy`, `copy_back`, `after_copy` | 5.6% | 0.44 |
  | libc | 5.4% | 0.42 |
  | kernel | 3.2% | 0.25 |
  | rest | 2.8% | 0.22 |

  The six-expert stages and libm read 0.00 s. Per class: 21,096,786
  literal bytes at **235.6 ns** each (4.97 s); 13,382,120 tokens and
  190,841,794 copied bytes in 1.97 s, 147.2 ns a token with every
  literal's flag in it, 10.3 ns a copied byte. Unprofiled: 7.69, 7.65,
  7.67 CPU s (27.6 MB/s), so `perf` adds about 2%. xz 5.8.3 `-9e -T1`,
  the same 48,456,004 bytes as S2-A178: 1.61, 1.62, 1.61 CPU s (131.6
  MB/s), so the bar on this CPU is **3.22 s** and `-3` reads a share of
  **0.210**. | Verdict: **accepted**, the premise holds. Literals are
  9.95% of the output and **63.4%** of the time, against S2-A178's 42.1%;
  the token stages fell from 42.5% to 19.5% of it. Against this CPU's
  bar the literal class alone takes **1.54x** the budget, and with it at
  zero the rest, 2.87 s, leaves 0.35 s, 16.6 ns a literal byte. The
  published finals pass reads 0.364 on Silesia (`docs/benchmarks/silesia.md`),
  and it is the verdict line (ROADMAP M9); reaching 0.5 from there takes
  27.2% off the decode time, 2.13 s of this table. A token path at zero
  frees 1.53 s and the binary coder at zero 0.34 s, so neither reaches
  the bar, and S2-A181's slot-rate lead ranks after a literal slice. With
  tokens unchanged, literals may cost **134.6 ns** a byte at the
  report's bar, 43% off the class, and the walk is 93% of that class. The
  table does not rank the charter's three literal candidates against each
  other. The two bars differ by xz's rate, 78.859 MB/s in the report
  (xz 5.4.5, EPYC 9V45, wall time from stdin) against 131.6 here, while
  `-3` reads 28.682 MB/s there and 27.6 here: the share moves with the
  runner's xz, and how much of the 1.67x comes from xz's version, the
  CPU, or the timing method is not isolated. | **Not measured:** the
  per-file split; Canterbury; any CPU but this one; xz 5.4.5 on this CPU,
  the one run that would split xz's version from the CPU.
  `research/progress.jsonl` it405. Parse pricing for decode time,
  rejected: S2-R48. Lanes priced as independent segments, accepted:
  S2-A192.
- S2-A190 | ACCEPTED | Charter #2183 step 2, first candidate, fewer mixed
  decisions a byte, priced and wired (`FORMAT_VERSION` 26, ADR-0089).
  Hypothesis: the walk's per-node work beyond two experts and the mixer,
  the APM read and update and the third expert, buys less ratio than
  rung 1's room holds, so cutting it moves the literal class toward
  S2-A189's 134.6 ns a byte at a price inside the room. | Mechanism: a
  session of rate tries (ADR-0070) on `BitMix::walk` itself, each kept on
  two readings stated before the first: `bit_mix_rate` answering
  `falls_past_margin: Some(true)` against the champion's build, and
  ideal-cost train bits (`literal_replay` with `bit_mix::candidate` over
  the 11 cases, summed per case) within **+0.042** b/B of main's 2.368276,
  half of Silesia's room per literal byte (0.105 of 0.21 bits) at train's
  219,956 literal bytes in 550,000. The keeper drops the APM, so the
  mix's squashed probability, clamped, is the coded one, and drops the
  alignment expert with its table; weight sets, rates and coder are
  unchanged. | Measured, main at `9a802ca`, version 25, rustc 1.100.1,
  AMD EPYC 7763 4 cores. Tries, train delta against the champion each was
  applied to, then the rate ratio (walk over the six-expert walk, median
  of 5 rounds, margin 8.0%): it406 no APM, **+0.012902**, 0.0955 to
  **0.0770**, kept; it407 the four low-nibble nodes coded from the
  order-1 slot alone, unmixed, +0.237352 (`interleaved_audio16`
  +1.172557, `entropy_ladder_h8` +0.770123), 0.0770 to 0.0542, reverted
  past the bound; it408 no alignment expert, **+0.024356**, 0.0769 to
  **0.0682**, kept, +0.037258 against main. The keeper on real bitstreams,
  `baseline_gate measure` on main's build and `delta` on the keeper's at
  `-3`: train mean **+0.014967**, from 0.000000 (`entropy_ladder_h8`) to
  +0.098400 (`interleaved_audio16`); sealed mean **+0.012480**,
  `access_log` +0.005280, `gradient_image` +0.019680. Silesia, all 12
  files at the `bench/corpus.toml` pins (SHA-256 checked), `mothergod -3
  -c` per file, every frame decoded and compared byte for byte: main
  52,376,950 bytes, **1.977061** b/B (`xml` 466,533 and `samba`
  4,090,217, S2-A181's to the byte), keeper 52,595,180, **1.985299**,
  +0.008237, from `reymont` +0.05% and `webster` +0.09% to `x-ray` +0.55%
  and `mozilla` +0.90% (+135,612 bytes, 62% of the rise). `baseline_gate
  speed`, three reads each: 9.95, 10.42, 10.60 to 7.97, 8.02, 8.03
  calibration steps a byte. `baseline_gate pair <main's binary>`: `bench
  speed pair: head/base decode time 0.7490, median of 7 pairs, range
  0.7469 to 0.7623, margin 4.0% (PAIR_NOISE_FLOOR): head decode time
  -25.1% on AMD EPYC 7763 64-Core Processor`. | Verdict: **accepted**, on
  ADR-0084's trade and not on the corpus policy's ratio rule, as S2-A179:
  train and sealed both rise, so the ratio rule is not met; the keeper
  spends 0.008237 of Silesia's 0.020 room and holds rung 1 (zstd -19
  1.997), for the pair's line above. The champion of each try was the
  class's best-so-far, the rate-try clause; the keeper is read against
  main. The 4-byte phase carried x86 and image structure (`x86_dense_code`
  +0.128641 ideal at it408, `mozilla`, `x-ray`), not text. Per literal
  byte the train reading, 0.093 bits ideal, came within 1.13x of
  Silesia's 0.083 real (218,230 bytes over S2-A189's 21,096,786 literals,
  a version-25 count, so inferred). it407 failed by its key, not the mixer: the byte
  two back carries a 16-bit sample's high byte, and only the mix reads
  it. | **Not measured:** the Silesia decode time and share, which the
  next finals pass reads; `decode_profile` on either build; Canterbury;
  `-4` (`Method::Cm` unchanged); any CPU but this one; `hostile_decode`,
  whose dearest `Lz` frame is all literals and falls with the walk.
  `research/progress.jsonl` it406 to it408. Top depths unmixed, rejected on
  Silesia: S2-R51.
- S2-R48 | REJECTED | Charter #2183 step 2, second candidate, fewer
  literals reaching the walk: a parse price that knows a literal byte
  decodes slower than a copied one. Hypothesis: a constant surcharge in
  bits on `dp_round`'s literal transition, encoder-only (rule 5, no
  bump), turns enough literals into matches that `-3` decodes past
  `baseline_gate pair`'s margin faster, at a train cost inside
  **+0.0106** b/B of main: half of Silesia's 0.0117 room left after
  S2-A190, scaled by S2-A190's Silesia over train ratio of 0.55. The
  bound was stated after it409's reading and derives from S2-A190's
  figures alone. | Mechanism of the failure: the trade is 6x to 7x
  dearer than S2-A190's. it409 and it412 bought -5.7% decode for
  +0.004 b/B of train a percent, where S2-A190 bought -25.1% for
  +0.0006 a percent. Inside the bound the decode change stays under
  `PAIR_NOISE_FLOOR`'s 4%, so no try meets both readings. The literals
  the parse leaves are, by its own prices, cheaper than any match
  covering them; the surcharge buys short matches and reps whose bits
  exceed the literals' (inferred: the token mix was not counted). The
  iid cases pay most of it (`entropy_ladder_h2` +0.047680 and
  `markov_h8_2_trap` +0.048000 at it409), where any match is spurious;
  `entropy_ladder_h8` stays 0 and `interleaved_audio16` near 0. A token
  surcharge in S2-A189's per-class time ratio (it412) took 13% off
  it409's cost for the same decode cut, so the shape helps but does not
  close the gap. | Measured, main at `71f6a82`, version 26, rustc
  1.100.1, release build, AMD EPYC 7763 4 cores, `baseline_gate measure`
  on main and `delta` on each try at `-3`, then `baseline_gate pair
  <main's binary>`, 7 pairs. Tries, train delta against main, then
  pair's head/base median and range: it409 literal 1.0 bit,
  **+0.024684**, `0.9427, range 0.9167 to 0.9444 ... head decode time
  -5.7%`; it410 literal 0.5, +0.014531, 0.9613, range 0.9355 to 0.9683,
  no reading; it411 literal 0.25, **+0.008000**, 0.9752, range 0.9637
  to 0.9801, no reading; it412 literal 1.0 and 0.7 on every match and
  rep, **+0.021513**, `0.9427, range 0.9410 to 0.9462 ... head decode
  time -5.7%`; it413 literal 0.5 and token 0.35, +0.011375, 0.9613,
  range 0.9539 to 0.9748, no reading. | Verdict: **rejected**, every
  try reverted, no sealed read, code deleted. Condition for a re-run:
  Silesia's own cost of a parse change, which the finals rule keeps out
  of the loop, so its Silesia over train ratio is unknown and S2-A190's
  0.55 belongs to a walk change; or a decode gap under 4% after version
  26's finals pass, which only a reading under the floor could close. |
  **Not measured:** Silesia and Canterbury; the token and literal counts
  of any try; `-2` and `-4`, whose `Method::Lz` parse shares
  `dp_round`; a surcharge that scales with the literal's price rather
  than a constant; any CPU but this one. `research/progress.jsonl` it409
  to it413.
- S2-A191 | ACCEPTED | Charter #2147 step 2, seventh try, from a stage
  reading after S2-A187: the greedy seed takes its matches from
  `find_matches`' record, so the parse runs one match search where it
  ran two. Hypothesis: with the tree walk paid once (S2-A187), the seed's
  hash-chain walk (`MatchFinder::find_best`, up to 128 candidates a
  token plus the lazy probe) is the next largest cost of `-3`'s encode;
  the seed only prices the first round, so reading the rounds' own
  candidates cuts its cost and moves output by the changed first guess
  alone. | Stage reading, main at `b697497` (version 26), release with
  line tables, AMD EPYC 7763 4 cores, `perf record -e cpu-clock -F 499
  -g`, `perf report --no-children --sort sym`, self time, `mothergod -3
  -c`: `xml` `parse_rounds` 38.8%, `relax_match_candidate` 19.2%,
  `suffix_common_len` 15.9%, `insert_and_find` 14.3%, `find_best`
  4.1%; `ooffice` 23.0%, 20.7%, 20.6% (`parse_rounds`), `find_best`
  11.2%, `relax_match_candidate` 10.5%, `BitMix::walk` 4.4%; `dickens`
  `suffix_common_len` 29.9%, `insert_and_find` 26.0%, `find_best`
  14.1%, `parse_rounds` 13.0%, `relax_match_candidate` 10.5%.
  `suffix_common_len` is out of line and serves both finders, so the
  seed's share is `find_best` plus an unattributed part of it. |
  Mechanism: `greedy` holds `parse_greedy`'s decision loop once, over a
  `GreedySource`: the hash chain for `parse_greedy`, whose token stream
  stays pinned unchanged in `tests/parse_digest.rs`, and the match
  record for `parse_rounds`, whose insert is a no-op. `parse_rounds`
  calls `find_matches` before the seed rather than after it. The seed
  now sees the reach's window and `NICE_LEN_OPTIMAL`'s cap where it saw
  `WINDOW` and `MAX_MATCH_LEN`. Zero rounds (`-1`) still runs
  `parse_greedy`. | Measured, main `b697497` against this build, release,
  rustc 1.100.1, AMD EPYC 7763 4 cores. **Train**, `baseline_gate
  measure` then `delta`: mean **+0.000015** b/B at `CASE_LEN` 50,000,
  from `entropy_ladder_h1` and `markov_h8_2_trap` +0.000480 to
  `base64_wrapped` -0.000640; **+0.000323** at `--len 4194304`, from
  `x86_dense_code` +0.007419 and `json_records` +0.005163 to
  `markov_h8_2_trap` -0.002613; `--level 2` **-0.001309**. **Sealed**,
  read once: **-0.000080** at 50,000 (`access_log` -0.000160,
  `gradient_image` 0), +0.000026 at 4 MiB (`access_log` +0.000053).
  The gate's two reach cases, read by `baseline_gate write` on each
  build: `far_reach_repeat` 0.888695 to 0.890909 (+0.002214),
  `wide_reach_repeat` 1.184425 to 1.184553 (+0.000128); nine digests
  move in `bench/baseline.json` and every value holds at its committed
  best. **Silesia**, all twelve files at the `bench/corpus.toml` pins (SHA-256
  checked), `mothergod -3 -c`, alternating per file, every try output
  decoded back to its input by both builds: 52,595,180 bytes to
  **52,572,869**, **1.985299** to **1.984457** b/B (-0.000842), from
  `mr` -10,678 and `x-ray` -5,483 to `mozilla` +1,628 and `reymont`
  +765. Pass 1, champion first: wall summed 238.38 s to **180.78 s**
  (-24.2%), user 384.07 to 285.36 s (-25.7%). Pass 2, try first: wall
  242.18 to **185.85 s** (-23.3%), user 390.04 to 291.94 s (-25.2%).
  Per file wall, pass 1 then pass 2, from `nci` -10.8%, -7.1% and `samba`
  -14.9%, -12.9% to `dickens` -38.1%, -38.8%; faster on 24 of 24 pairs.
  Peak RSS under glibc's default policy up to 33 MB higher (`osdb`
  480,292 to 509,752 KB, `mozilla` 848,856 to 881,888 KB); with
  `MALLOC_MMAP_THRESHOLD_=131072` `osdb` 455,512 to 455,748 KB and
  `mozilla` 817,092 to 816,696 KB, so live bytes do not grow (S2-A186's
  reading of the same shift). **`-2`**, one run each, `xml`, `dickens`,
  `osdb`, `samba`: wall summed 26.87 to **17.86 s**, bytes 10,717,247 to
  **10,584,174** (-1.24%, `dickens` 3,032,704 to 2,944,778), each output
  decoded by main's build. | Verdict: **accepted** as a trade on the
  charter's rule, as S2-A182 and S2-A184 were: train rises by 0.000015
  and 0.000323 at the two lengths and sealed falls at 50,000, while
  Silesia falls by 0.000842 b/B, so rung 1's room grows. Encoder only:
  `decode`, `FORMAT_VERSION` and the golden frames are untouched; the
  optimal parse digest is regenerated. | **Not measured:** Canterbury;
  `-4`, whose `Lz` trial runs the same seed; any CPU but this one;
  `.github/scripts/memory-check`'s two inputs; a stage profile after
  the change. `research/progress.jsonl` it414.
- S2-A192 | ACCEPTED | Charter #2183 step 2, third candidate, lanes
  (candidate (d) of the 2026-11-07 direction on #1922), priced in b/B
  before any rate work. The form priced: each lane an independent
  segment of the block, with its own models, coder streams and window,
  so a lane keeps every context it has today and loses only what
  crosses a segment boundary, model warm-up and matches into a sibling.
  A split of the literal stream instead (literal `i` to lane `i mod N`)
  keeps lockstep only by dropping `prev1`, because a literal's order-1
  key is the byte the neighbouring lane decodes; the segment form is the
  one whose lanes share no chain. Hypothesis: segment lanes at N=2 and
  N=4 cost train at most half of rung 1's remaining Silesia room,
  **0.0061** b/B (zstd -19's 1.996628 less S2-A191's 1.984457, halved
  so the walk's own slices keep the other half). The bound was set
  after the three train readings, from the room alone; it moves which
  count is carried and no reading. | Mechanism: a measurement, no code
  kept. A segment is a `compress` block, so `BLOCK_LEN` cut to the
  segment length prices N lanes of a 4 MiB block, encoder-only; the cut
  pays a frame header a segment where a lane would pay its stream
  lengths. `baseline_gate measure --len 4194304` on main, then `delta`
  on each cut, `-3`, real bitstreams. | Measured, main at `c964a15`,
  version 26, rustc 1.100.1, release, AMD EPYC 9V74 4 cores. Tries,
  train delta against main: it415 N=2 (2 MiB), **+0.001473**, from
  `x86_dense_code` +0.018040 to `interleaved_audio16` -0.015028; it416
  N=4 (1 MiB), **+0.002516**, from `x86_dense_code` +0.047106 to
  `interleaved_audio16` -0.045822; it417 N=8 (512 KiB), **+0.007957**,
  from `x86_dense_code` +0.088908 to `entropy_ladder_h6` -0.074550,
  past the bound. Sealed, read once on the keeper N=4: mean
  **-0.035604**, `access_log` +0.014641, `gradient_image` -0.085848. |
  Verdict: **accepted**, the premise holds: N=2 costs 12% of the room
  by train and N=4 21%; N=8 costs 65%, past the bound. The iid ladder
  and the Markov trap pay a near-constant warm-up a restart
  (`entropy_ladder_h1`, `h2`, `markov_h8_2_trap` about +0.0145 at N=4);
  `x86_dense_code` and `access_log` lose repeats across the cut. Three
  cases fall as segments shrink, `entropy_ladder_h6`,
  `interleaved_audio16` and `gradient_image`: a restart gains on them
  (`entropy_ladder_h6` reads 6.205236 at 4 MiB against
  `bench/baseline.json`'s 6.1576 at 50,000 bytes, an iid source priced
  worse the longer it runs). Whether the models' adaptation or the
  parse's spurious matches in a wider window loses it is not isolated.
  That gain is not lanes' to claim, since a fix inside one segment takes
  it without lanes, so the train and sealed means understate the price
  by it. Train holds no long-range repeats like Silesia's, and S2-A116
  read one 16 MiB cut at +0.44% on `webster`, so Silesia's price a cut
  is expected above train's (inferred, not read). The decode side is
  unread: no lane decoder exists and class (d) has no rate driver, which
  ADR-0070's loop requires before a rate try. | **Not measured:**
  Silesia and Canterbury, held out of the loop; any decode time; `-2`
  and `-4`; a segment form whose lanes match into earlier segments'
  finished bytes; which mechanism the three falling cases show; any CPU
  but this one. `research/progress.jsonl` it415 to it417. Lanes' rate
  driver and its first reading, byte lockstep slower: S2-A193.
- S2-A193 | ACCEPTED | Charter #2183 step 2, third candidate, lanes'
  rate driver, the capability a rate try needs before it runs (ADR-0070;
  S2-A192 left the decode side unread). Hypothesis, read once with the
  driver: N `BitMix` walks decoded in lockstep, each over its own segment
  of the literal stream, walk a literal byte faster than one walk over the
  whole stream, because independent chains overlap in the core where one
  walk is a serial chain. | Mechanism: `bit_mix::Pairing::Lanes` beside
  `Pairing::SixExpert` in `mothergod_bench::bit_mix`'s rate driver. The
  champion is one walk over each train case's literal stream, the
  candidate the same stream cut into N contiguous segments, each coded by
  `BinaryEncoder` from its own fresh model and decoded by its own
  `BinaryDecoder`, one byte a lane a step in lane order. Both go through
  one lockstep loop, the champion as one lane, so the ratio differs by the
  lane count alone. The pairing rides in the record's first line, `verdict`
  reads it from the file, and `falls_past_margin` answers `None` across
  pairings. `bit_mix_rate measure --lanes <n>`, n of 2 or more. | Measured,
  main at `8521674`, version 26, rustc 1.100.1, release, AMD EPYC 7763 4
  cores, 220,458 literal bytes, five rounds each: N=2 ratio **1.1144**,
  spread 2.9%, champion 176.6 to 179.7 and candidate 195.9 to 198.1 ns a
  literal byte; N=4 ratio **1.2508**, spread 3.0%, candidate 218.6 to
  224.8 ns. The six-expert pairing through the shared loop reads 0.0681
  (spread 0.3%) against main's driver at 0.0687 (spread 1.6%) on the same
  runner, inside `RATE_NOISE_FLOOR`, so timing the serial walk as one lane
  moves class (b)'s reading by no measurable amount. | Verdict:
  **accepted** (`kind: "patch"`, null deltas), the capability tests
  passing. The hypothesis is **falsified for byte lockstep** on this CPU:
  two lanes walk a literal byte 11% slower than one, four 25% slower,
  each past the 8% floor. Inferred, not isolated: one byte's walk is
  eight dependent nodes of mixer, coder and slot updates, more
  instructions than Zen 3's reorder window holds, so the core never
  reaches the next lane's byte while the current one stalls; and each lane
  adds its own two 256-by-255 slot tables, 522,240 bytes, against 512 KiB of
  L2 a core, so N lanes multiply the cold misses and the footprint. A
  lane form that can overlap steps every lane's node d before any lane's
  node d+1, which needs a walk that holds N models' state across nodes;
  none exists, and that walk, not byte lockstep, is the next rate try. |
  **Not measured:** node lockstep; any CPU but the EPYC 7763; the
  footprint and window parts of the loss apart; Silesia's literal stream;
  segments sharing one model, which keeps the footprint and loses the
  independence. `research/progress.jsonl` it418. Node lockstep, rejected:
  S2-R49.
- S2-R49 | REJECTED | Charter #2183 step 2, third candidate, lanes in
  node lockstep, the rate try S2-A193 named: every lane's node at depth
  `d` before any lane's at `d + 1`, so the core overlaps chains a node
  apart where byte lockstep set them a whole walk apart. Hypothesis: node
  lockstep walks a literal byte faster than one walk past
  `bit_mix_rate`'s 8% floor at N=2 and N=4, the counts S2-A192 priced
  inside the room. The bits are S2-A192's segment lanes, which the step
  order does not touch (each lane's stream is `encode_stream`'s), so
  every try's train delta is 0 by construction. | Mechanism of the
  failure: the walk is bound by its work a node, not by one chain's
  latency. Node lockstep removes byte lockstep's loss but leaves two
  lanes inside the floor of one walk and four slower; a branch-free bit
  takes two lanes past the floor and four not, so more lanes buy nothing
  and the class cannot approach S2-A189's 43% (inferred: `perf` opens no
  hardware counter on this VM, so the work a node is not counted). The
  find on the way: the driver timed a call a bit the frame does not
  make. `BinaryDecoder::decode` and its helper `threshold` were
  non-generic and not `#[inline]`, so the bench crate's walk called both
  through the GOT at every node, S2-A164's defect on the coder S2-A173
  added; main's `baseline_gate` build, whose decode is the frame's, holds
  neither out of line.
  `#[inline]` on `decode`, `split`, `threshold` and `next_byte` leaves no
  call in either pairing's node loop. The call had flattered lanes:
  through it node lockstep read 0.9102 and 0.9948 against one walk, and
  0.9771 and 1.0244 with `decode` alone inlined. | Measured, main at
  `e35dc83`, version 26, rustc 1.100.1, release, AMD EPYC 7763 4 cores,
  220,458 literal bytes, five rounds, `measure --lanes <n>` on the
  champion's build and `verdict` on the try's. Main's driver reproduces
  S2-A193: byte lockstep **1.1116** at N=2, **1.2251** at N=4. it419,
  the inline patch, on its own build: byte lockstep 1.1078 and 1.2003;
  the serial walk from 176.7 to about 191 ns a literal byte; class (b)'s
  pairing from 0.0687 to **0.0747**, so class (b) readings compare to
  none across the patch; `baseline_gate pair <main's binary>`: `bench
  speed pair: head/base decode time 0.9801, median of 7 pairs, range
  0.9736 to 0.9987, margin 4.0% (PAIR_NOISE_FLOOR): no reading (inside
  the margin) on AMD EPYC 7763 64-Core Processor`. Tries, lanes over one
  walk in the try's build, against the champion each was applied to:
  it420 node lockstep, against it419's byte lockstep, **0.9489** at N=2
  and **1.0288** at N=4, `Some(true)` both; it421 a branch-free bit
  (`decode`'s range and code updates by mask, the walk's two training
  targets by multiply), against it420, **0.8711** at N=2 `Some(true)`
  and **0.9756** at N=4 `Some(false)`, 0.8807 and 0.9798 against it419's
  file; its serial walk read 168 ns against it419's 191, and
  `baseline_gate pair <main's binary>` on its tree: `bench speed pair:
  head/base decode time 0.9711, median of 7 pairs, range 0.9672 to
  0.9775, margin 4.0% (PAIR_NOISE_FLOOR): no reading (inside the margin)
  on AMD EPYC 7763 64-Core Processor`; it422 every lane reading the first
  lane's stretch and squash tables, one copy where four lanes held 136
  KiB against a 32 KiB L1D, against it421, 0.9776 at N=2 and 1.0339 at
  N=4, `Some(false)` both. | Verdict: **rejected**, every lane change
  deleted; the inline patch stays as the driver's capability. The rate
  rule kept it420 at both counts and it421 at N=2 against the class's
  champion, byte lockstep. The keeper is rejected all the same, because a
  lane form replaces the frame's one walk and is judged against it:
  it420 reads inside the floor of one walk at N=2 and slower at N=4, and
  it421's one reading past the floor, N=2, rests on a coder change whose
  frame decode reads no reading, which leaves a bit-identical cut on
  decode code out of the tree. At N=2 the best form buys about 12% of the
  walk for S2-A192's 12% of rung 1's room, where the bar needs 43% of
  the class. Inlining the coder slowed the driver's serial walk about 8%,
  and the frame inlines it too; whether the frame's walk decodes faster
  with the coder out of line is unread. Condition for a re-run: a walk
  with less work a node, or a core wider than Zen 3's. | **Not
  measured:** any CPU but the EPYC 7763; instruction or miss counts; any
  count but 2 and 4; Silesia's literal stream; it421's coder change on a
  literal-heavy frame decode apart from the gate cases.
  `research/progress.jsonl` it419 to it422.
- S2-A194 | ACCEPTED | Charter #2147 step 2, eighth and ninth tries, the
  first on Canterbury, whose encode share is the one M9 encode reading
  short of the bar (0.400 in the 2026-12-18 pass, Silesia's 0.743). The
  binary tree's depth cap, `MAX_TREE_DEPTH_OPTIMAL`, falls from 640 to
  40. Hypothesis, stated before any try: `kennedy.xls` holds most of
  Canterbury's encode time because its `Identity` and `Reverse` trials
  walk to the cap where its filtered trials do not, and a cap at
  liblzma's binary-tree default, `16 + nice_len / 2` (80 at our
  `NICE_LEN_OPTIMAL` of 128), moves train by nothing measurable, since
  S2-R10 found the cap at 5,000 moved no train case. | Stage reading, main at
  `25f23cc`, release, AMD EPYC 9V74 4 cores, a temporary `eprintln!` in
  `codec::trial_body` and in `find_matches`, deleted after the run.
  `kennedy.xls` (1,029,744 bytes, under `lz::WINDOW`, so no screen and no
  reach trial) runs five full trials on two workers, 4.07 s of thread
  time for 2.24 s wall: `Identity` 1.36 s and `Reverse` 1.20 s, the
  losers by 2.5x in bytes, against 0.47 to 0.56 s for `Delta(13)`,
  `ReverseDelta(13)` and `Transpose(56)`. Mean walk depth a position:
  `Identity` **274.8**, 6.9% of positions at the cap; `Reverse` 235.3;
  the delta filters 20.4 and 24.0; `lcet10.txt` 11.0 to 14.8; `ptt5`
  20.0 to 39.7. `perf record -e cpu-clock` over the whole encode:
  `insert_and_find` 41.6%, `parse_rounds` 24.9%, `suffix_common_len`
  23.8%. | Mechanism: one constant. A walk cut at the cap unlinks the
  bucket's deeper nodes (`BinaryTreeMatchFinder`'s docs), so a deep
  bucket of near-equal records costs 40 compares a position where it
  cost up to 640, and a match those deeper nodes held is lost. `-2`,
  `-3` and `-4`'s `Lz` trial share `find_matches`. | Measured, main
  `25f23cc` (version 26) against each try, release, rustc 1.100.1, AMD
  EPYC 9V74 4 cores. Tries, train delta against main by `baseline_gate
  measure` then `delta` at `-3`: it423 depth 80, **+0.000000** at
  `CASE_LEN` 50,000 and **+0.000010** at `--len 1048576`
  (`base64_wrapped` +0.000114, the rest 0); Canterbury, the 11 files at
  the `bench/corpus.toml` pin (SHA-256 checked), `mothergod -3 -c` per
  file, alternating, summed wall 3.67 and 3.77 s to **2.77 and 2.77 s**,
  kept. it424 depth 40, the keep rule stated before it ran (train within
  +0.0005 of main at both lengths, Canterbury time past the passes'
  spread): +0.000000 at 50,000 and **+0.000031** at 1 MiB
  (`base64_wrapped` +0.000312, `entropy_ladder_h1` +0.000030,
  `sqlite_like_records` -0.000007); Canterbury 2.78 and 2.76 s to **2.49
  and 2.50 s**, kept. The loop ended there: the bar on this runner was
  met and a deeper cut trades Silesia bytes the loop cannot read. **The
  keeper**, depth 40: **sealed**, read once, mean **-0.005680** at
  50,000 (`access_log` -0.011360, `gradient_image` 0) and **+0.001198**
  at 1 MiB (`access_log` +0.002395, `gradient_image` 0); the gate's reach
  cases `far_reach_repeat` 0.890909 to 0.890843 and `wide_reach_repeat`
  1.184553 to 1.184524, two digests regenerated, every value held at its
  committed best. **Canterbury**: 475,499 bytes (**1.353356** b/B, the
  report's figure) to 475,468 (**1.353267**), `kennedy.xls` -53, `ptt5`
  -20, `sum` +36, `lcet10.txt` +8; two more alternating passes 3.66 and
  3.59 s to **2.49 and 2.49 s** against `xz -9e -T1` (5.8.3) at 1.40 and
  1.42 s, a share on this runner from 0.39 to **0.57**. **Silesia**, all
  12 files at the pins (SHA-256 checked), `-3 -c`, alternating per file,
  every output decoded and compared: 52,572,869 bytes (**1.984457**,
  S2-A191's) to 52,597,154 (**1.985373**, +0.000916), from `mozilla`
  +10,706, `webster` +7,752 and `nci` +3,781 to `sao` -22; zstd -19's
  1.996628 still above. Encode wall, main first: 151.28 to **137.38 s**
  (-9.2%); try first: 145.51 to **132.20 s** (-9.1%); `samba` -33.8%
  and -32.7%, `mozilla` -15.1% and -15.7%, the other ten inside about
  +-7%. Decode time summed 6.33 to 6.28 s and 6.22 to 6.22 s, `-d` per
  file. **`kennedy.xls` alone**, `-3 -c`, four alternating passes, second
  session, same CPU and rustc: 2.26, 2.30, 2.51, 4.51 s to **1.14, 1.16,
  1.25, 1.18 s**, 29,639 to 29,586 bytes. **`-2`**, same session, both
  corpora, one pass, main first per file, every output decoded and
  compared: Silesia 58,153,165 bytes (**2.195095**) to 58,177,263
  (**2.196005**, +0.000910, +0.04%), from `nci` +17,445, `webster`
  +2,618 and `mozilla` +1,377, four files unchanged; encode wall summed
  50.89 to 45.84 s, `samba` 7.46 to 4.08 s, the rest inside about +-12%.
  Canterbury 494,910 (1.408603) to 495,062 (1.409036), `ptt5` +138,
  `sum` +31, `kennedy.xls` -21; wall 0.94 to 0.91 s. | Verdict: **accepted** on ADR-0084's trade, rate at rung 1, as
  S2-A190 was, and not on the corpus policy's ratio rule: the sealed
  mean rises by 0.001198 at 1 MiB, the length this change acts at, while
  it falls at 50,000. The keeper spends 0.000916 of Silesia's 0.0122 room
  left by S2-A191 and gains 0.000089 on Canterbury. The guard
  `binary_tree_near_duplicate_blocks_benefit_from_prefix_reuse` ran at
  the cap: at 40 it compares 8.3e6 bytes with prefix reuse and 4.1e7
  without, both under its 1e8 budget, so the budget moves to 1.6e7 to
  keep telling them apart. Encoder only: `decode`, `FORMAT_VERSION` and
  the golden frames are untouched. | **Not measured:** the published
  share, which the next finals pass reads on its own runner and xz
  (5.4.5 there, 5.8.3 here); `-4`'s bytes and time; `-2`'s time past one
  pass; any CPU
  but this one; depths between 40 and 80 or under 40; whether the depth
  or the unlinking a cut walk does costs `mozilla` its bytes.
  `research/progress.jsonl` it423, it424.
- S2-R50 | REJECTED | Charter #2183's token rider, S2-A181's lead: the
  token decisions' slot rate, the literal walk's, was never tuned for
  tokens. Hypothesis: a token slot that stops counting at 30, so it
  moves at least `1 / 31.5` of the way a decision, near LZMA's fixed
  `1 / 32` for the same decisions, codes the token stream smaller with
  no change to a decision's decode work. That adds to rung 1's room,
  which the next literal cut spends. The rule was stated before the
  first reading: kept only if train falls at both 50,000 bytes and 4 MiB,
  because `--len 4194304` is the longer of the gate's two lengths, a
  stand-in for a block with more stationary tail than 50,000 bytes.
  A block is 16 MiB (`BLOCK_LEN`, `src/lib.rs`); inferred, not read:
  16 MiB only lengthens that tail, so the verdict stands there too. |
  Mechanism of the failure, a conjecture throughout: no run counted the
  token mix or a rate per length. The train sources would be stationary
  over a block, so a floor of `1 / 31.5` buys early tracking and then
  pays noise on every later decision. At 50,000 bytes the early part
  would dominate and the floor win: `x86_dense_code` -0.024320, the iid
  `entropy_ladder_h1` -0.012960 and `markov_h8_2_trap` -0.011040, whose
  sparse spurious matches would arrive at a changing rate while the
  window fills. The conjecture does not explain the rises at 50,000
  bytes, `interleaved_audio16` +0.016000 and `entropy_ladder_h6`
  +0.015360. At 4 MiB the tail would dominate, and ten cases rise. The
  scratch code made `Slots`' limit a const parameter, 1023 for
  `BitMix` and 30 for `model::Decisions`, and touched no decode
  instruction. | Measured, main at `84d9b30`, version 26, rustc
  1.100.1, release, AMD EPYC 7763 4 cores, `-3`, real bitstreams,
  `baseline_gate measure` on main's build, then `delta` on the try's.
  it425 train at `CASE_LEN` 50,000: **-0.003055**, from `x86_dense_code`
  -0.024320 to `interleaved_audio16` +0.016000 and `entropy_ladder_h6`
  +0.015360. Train at `--len 4194304`: **+0.007737**, from
  `entropy_ladder_h6` +0.013630 and `interleaved_audio16` +0.014252
  to `base64_wrapped` +0.001900, `entropy_ladder_h8` 0. | Verdict:
  **rejected** by the rule stated first, no sealed read, code deleted.
  The two lengths want opposite rates, so no one fixed limit is shown to
  win both. A limit between 30 and 1023, or two rates mixed, is a new
  candidate, and the second adds decode work a decision. Condition for a
  re-run: a token limit read at both lengths, or a corpus whose 4 MiB
  token statistics drift, which train lacks. | **Not measured:** sealed;
  Silesia and Canterbury; limits other than 30; `-2` and `-4`, whose
  `Method::Lz` frames share `Decisions`; decode time, unchanged by
  construction. `research/progress.jsonl` it425.
- S2-R51 | REJECTED | Charter #2183 step 2, first candidate continued
  past S2-A190: fewer mixed decisions a byte, by coding the walk's top
  depths unmixed. Hypothesis: a slot read straight into the coder costs a
  node less than the mix's chain, so unmixed top nodes walk a literal byte
  past `bit_mix_rate`'s 8% margin faster at a train cost inside
  **+0.0226** b/B of main: half of rung 1's remaining Silesia room
  (zstd -19's 1.996628 less S2-A194's 1.985373), 0.0565 bits a literal
  byte over S2-A189's version-25 count of 21,096,786, at the rate
  driver's 220,458 train literal bytes in 550,000 (0.02266, applied
  rounded down). Both readings and the bound were stated before the first
  try. | Stage readings first, main's walk with one part deleted, rate
  only, no bits: mixer training gone 0.0736 to 0.0676 (-8.2%), slot
  updates gone 0.0651 (-11.5%), the two-back expert's read and update
  gone 0.0610 (-17.1%), every node one order-1 slot unmixed 0.0333
  (-55%). No single part of the mix holds the time; the mix's chain as a
  whole does, so the tries cut whole nodes out of it. | Mechanism of the
  failure: the top nodes split a byte into its classes, and the previous
  byte's low bits name the class in text and code. A direct key
  short of the whole previous byte drops them, which the train cases
  barely carry and Silesia does: the keeper's Silesia rise is 1.08 times
  its train real-bitstream rise, against S2-A190's 0.55. Train's ideal
  bound held while Silesia's own half-room did not. The keeper spends 76%
  of the remaining room for 8.5% of Silesia's decode CPU; by `pair`,
  14.2% for 0.008587 of Silesia against S2-A190's 25.1% for 0.008237,
  about half the decode a unit of room bought. It leaves 0.002668 b/B for
  the cuts the bar still needs. | Measured, main at `333ca9c`, version 26, rustc
  1.100.1, release, AMD EPYC 7763 4 cores, ideal-cost train bits by
  `literal_replay` with `bit_mix::candidate` over the 11 cases, main
  2.409751; rate by `bit_mix_rate measure` on the champion's build and
  `verdict` on the try's, main 0.0736. Tries, train delta against the
  champion each was applied to: it426 a squash table at a 1/32 stretch
  step, 576 entries for 4,608, **+0.000071**, ratio 0.0731,
  `Some(false)`, reverted: the tables' footprint is not what a node waits
  on; it427 the four high-nibble nodes from the order-1 slot unmixed,
  **+0.082865** (`interleaved_audio16` +0.490733, `entropy_ladder_h8`
  +0.216067), ratio 0.0593, reverted past the bound; it428 the same
  nodes from one slot keyed by both previous bytes' high nibbles,
  **+0.036629** (`sqlite_like_records` +0.118017, `entropy_ladder_h8`
  +0.212528, `interleaved_audio16` +0.033910), ratio 0.0603, reverted;
  it429 that slot on the three top depths, **+0.019463**, ratio 0.0653,
  `Some(true)`, kept; it430 the key at the previous byte's high 3 bits
  and the two-back byte's high 4, 128 keys, **-0.004729**
  (`entropy_ladder_h8` -0.051041), kept, +0.014734 against main; it431 64
  keys, +0.001979, reverted; it432 it430's key on four depths, +0.014094,
  +0.028828 against main, reverted past the bound, rate unread. **The
  keeper**, it429 and it430 with the direct slots in a 3.5 KiB table of
  their own and five weight-set depths, wired as version 27 to read it:
  ideal train unchanged at +0.014734; rate 0.0601 against main's 0.0736
  (-18.3%) where the scratch build, its direct slots at the order-1
  table's 255-slot stride, read 0.0653; `baseline_gate measure` on
  main's build then `delta`, `-3`: train **+0.007927**, from
  `interleaved_audio16` +0.051360 and `sqlite_like_records` +0.049440 to
  `entropy_ladder_h6` -0.027680; sealed, read once, **+0.018720**,
  `access_log` 0, `gradient_image` +0.037440; `baseline_gate speed`
  5.56, 5.54, 5.54 to 4.74, 4.75, 4.75; `baseline_gate pair <main's
  binary>`: `bench speed pair: head/base decode time 0.8580, median of 7
  pairs, range 0.8452 to 0.9228, margin 9.2% (this run's spread): head
  decode time -14.2% on AMD EPYC 7763 64-Core Processor`. **Silesia**,
  all 12 files at the `bench/corpus.toml` pins (SHA-256 checked), `-3
  -c` per file, every frame decoded by its own build and compared:
  52,597,154 bytes (**1.985373**, S2-A194's to the byte) to 52,824,646
  (**1.993960**, +0.008587), from `mozilla` +89,471 and `webster`
  +46,594 to `x-ray` -4,422; decode CPU, user plus system, one run, 7.29
  to 6.67 s. | Verdict: **rejected** on charter step 3's Silesia reading,
  every try reverted, the wiring and the scratch driver deleted. Rung 1
  holds at 1.993960, so the trade is the reason, not the floor. Condition for a
  re-run: a direct key that keeps the previous byte whole at the top
  depths with less than 256 keys' learning, or a corpus policy whose train
  carries text. Also learned: a direct slot's address shape moved its
  rate from 0.0653 to 0.0601, so the next walk cut prices its table's
  layout, not only its work. | **Not measured:** Canterbury; `-2` and `-4`;
  decode time on Silesia past one run; any CPU but this one; the share on
  the published runner; the per-file split of decode time.
  `research/progress.jsonl` it426 to it432.
- S2-A195 | ACCEPTED | Issue #2176's reading, `-4` across #2175 to #2200,
  which S2-A184 left unmeasured: `Level::Extreme`'s `Method::Lz` trial
  takes the same `search` as `-3`, so #2175's one-reach rule and the
  five encoder commits after it reach `-4` too. Hypothesis: `-4`'s output
  does not move, because its kept frame is `Method::Cm`, and its encode
  time falls with the Lz trial's. | Mechanism: none changed; a reading.
  `compress_block` trials `Method::Cm` beside `Method::Lz` at `-4` and keeps
  the smaller, and on the three Silesia files read the kept frame is
  `Method::Cm` (method byte 2), so the Lz body, the only thing #2175 to
  #2200 touch, is dropped and only its trial time shows. Train's frame
  methods were not read. | Measured, main `a64e7e6` (version 25) against
  main `3040141` (version 26), release, rustc 1.100.1, Intel Xeon 6975P-C
  4 cores. **Train**, `baseline_gate measure` then `delta --level 4 --len
  4194304`: all 11 cases 0.000000 b/B to six digits, mean **-0.000000**,
  `x86_dense_code` 1.805895 on both (+180 bytes at `-3`, S2-A184). **Sealed**
  not read, no codec change. **Silesia**, three files at the
  `bench/corpus.toml` pins (SHA-256 checked), `mothergod -4 -c`, champion
  first in pass 1, main first in pass 2. Bytes, equal in every run:
  `xml` 356,244, `sao` 3,827,269, `mr` 2,163,130; each pair differs in
  exactly five bytes, the version byte and the last four, the frame's check
  value, and main's `xml` frame decodes to its input. Wall, champion to
  main: `xml` 130.6 to 122.2 s (-6.5%) and 128.2 to 120.2 s (-6.2%); `sao`
  296.9 to 260.2 s (-12.3%) and 313.4 to 276.7 s (-11.7%); `mr`, pass 2
  only, 378.8 to 355.0 s (-6.3%). | Verdict: **accepted**, the null held:
  `-4` pays none of #2175's growth on these inputs and encodes 6% to 12%
  faster. The changelog carries the line #2175 to #2200 left out. The
  per-PR split #2176 offered for a regression is not owed. | **Not
  measured:** the nine other Silesia files (`-4` runs about 0.023 MB/s, a
  full pass about 2.5 hours a binary); `mr` in both orders; decode of
  `sao` and `mr`; Canterbury; an input whose repeats sit 1 to 2 MiB back
  at `-4` (the train cases hold none the Cm frame loses on); any CPU but
  this one. `research/progress.jsonl` it433.
- S2-R52 | REJECTED | Charter #2183 step 4 (the 2026-12-18 direction),
  class (a) with LZMA's matched-literal mode: S2-R44's coder with the
  byte at rep0, read against version 26's walk and xz 5.8.3. Hypothesis:
  the mode, which S2-R44 lacked, brings an LZMA-class literal coder inside
  rung 1's room and inside the time a literal byte may cost at the bar, so
  a wiring slice for it is M9's decode route. Both bounds were stated
  before the first try: price at or under **+0.0455** b/B on train, and
  rate at or under step 1's allowance. The bound is the direction's
  0.0113 b/B of Silesia's room at 84d9b30, per literal byte
  (0.0113 x 211,938,580 / 21,096,786, S2-A189's literal count) 0.1135
  bits, times train's 220,458 literal bytes in 550,000, as S2-A190 scaled
  it. | Step 1, the stage table at version 26, `decode_profile` over all
  12 Silesia files in two runs of 5 and 7 files, rows summed: **5.61 CPU
  s** (the runs' totals, 3.08 and 2.53; the rows sum to 5.63 by rounding)
  over 211,938,580 bytes, every decode equal. The literal walk 2.99 s
  (53.3%; `BinaryDecoder::decode` inlines into it at version 26 and
  reads 0.0%), the token stages 1.33 s, copy 0.36 s, libc, kernel and
  rest 0.95 s, so the stages outside the literal class take 2.62 s. Per
  class: 21,155,513 literal bytes at **141.3 ns**; 13,388,324 tokens and
  190,783,067 copied bytes in 1.69 s. xz 5.8.3 `-9e -T1` over the same
  48,456,004 bytes, `taskset -c 3`, user plus system: 1.63, 1.57, 1.58
  CPU s, so the bar on this CPU is **3.16 s** and the share reads **0.28**
  (the published pass reads 0.286; `perf` adds about 2% to the 5.61, so
  the unprofiled share is inferred near 0.29). The allowance: (3.16 -
  2.62) / 21,155,513 = **25.5 ns** a literal byte, 3.2 ns a node. Step 2,
  the capability: a replay that hands the pricer the byte at rep0, the
  byte a copy at the latest copy's distance writes next (0 where that
  reaches before the output), from a mirror of `lz::RepCache`'s
  three-slot rule, which `RepCache` being crate-private forced. A test
  rebuilt every train case from the tracked distances and failed when the
  promote was dropped. Deleted with this verdict. Step 3, the pricer: a
  scratch walk of LZMA's literal coder, 11-bit probabilities clamped to
  [31, 2017], a shift step or S2-R44's count step, the key from
  `prev1 >> (8 - lc)`, `position mod 2^lp` and optionally the byte two
  back's high bits, the matched mode on no literal, on a literal after a
  copy, or on every literal; one decode-form `walk` serves the pricer and
  the timer, and its prices were re-read to six digits after the rewrite.
  | Measured, main at `da38631`, version 26, rustc 1.100.1, release, AMD
  EPYC 9V45 4 cores, train mean ideal bits against main's `BitMix` walk
  through the same replay, then each try's delta against the class's
  best-so-far. it434 the entry point, lc 3, lp 2, shift 5, no mode,
  **+0.165403** (+0.4126 bits a literal byte pooled, S2-R44's +0.407
  against version 22), kept; it435 the mode after a copy only +0.167942,
  worse than the entry by +0.002539; it436 the mode on every literal
  **+0.141339** (-0.024064), kept. Then 28 key and rate tries, it437 to
  it464: shift 4 and 6, lc 0 to 8, lp 0 to 3, the byte two back's high 1
  to 3 bits, a count rate capped at 30, 60 and 300. The best, **it460**:
  lc 0, lp 1, the byte two back's high bit, the count step capped at 60,
  the mode on every literal, **+0.099984**, 2.2 times the bound. Its cases:
  `interleaved_audio16` +0.518991, `markov_h8_2_trap` +0.306037,
  `x86_dense_code` +0.156560, `sqlite_like_records` -0.012593,
  `json_records` -0.002517. The best at a fixed step, it454, +0.101910.
  Silesia, read once and not as a selector, all 12 files at the
  `bench/corpus.toml` pins, ideal cost over each file's one optimal parse
  (23,584,954 literals where `-3`'s frames hold about 21.16 million), the
  keys of it436 and it460, both fixed by train: **+0.015696** b/B for
  it436's key (1.39 times the room), +0.027232 for it460's, `mozilla`
  -0.0234 and -0.0092, `x-ray` +0.1263 and +0.1076. Rate, the scratch
  decode through `BinaryDecoder`, 220,458 train literals, best of 5 a
  stream, three rounds: the plain walk hand-tightened (lc 3, lp 0, u16
  probabilities, no clamp) **34.5 ns** a literal; the same loop with the
  mode at it438's key 69 to 70 ns; main's walk 127 to 133 ns beside
  them. | Mechanism of the failure, two legs, each enough. The rate: a
  class (a) literal is eight loads that each wait on the previous bit
  through the coder's compare, 4.3 ns a node at the floor, where the
  allowance is 3.2; the mode adds the match-bit select to that chain
  (69 ns, inferred from the loop, no instruction count read). At the
  floor, the other stages unchanged, `-3` decodes in 2.62 + 21,155,513 x
  34.5 ns = 3.35 s and the share reads 0.47, short of 0.5 with the price
  at zero (inferred arithmetic). The price: one slot a node cannot choose
  among orders per byte, which S2-R44 found and the mode only partly
  repays: the mode on every literal returns 0.024 of train's 0.165, the
  second key 0.019 more, and what stays is the audio, the Markov trap and
  the x86 cases that the mix's two experts read (S2-A190). On Silesia the
  overshoot is 1.39 times at it436's key, worst on `x-ray` +0.1263 and
  `mr` +0.0573 b/B. Conjectures throughout, none
  isolated: why the mode helps only on every literal, why lc 0 beats
  larger keys at 50,000 bytes. | Verdict: **rejected**, on both of the
  direction's legs stated first. Price: it460's +0.099984 against the
  bound +0.0455 on train, it436's key at 1.39 times the room on Silesia
  read directly; train overstated the overshoot, the class still misses.
  Rate: the floor 34.5 ns against the allowance 25.5 ns, before the mode.
  No sealed read, nothing wired, scratch pricer, replay and driver
  deleted. Condition for a re-run: a decode chain shorter than eight
  dependent nodes a literal byte, or a bar that moves the allowance past
  35 ns, which is the operator's. The charter's last clause fires: with
  S2-R44, S2-R48, S2-R49, S2-R50, S2-R51 and this entry as the evidence,
  the bar goes to the operator under a superseding ADR. | **Not
  measured:** Canterbury; the real frame's bytes for any class (a) key;
  class (a) in an instruction count or on `-3`'s whole decode; a tuned
  matched-mode walk, whose floor may sit under 69 ns; any CPU but this
  one; sealed. `research/progress.jsonl` it434 to it467.
- S2-A196 | ACCEPTED | Issue #1184 finish line step 1, second CPU model: is
  an instruction count (`Ir`) of `mothergod::decompress` over
  `baseline::cases()` the same on two models, so a speed gate could
  compare it where seconds span 33.6% on one? Hypothesis: yes, to a few
  parts per million, once the libc `memcpy` variant is the same. |
  Mechanism: none changed; a reading. | Measured, source tree of main
  `0d19d5f` (version 26), rustc 1.100.1, valgrind 3.26.0, release with
  `CARGO_PROFILE_RELEASE_DEBUG=line-tables-only`, `baseline_gate
  decode-seconds` under `callgrind --cache-sim=yes
  --toggle-collect='mothergod::decompress'`, the issue thread's
  2026-12-19 repro, on AMD EPYC 7763 64-Core (4 cores) and AMD EPYC 9V74
  80-Core, the 9V74 read twice: the thread's first session and this
  entry's re-read. Self `Ir` summed per `ob=` of the callgrind file,
  skipping each `calls=` line's cost line, so no row's object is guessed.
  Codec `Ir`: 1,436,440,730 on the 7763 and 1,436,440,730 on the 9V74
  re-read, by default dispatch and with
  `GLIBC_TUNABLES=glibc.cpu.hwcaps=-AVX2_Usable,-ERMS,-FSRM,-AVX512F_Usable`,
  four runs and no instruction apart. Libc `Ir`: 28,623,156 and
  28,631,007 by default, 5,296,030 and 5,298,227 pinned. Total `Ir`:
  four default readings (1,465,063,769 to 1,465,071,737) span 7,968
  (5.4e-6), of which 7,505 is the thread's own 9V74 pair; three pinned
  readings (1,441,736,760 to 1,441,738,957) span 2,197 (1.5e-6). The total's
  variation is libc's alone; the codec's is zero. | The thread's first
  9V74 reading, codec 1,432,780,574 and libc 32,290,700 by default, is not
  reproduced: the re-read on the same model, commit and valgrind has codec
  3,660,156 higher (0.255%) and libc about 3.66M lower, in both
  configurations, with the total 463 apart by default and 1,637 pinned. The
  thread's recipe, the sum of
  `callgrind_annotate` rows whose object is not `libc.so.6`, `libm.so.6`
  or `ld-linux` with an untagged row counted as codec (171 of 216 rows,
  819.9M `Ir`), gives 1,436,443,175 on the re-read, 2,445 from the file's
  sum, so the annotate parse is not the cause and neither is the model.
  Mechanism of the first reading's 3.66M, not isolated: its file was not
  kept, so the cause is a different parse of its output, a different
  environment, or a real difference that the re-read does not show; the
  re-read on the same model says it is not the model. | Verdict:
  **accepted**: codec `Ir` of `decompress` over the 11 cases is equal across
  the two models to the instruction, and the total to 5e-6 by default (one
  model's own run-to-run spread) and 1.5e-6 pinned, three orders under a
  gate margin of a few percent. The finish line's registered figure,
  1,432,780,574, is superseded by the re-read's 1,436,440,730, which both
  models give; the first reading stands unexplained. Step 2 (the gate
  swap) waits on one choice: compare the per-object codec sum, which has
  zero noise and needs a parse of the callgrind file, or the total under
  the pinned tunables, which needs no parse and carries 1.5e-6. |
  **Not measured:** the cause of the first reading's 3.66M; the three Xeon
  models and the EPYC 9V45; `Ir` at another libc version; D1 misses (the
  simulated LL is built from the host's cache, so they are not comparable
  without `--I1`, `--D1` and `--LL` pins); a gate built on `Ir`; encode.
  `research/progress.jsonl` it468.
- S2-A197 | ACCEPTED | Issue #2137, S2-A177's "Not measured" trimmed
  flush, encoder-only (no `FORMAT_VERSION` bump, `decode` unchanged).
  Hypothesis: `BinaryEncoder::finish` writing the shortest tail whose
  zero-padded value lies in the final interval, and dropping trailing zero
  bytes, returns about three bytes a coded stream, so about six a `Lz`
  frame (the token stream moved to a `BinaryEncoder` at version 25,
  ADR-0088, after the issue was written), and costs no bit. | Mechanism:
  after `encode`, `range >= 2^24`, so `[low, low + range)` holds a
  multiple of `2^24`, and a multiple of `2^32` when the interval spans one.
  Either leaves the low word's trailing bytes zero, which `BinaryDecoder`
  supplies past the end of its stream, so five `shift_low`s write them and
  the stream drops them. A coder that coded no bit flushes to an empty
  stream, which made `encode_tokens_with`'s "no literal, no literal stream"
  branch redundant; it is deleted with identical output. The spec now
  states the padding for the token stream too, and that a frame with
  literals may have an empty literal stream, because the encoder's normal
  output now depends on a decoder that pads. | Measured, main at `7a739b9`
  against this build, release, AMD EPYC 9V74, rustc 1.100.1, `baseline_gate
  delta` over `bench/`'s 11 train cases at `CASE_LEN` 50,000, level 3:
  train mean **-0.000960** b/B, every case -0.000960 to -0.001280 except
  `entropy_ladder_h8` (Stored) 0; the 2 sealed cases, read once: sealed
  mean **-0.001040**, `access_log` -0.001120, `gradient_image` -0.000960.
  Real file, `-3`, the repository's `LICENSE` (1074 bytes): 681 to 675
  (-0.88%); `-4` stays 573, its `Cm` frame having its own coder. Golden
  pairs, 14 at version 26: 11 shrink by 6 or 7 bytes, the two `extreme`
  `Cm` pairs and the Stored pair are unchanged. A 4,000-stream test over
  0 to 63 coded bits saves 3.2 bytes a stream on average against the full
  flush. A codec test's `abcdefgh` x50 fixture picked `Base64` over
  `Identity` once sizes moved, since it is valid base64; its input is now
  `abcdefg` and a space x50, the test's subject (the writer's error)
  unchanged. |
  **Not measured:** Canterbury and Silesia, per file (the next finals pass
  reads both; a frame has two streams, so a file's saving is a constant
  six bytes at most, under 0.01% of any Silesia file); encode time (one
  extra round-up before the same five shifts). `research/progress.jsonl`
  it469.
- S2-A198 | ACCEPTED | Issue #2177, the half S2-A185 left: a 180-byte
  `roundtrip` execution under the fuzz build, through `dp_round`'s
  `BinaryTreeMatchFinder`. Hypothesis: that finder's `head` is the same
  512 KiB `u32::MAX` fill S2-A185 removed from `MatchFinder`, and the
  zeroed `ChainLink` removes it here with every output byte unchanged and
  no encode loss at `-3`. | Mechanism: `head` becomes `Vec<ChainLink>`,
  position plus one, so `vec![None; n]` allocates through `alloc_zeroed`.
  `links` stays `[u32; 2]` with `NO_POSITION`: it is sized by the input,
  so its fill never was the constant, and the tree walk gains no `- 1`.
  The cost moves to one decode and one encode of `head[h]` per
  `insert_and_find`, once a position, outside the walk. The issue's
  candidate applied the link to `left` and `right` too; that is the part
  its hot-path warning priced and the part this does not need. |
  Measured, main `6bf101a` (version 26) against this build, AMD EPYC
  7763 4 logical cores runner (not the issue's 9V74). Fuzz build
  (`cargo fuzz build roundtrip`, cargo-fuzz 0.13.2, rustc 1.103.0-nightly
  2026-12-18, ASan defaults), 180 bytes of English text, `-runs=200` per
  process, three interleaved rounds, per execution: main 26.2 to 26.8
  ms, this build **15.2 to 15.4 ms**. Release (rustc 1.100.1),
  `compress` then `decompress`, minimum of 200 calls, three rounds per
  build: main 1214 to 1220 us, this build 1207 to 1221 us, inside each
  other's spread. `mothergod -3` on Silesia's `xml` (5,345,280 bytes) and
  `dickens` (10,192,446), five interleaved rounds, wall: `xml` 3.58 to
  3.63 s against 3.58 to 3.62 s; `dickens` 8.05 to 8.71 s against 8.28 to
  8.58 s, the main runs' own spread wider than the difference; output
  bytes equal by `cmp` (468,125 and 2,883,229), peak RSS equal.
  `baseline_gate check`: 13 cases, output unchanged. | Verdict:
  **accepted**; encoder internals only, bit-identical output, `decode`
  and `tests/golden.rs` untouched, so ratio deltas are 0 by
  construction. The alternative the issue named, sizing `head` to the
  input, was not priced: it changes which candidates a short input
  sees, so it is not bit-identical and would owe a ratio reading, and
  this try already meets the no-loss bar without one. | Not finished:
  the execution is **12.6x** release (main 21.7x), still past #1862's
  10x, so #2177's done-when is not met. The remainder is not the tree
  finder's `head`; the runner's `perf_event_paranoid` of 4 refused
  `perf record`, so it is unattributed, and the next step is a profile of
  this build on a runner that allows one. **Not measured:** the other ten
  Silesia files, `-1`, `-2` and `-4`, any other CPU model, the
  `frame_recipe` and `frame_mutate` targets. `research/progress.jsonl`
  it470.
- S2-R53 | REJECTED | Charter #2131 candidate 4: price each input of
  `-4`'s model in bits saved per nanosecond and drop the tail. Hypothesis:
  `-4`'s walk spends its time on inputs that save few bits, so dropping the
  weakest of the 22 (the wire literal model, the match model, the 20
  hashed contexts) buys a large multiple of its rate inside the 8% of size
  the bar leaves (`-4` is 16.8% under xz -9e on Silesia, the bar asks 10%).
  | Mechanism: a scratch mask in `cm_path::CmPath`, set from an
  environment variable, skipped a masked context's claim, read and update,
  and the match model's `predict`; bit 0 zeroed the literal input and
  skipped the literal bank's own walk. Each variant coded 1 MiB slices of
  four files through `cm_path::encode`, the real range coder, no filter,
  serially on one runner; the mask and its driver are deleted, this entry
  is the trace. | Measured, main `402e5b3`, version 26, rustc 1.100.1, AMD
  EPYC 9V74 4 cores, Silesia `xml`, `dickens`, `ooffice` and `mr` at the
  `bench/corpus.toml` pins, one 1 MiB slice each from the file's midpoint
  (rounded down to 4096), 4,194,304 bytes in all. Full model: 910,360
  bytes, **52.4 s** (three readings, 51.8 to 52.9), 12.5 us a byte, 0.080
  MB/s encode. Total seconds below are for the four slices.

  | variant | bytes | vs full | seconds | vs full |
  |---|---|---|---|---|
  | literal input zeroed and its bank's walk skipped | 916,338 | +0.66% | 41.2 | -21% |
  | the 20 contexts dropped | 1,053,714 | +15.7% | 29.3 | -44% |
  | the 20 contexts and the match model dropped | 1,219,309 | +33.9% | 28.0 | -47% |
  | all 22 inputs dropped (mixer, five calibration tables, hash upkeep) | 2,050,436 | +125% | 16.6 | -68% |
  | the 3 record-position contexts | 910,281 | -0.01% | 49.6 | -5% |
  | the 8 weakest by single drop (orders 6 and 8, word pair, sparse 2/4, indirect 3, 3 record positions) | 914,965 | +0.51% | 44.1 | -16% |
  | the 13 weakest (those 8, orders 5, word, record column and row, indirect 2) | 930,084 | +2.2% | 39.1 | -25% |

  One input dropped at a time, bytes over the full model's 910,360: match
  +13,854 (`xml` alone +42%); the high-nibble sparse context +8,086;
  indirect after one byte +3,883; sparse 3 and 2 back +3,880; order 2
  +3,160, order 3 +2,523, order 4 +1,888; the literal input +5,978;
  sparse 4 and 8 +1,434; indirect after two +1,248; word +1,133; record
  row +1,043; order 5 +806; indirect after three +798; order 8 and record
  column +739 each; word pair +603; order 6 +508; sparse 2 and 4 +376;
  the three record positions +37, -192 and -57. Time of one dropped
  context is the 20 contexts' 23.1 s over 20, **1.15 s, 2.2%** of the
  walk; single drops read between -4% and +1% of the full time, inside the
  runs' own spread (full model 51.8 to 52.9), so no per-input
  bits-per-nanosecond ratio is stated. On `sao`, `osdb` and `x-ray`
  (1 MiB midpoint slices, 1,304,922 bytes full, 44.6 s) the three record
  positions cost +3.3% on `sao` (566,024 to 584,841) and under 0.4% on the
  others, so their -0.01% above is the four files' lack of records, not
  their worth. | Verdict: **rejected** as a route to the bar. The model
  is not dominated by weak inputs: the 20 contexts are 44% of the time and
  buy 13.6% of the size, so every one prices at about 2% of time against
  at most 0.9% of size (the high-nibble sparse) and mostly under 0.4%.
  The best subset measured reaches 1.34x at +2.2%; dropping every context,
  +15.7% and past the slack, stops at 1.8x, so inside the slack the
  ceiling lies between them, and the bar needs about 11x on decode
  (`-4` reads 0.089 MB/s on Silesia, Intel Xeon 6975P-C, the 2026-12-18
  snapshot of `docs/benchmarks/silesia.md`, against 1 MB/s; the ten
  snapshots since 2026-11-07 read 0.070 to 0.109, and 0.071 as of
  2026-12-12, AMD EPYC 7763, gives 14x, so the multiple moves with the snapshot and the rejection
  does not). The
  decomposition is the finding: of 52.4 s, the literal bank's walk is
  **21%**, the 20 contexts 44%, the match model 2.5%, and a **32%**
  remainder, 3.96 us a byte, is the outer mixer over 43 inputs, five
  calibration tables, the hash upkeep and the walk's `f64` arithmetic,
  which alone is 4x the bar's whole 1 us a byte and which no pruning
  touches. Two leads, both untested: (1) the wire literal bank is one
  input whose removal costs 0.66% of size (+1.4% on `ooffice`, +0.17% on
  `dickens`, -0.3% on `xml`) and whose walk is the single largest
  removable block, 21%; the integer `BitMix` walk `-3` decodes literals
  with, S2-A177, is the unpriced replacement, so the next candidate is
  that input swapped, not dropped. (2) The remainder is what candidate 3,
  an integer outer mixer and calibration under ADR-0024, must cut by 4x or
  more, and it is the only candidate of the five that addresses a part
  larger than the bar. Candidate 5 still waits on #2148. | **Not measured:**
  decode (this is encode; `CmPath::walk` is shared by both, so the
  argument is symmetry, not a reading); slices past 1 MiB, where an input's
  worth grows with the history it has seen (S2-A188's resolution caveat
  holds here, so the keepers' sizes are lower bounds on each input's
  worth); the other eight Silesia files, Canterbury; any CPU but this one;
  spread beyond the full model's three readings; the remainder split
  between mixer, calibration and hash upkeep. `research/progress.jsonl`
  it471.
- S2-A199 | ACCEPTED | Issue #2177, S2-A198's unattributed remainder,
  encoder and decoder internals only. Hypothesis: `BitMix::try_new` builds
  its stretch table (4,097 entries) and squash table (4,608 entries) per
  model, each entry a `ln` or `exp` call, though both are functions of
  constants; one copy per process removes about half of a model's
  construction, which a small frame pays once per trial and once per
  decode, with every output byte unchanged. | Mechanism: a profile was not
  available (`perf_event_paranoid` 4 again, no `valgrind`), so the model
  was split by a temporary timer in `try_new`, since reverted. Release, one
  model: order-1 and back-2 slot fills 122 us, stretch table 71 us, squash
  table 93 us, weights 1 us, so the tables are 57% of 287 us. Under the
  fuzz build's flags: slots 313 us, tables 165 to 186 us and 214 to 216 us,
  tables 54% of 700 us. The tables now live inline in one
  `static TABLES: LazyLock<Tables>` (two fixed arrays, 35 KiB) and a
  `BitMix` holds a `&'static Tables`. Inline, because a heap table would be
  an allocation the first decode owes the torture sweep a graceful `Err`
  for (#453); the walk reads two fixed-size arrays where it read two `Vec`s,
  the pointer loaded once per model. | Measured, main `9e8525d` against
  this build, Intel Xeon Platinum 8573C 4 cores, nightly 1.103.0
  (2026-12-18), the first 180 bytes of `README.md`, three interleaved
  rounds each. Release, mean of 100 calls: `decompress` 190.6 to 191.0 us
  before, **32.5 to 32.7** after; `compress` 1196.5 to 1198.5 us before,
  **876.7 to 889.2** after. Same probe built with the fuzz flags (ASan,
  coverage, trace-compares): `decompress` 829.9 to 841.1 us before, 434.3
  to 435.6 after; `compress` 7803 to 7920 us before, 6598 to 6784 after.
  Fuzz `roundtrip`, `-runs=200`, wall per execution: 19.3, 20.8, 21.0 ms
  before, **18.2, 15.7, 16.8** after (the runs are noisy; the probe rows
  above are the steadier reading). Large input, release, 1,699,895 bytes of
  this repository's sources and docs, minimum of 7 decodes: `-1` frame
  37.90 to 37.96 ms before, 37.82 to 37.92 after; `-3` frame 41.60 to 41.64
  before, 41.63 to 41.67 after; output bytes equal (465,115 and 427,397).
  `baseline_gate check`: 13 cases, output unchanged, decode speed within
  margin. Golden pairs, adversarial seeds and the torture sweep (874
  allocator calls, 156 fixture and API pairs) pass. | Verdict:
  **accepted**; no frame, `FORMAT_VERSION` or ratio moves, and a large
  decode reads the same. | Not finished: #2177's done-when is a 180-byte
  execution within 10x of release. This build reads about 17 ms against
  0.91 ms of release `compress` plus `decompress`, 18.6x, worse than
  before's 14.7x because release fell further than the fuzz build did;
  the ratio is a bar on a moving denominator, and the absolute cost is the
  gain. Two parts remain: the slot fills, 2 x 65,280 `u32` of `1 << 31` a
  model, 313 us under the fuzz flags and 122 us in release, four trials and
  two decode legs a roundtrip (a zero-niche slot representation would
  allocate them zeroed, and puts an exclusive-or on the walk's hot path,
  which M9 prices), and about 5.4 ms of `compress` under the fuzz flags
  that is neither model, unattributed. **Not measured:** other CPU
  models, `-1`, `-2`, `-4`, inputs between 180 bytes and 1.7 MB,
  `frame_recipe` and `frame_mutate`. `research/progress.jsonl` it472.

- S2-A200 | ACCEPTED | Issue #2177, S2-A199's unattributed remainder,
  the parse's price tables. Hypothesis: `PriceCounts::prices` runs one
  `log2` per entry of a 4,096-entry literal table (16 contexts of 256) on
  every call, and a short input leaves nearly every entry at its Laplace
  count of 1, a price that depends on `(1, total)` alone; pricing that
  count once per table removes most of those calls with every output byte
  unchanged. | Mechanism: callgrind over `compress` plus `decompress` of the
  first 180 bytes of `README.md` at `-3`, release with line tables, 17,143,740
  `Ir`: `parse_rounds` 7.76M inclusive, of which the `to_prices` flat-map
  collect 5.09M (30%) and its `log2` calls 2.6M; `select::pick` 4.27M, all
  in `Order1::entropy` (33,195 `log2` calls, 1.3M); `Models::try_new`
  3.54M, `try_filled_vec::<u32>` 2.49M of it. `extend_prices` prices the
  count 1 once per table and appends into one `Vec` where the flat-map built
  a `Vec` per context. | Measured, main `0124e78` against this build, AMD
  EPYC 7763 4 cores, same input. `Ir`: 17,143,740 before, **12,582,985**
  after (-26.6%); `parse_rounds` 7.76M to 3.20M inclusive. Wall, release,
  `compress` of 180 bytes, mean of 100 calls, three interleaved rounds:
  988.5, 1002.3, 983.8 us before, **768.1, 764.7, 770.1** after. Output:
  30 frames byte-equal (empty, 9, 180, 4,096, 60,000 and a 70,000-byte
  mixed input, at `-1`, `-2`, `-3`, `-4` and the default), each decoded
  back to its input.
  Verdict: **accepted**; no frame or ratio moves, and `FORMAT_VERSION`
  stays. | Not finished: #2177's done-when is a 180-byte fuzz execution
  within 10x of release; the fuzz-flag build was **not** measured here (no
  nightly, no `cargo-fuzz`), so the effect on it is inferred from `Ir`.
  Remaining by the same profile, in share of the new 12.58M:
  `select::pick` 34% (an `Order1::entropy` `log2` per context cell, zero
  cells included), `Models::try_new` 28% (the slot fills S2-A199 named),
  `parse_rounds` 25%. **Not measured:** Silesia encode time (the change
  adds a compare to a loop of 4,096 entries per call, against a parse of
  millions of positions), other CPU models, `-1` to `-2` and `-4` timing.
  `research/progress.jsonl` it473.

- S2-A201 | ACCEPTED | Charter #2131 candidate 3, read first as a ceiling:
  what `-4`'s 32% remainder (S2-R53) holds, and the cut it names. Hypothesis:
  the outer mixer is not where the remainder goes; the five calibration
  tables are, because each `LogitSse` finds the same probability's bin pair
  through a `stretch` (a `ln` series) in `refine` and again in `update`, ten
  calls a node where one gives the same answer; locating once per node
  removes nine with every output byte unchanged. | Mechanism of the ceiling:
  a scratch mask in `cm_path::CmPath::walk`, read from an environment
  variable and deleted with its driver, skipped one part at a time over the
  four 1 MiB slices of S2-R53, coded through `cm_path::encode`, serially,
  main `1b16395`, version 26, rustc 1.100.1, AMD EPYC 7763 4 cores. The full
  model reproduces S2-R53's 910,360 bytes. Two interleaved rounds, seconds
  for the four slices:

  | variant | bytes | seconds |
  |---|---|---|
  | full model | 910,360 | 58.05, 57.90 |
  | the five calibration tables skipped | 928,384 (+2.0%) | 43.03, 43.02 |
  | the mixer's gradient step skipped | 1,167,139 | 57.78, 57.65 |
  | the mixer's dot over 2 of 43 inputs | 1,047,300 | 56.70, 56.96 |
  | all three | 1,234,249 | 41.25, 41.23 |

  The calibration is **26%** of the walk, 3.6 us a byte, and 2.0% of size;
  the mixer's dot and gradient together are about 3%. So S2-R53's
  "outer mixer over 43 inputs" did not name the cost, and an integer mixer
  has a ceiling near 3%, far under the bar's multiple; the cost is the
  calibration. | Mechanism of the cut: `Calibration::position` finds the
  bin pair once per node, and `refine` and `update` take it, through
  `Table::position`, `refine_at` and `update_at`; the same shape
  `refine_then_update` gave the literal path (#1928). A test holds the
  `_at` pair to `refine` and `update` bit for bit over 600 mixed steps. |
  Measured, `-4` through the CLI, release, user CPU seconds, main
  `1b16395` against this build, same machine, the four slices cut from the
  pinned archives (`bzip2 -dc`, then `dd bs=4096 skip=$((size/2/4096))
  count=256`, `xml`, `dickens`, `ooffice`, `mr`), `mothergod -4 -c slice`
  and `mothergod -d -c frame`. The frames are byte-identical on all four
  and decode back to the slices. Encode, base then this build: `xml` 56.13
  and 56.20 then 46.15 and 46.78; `dickens` 64.61 and 63.97 then 55.52 and
  53.93; `ooffice` 80.59 then 68.23; `mr` 87.23 then 72.04. Decode of the
  base frames, two rounds: `xml` 13.32 and 13.32 then 10.93 and 10.85;
  `dickens` 15.16 and 15.22 then 12.68 and 12.60; `ooffice` 15.33 and
  15.32 then 12.89 and 12.94; `mr` 13.64 and 13.63 then 11.05 and 11.08.
  `baseline_gate -- pair`, whose cases never reach `-4`: `bench speed
  pair: head/base decode time 1.0060, median of 7 pairs, range 0.9999 to
  1.0327, margin 4.0% (PAIR_NOISE_FLOOR): no reading (inside the margin) on
  AMD EPYC 7763 64-Core Processor`, so the slice claims no speed at the
  default level. | Verdict: **accepted**; no frame, `FORMAT_VERSION` or
  ratio moves. It buys about 10 s of each slice's 56 to 87, far short of
  the bar's 11x, and is recorded as the cheapest part of the calibration's
  26%. | Remains of candidate 3: the integer calibration itself. What is
  left of the 3.6 us a byte after this cut is **not measured**; a likely
  share is the tables' cache footprint (the second table is 65,536 contexts
  of 33 `f64` bins, 17 MB), which is a guess until a reading. **Not
  measured:** whole files and the finals, `-4` on Canterbury, other CPU
  models, `-1` to `-3` (the walk is `-4`'s alone). `research/progress.jsonl`
  it474.

- S2-A202 | ACCEPTED | Issue #2177, S2-A200's remaining `select::pick`
  share, encoder internals only. Hypothesis: S2-A200 read `pick`'s 34% as
  `Order1::entropy` pricing zero cells; it does not (the walk prices a slot
  only when its count is above zero), so the cost is the sweeps' count, not
  the cells' number: `rank_by_delta` scores identity and 96 delta strides,
  twice (the probe and the reversed tail), and every sweep takes one `log2`
  per distinct pair, about 33,000 calls on 180 bytes. A pair's price is
  `count * (log2(firsts) - log2(count))`, both terms functions of one
  integer, so a table of `-log2(n)` filled on demand and kept across the
  sweeps prices each count once per `pick`, and the frame should not move
  because a near-tie is the only way a last-ulp difference reaches a pick. |
  Mechanism: S2-A200's premise is falsified by reading `src/filters.rs`
  (`Order1::entropy` skips `*slot == 0`), and the share is confirmed by a
  scratch timer around `pick`, since removed: 452 us of the 698 us a
  180-byte `compress` took, 65%. The table (`Order1::surprisals`, one `f64`
  per count up to the largest met) is bounded by the probe's transition
  count, at most `PROBE_LEN`, so a short input prices only the counts it
  has and no length field of a frame sizes it. The one formula changes
  from `-count * log2(count / firsts)` to the difference of two table
  reads, so the float result moves in the last ulp; the same function,
  `crate::surprisal`, still prices every entry. | Measured, main `1f62488`
  against this build, Intel Xeon Platinum 8573C 4 cores, rustc 1.100.1,
  release, the first 180 bytes of `README.md`, mean of 200 calls for `pick`
  and 100 for `compress`, three runs each. `pick`: 452.1, 451.5, 453.3 us
  before, **191.5, 190.1, 193.5** after. `compress` at the default level:
  693.8, 702.9 us before, **405.6, 399.5, 406.0** after. Output: a scratch
  digest of the `compress_level` frame (FNV-1a) of 4,616 inputs, `-1`,
  `-2` and `-3`, the whole of 244 files of `src/`, `docs/`, `tests/golden`,
  `tests/adversarial` and the readme (those at most 400,000 bytes) and the
  first and last 9, 180, 1,000, 4,096 and 30,000 bytes of each, at
  `-1` and `-2` only up to 5,000 bytes: **no frame differs**, the rows for
  `src/filters.rs` and `src/filters/select/tests.rs`, which this change
  edits, excluded. `baseline_gate check`: 13 cases, no regression, output
  unchanged, decode speed within margin; the golden pairs pass. |
  Verdict: **accepted**; no frame, `FORMAT_VERSION` or ratio moves. A
  tie-flip is possible in principle (the sums differ in the last ulp) and
  would be an encoder-only change under rule 5; none appears in the
  4,616. | Remaining by the same timer: `pick` is still 191 us of 403, the
  sweeps' two passes over the probe times about 200 candidates; the
  slot fills of S2-A199 and the parse's own 25% stand. #2177's done-when,
  a 180-byte fuzz execution within 10x of release, is **not** read: no
  nightly or `cargo-fuzz` here. **Not measured:** the fuzz-flag build,
  inputs between 180 bytes and 16 KiB or past it (the table grows to the
  largest count, so a 16 KiB constant input prices 16,384 counts once, an
  upper bound of about 200 us not timed), Silesia encode time, other CPU
  models. `research/progress.jsonl` it475.

- S2-R54 | REJECTED | Charter #2131 candidate 3, the `ln` under every
  `stretch`: two exact cuts and the ceiling of a free one. Hypothesis:
  `-4`'s walk makes about 30 `stretch` calls a bit (6 literal experts, the
  literal's own calibration, the literal and match inputs, the 20 hashed
  contexts, the outer calibration's position), each a 14-term series
  with a divide a term, so the divider bounds it, and (a) packing the
  divides or (b) skipping the series for a fresh slot's exact one half
  cuts the walk with every frame unchanged. | Mechanism: (a) `ln`'s loop
  split into three passes, the terms by repeated multiply, the quotients
  over the constant odd denominators, the sum by plain `+` from `0.0` in
  order, so the compiler emits `divpd`; (b) `stretch` returns `0.0` at
  `p == 0.5`, the value `ln(1.0)` computes bit for bit. A scratch counter
  in `Contexts::map` read how often a slot is fresh. The ceiling swapped
  `stretch` for `(p - 0.5) * 8.0`, which moves the model and so its size,
  and read time only. Every edit is reverted; this entry is the trace. |
  Measured, main `f0c9ec0`, version 26, rustc 1.100.1, AMD EPYC 9V45 4
  cores, release. Corpus: the first 1,048,576 bytes of `cat src/*.rs
  src/*/*.rs docs/*.md research/JOURNAL.md` at that commit (a local text
  sample, not Silesia, whose host answered 403 here). (a) `stretch` over
  20,000,000 calls on 4,096 probabilities between 0.001 and 0.999: 17.1
  ns before, **17.0 and 17.0** after, the result bit for bit equal to the
  old loop's on 200,000,000 random inputs and eight edge values, `divpd`
  present in the build. (b) 20.6% of the contexts' slot reads are exactly
  one half (17,317,834 of 83,886,080 reads, 262,144 bytes of the corpus
  through `cm_path::encode`, both transforms of the map counted); `-4`
  through the CLI, user seconds, two rounds interleaved: encode 48.92 and
  47.49 against 47.95 and 47.67 for main, decode 11.13 and 11.06 against
  11.15 and 11.34, frames byte-identical and decoding back. Ceiling, same
  corpus, `-4` through the CLI: encode **49.4 and 50.6 s, 29.6 and 30.6 s**
  with `stretch` free, 1.65x; decode **11.9 and 12.0 s, 6.3 and 6.6 s**,
  1.85x; the surrogate's frame is 210,693 bytes against 199,274. |
  Verdict: **rejected**, both cuts and the route. (a) The divides are not
  the bound: a call's chain is the term multiplies, then the sum's adds,
  about a hundred cycles of latency that the reorder window overlaps two
  or three deep, and the instruction count the same. (b) Saves nothing
  readable although a fifth of the calls vanish; why is a guess, a
  data-dependent branch taken one time in five costing what the series
  saves, and not measured. The decomposition is the finding: `stretch` is
  about **40% of `-4`'s encode and 46% of its decode**, a larger part than
  S2-A201's calibration (26%) and S2-R53's 20 contexts (44%, of which the
  stretches are most), and it is a part no exact change reaches, because
  every `ln` result must stay bit for bit (version 26's frames). The
  next cut is a different `stretch`, a table or an approximation, which
  moves every probability, so it is a `FORMAT_VERSION` bump under its own
  ADR and a ratio reading first. Its ceiling is 1.65x encode and 1.85x
  decode against the bar's 11x (`-4` reads 0.089 MB/s decode on Silesia,
  S2-R53), so it is one part of a route and not a route: S2-R53's
  pruning (1.8x at most) overlaps it, the contexts' stretches sit in both,
  so the two together stay under their product, about 3x, still short, and
  candidate 5 waits on #2148 as before. | **Not measured:** Silesia and
  Canterbury, any CPU but this one, whether the surrogate's model changes
  the walk's own cost (its frame is 5.7% larger, so branch behaviour may
  differ), a table `stretch`'s size or time, the branch-misprediction
  guess behind (b), and whole-walk time through `cm_path::encode` apart
  from the CLI's trials. `research/progress.jsonl` it476.

- S2-A203 | ACCEPTED | Charter #2148 pass A: five tools the published
  field omits, read beside `-1` to `-3` and xz -9e on both finals in one
  pass. Hypothesis: a block-sorting or PPM tool reaches `-3`'s size at a
  multiple of its encode rate, which is the charter's first decision rule.
  | Mechanism: none changed; a reading. | Measured, main `afeda2b`
  (version 26), rustc 1.100.1, AMD EPYC 9V45 96-Core Processor, 4 logical
  cores, one runner, every row serial, one process at a time on stdin and
  GNU `time -f %M`, `field::measure_processes` (the instrument of
  `frontier_section`) driven by a scratch binary, deleted with its one
  `pub` edit to `field.rs`; every row's decode equals its input. One
  timing per row, none repeated; the published reports keep the quicker of
  two only for a row that read more than 2x off its neighbour (#2069), and
  no row here had a neighbour. Corpus: the 12 Silesia files and the 11
  Canterbury files at the `bench/corpus.toml` pins; a row sums a corpus's
  files, so a rate is total bytes over total seconds. Versions as run:
  `bzip2` 1.0.8 `-9`; `brotli` 1.2.0 `-q 11`, default window; `bzip3`
  1.5.3 `-e`, default 16 MiB block, one thread (user time equals wall time
  on `dickens`, `-j4` the same); `7-Zip` 26.00 `-t7z -m0=PPMd -mx=9
  -mmt=1`, archive through a temp file by a shell wrapper in `/tmp`
  (container header per file included); `zstd` v1.6.0 `--ultra -22
  --long=31` both ways; `xz` 5.8.3 `-9e`. Silesia, 211,938,580 bytes:

  | row | b/B | encode MB/s | decode MB/s | peak MiB |
  |---|---|---|---|---|
  | mothergod -1 | 2.3723 | 9.492 | 39.178 | 358.5 |
  | mothergod -2 | 2.1960 | 6.411 | 39.632 | 837.6 |
  | mothergod -3 | 1.9854 | 2.135 | 44.043 | 910.2 |
  | bzip2 -9 | 2.0575 | 19.824 | 50.204 | 8.5 |
  | brotli -q 11 | 1.8709 | 0.750 | 322.751 | 238.3 |
  | bzip3 | **1.7715** | 18.269 | 15.770 | 100.4 |
  | 7z PPMd -mx=9 | 1.7999 | 8.215 | 7.723 | 264.2 |
  | zstd --ultra -22 --long=31 | 1.9766 | 2.149 | 525.539 | 1733.9 |
  | xz -9e | 1.8291 | 2.635 | 145.682 | 567.9 |

  Canterbury, 2,810,784 bytes (a row is 0.1 to 7.5 s in total, process
  start included, so its rates carry less than Silesia's):

  | row | b/B | encode MB/s | decode MB/s | peak MiB |
  |---|---|---|---|---|
  | mothergod -1 | 1.5044 | 7.874 | 46.269 | 9.7 |
  | mothergod -2 | 1.4088 | 4.501 | 42.555 | 26.4 |
  | mothergod -3 | 1.3531 | 1.546 | 42.756 | 64.7 |
  | bzip2 -9 | 1.5447 | 24.842 | 49.655 | 7.8 |
  | brotli -q 11 | 1.3965 | 0.974 | 109.130 | 55.9 |
  | bzip3 | **1.3074** | 6.238 | 6.313 | 69.9 |
  | 7z PPMd -mx=9 | 1.6365 | 9.822 | 9.416 | 18.8 |
  | zstd --ultra -22 --long=31 | 1.4690 | 0.375 | 72.202 | 1670.4 |
  | xz -9e | 1.4036 | 2.417 | 74.907 | 45.0 |

  Verdicts, "dominated" meaning some row of this pass is no larger and at
  least as fast on encode and decode on that corpus (ROADMAP's SPEED rung
  2 definition), so only this pass's tools count and the published gzip,
  zstd and xz levels in between are not read here. `-1`: dominated on
  Silesia by bzip2 -9 (2.0575 against 2.3723 b/B, 19.8 against 9.5 encode,
  50.2 against 39.2 decode); on the frontier on Canterbury. `-2`:
  dominated on Silesia by bzip2 -9 the same way; on the frontier on
  Canterbury. `-3`: dominated on Silesia by xz -9e (1.8291 b/B, 2.635
  encode, 145.7 decode against 1.9854, 2.135, 44.0); on the frontier on
  Canterbury, where bzip3 is the only smaller row and decodes at 0.148x.
  No level is dominated on both finals by this pass, and none is alone:
  bzip3 is the smallest row on both finals. | Decision rules, written in
  the charter before these numbers: (1) "smaller than `-3` at five times
  its encode rate or more" **fires on Silesia**, by bzip3 alone: 10.8%
  under `-3` and 3.1% under xz -9e at 8.56x `-3`'s encode rate. It misses
  on Canterbury at 4.03x (3.4% under `-3`). 7z PPMd is 9.3% under `-3` on
  Silesia at 3.85x, a miss; brotli is smaller than `-3` on Silesia at
  0.35x, a miss. The class is cheap to encode and dear to decode: bzip3
  decodes at 0.358x of `-3` on Silesia and 0.148x on Canterbury, PPMd at
  0.175x and 0.220x, and half of xz -9e's decode in this pass is 72.8 MB/s
  on Silesia, which neither reaches (15.8 and 7.7). So the reading is
  evidence about the encode axis of the SPEED ladder and about size, not
  about M9's decode bar; it goes to #2128 as that, and to the thread after
  M9. (2) "A tool at `-4`'s size within 10x of its rate" reads from pass
  B, which is not run: the smallest row here, bzip3 at 1.7715 on Silesia,
  is 16% over the 1.521 that the published `-4` section reads on another
  runner, and rates compare within a pass only. (3) Whether any tool joins
  the pinned field is a corpus-policy decision on both passes' readings,
  in its own issue after pass B. | Verdict: **accepted** as pass A's
  reading; #2148 stays open for pass B (`-4` beside the same six, its own
  runner and session). | **Not measured:** pass B; any CPU but this one;
  bzip3 at other block sizes or job counts, brotli with a large window,
  PPMd at other order or memory; why 7z PPMd reads 1.6365 on Canterbury,
  16.6% over xz -9e there against 1.6% under it on Silesia (its
  per-file container is 11 headers of a few hundred bytes, which cannot
  be the whole of it, and the cause is a guess until a reading); a second
  timing of any row. `research/progress.jsonl` it477.

- S2-A204 | ACCEPTED | Charter #2148 pass B, partial: the six tools of pass A
  read again on a second runner, `-4` timed on Canterbury whole and on five
  Silesia files. Hypothesis: a block-sorting or PPM tool reaches `-4`'s size
  within 10x of its encode rate, the charter's second decision rule. |
  Mechanism: none changed; a reading. | Measured, main `bc83038` (version
  26), rustc 1.100.1, INTEL(R) XEON(R) PLATINUM 8573C, 4 logical cores, one
  runner, every row serial, one process at a time on stdin, GNU `time -f
  %M`, `field::measure_processes` and `field::measure_mothergod` driven by a
  scratch binary, deleted with its one `pub` edit to `field.rs`; every
  row's decode equals its input. One timing per row, none repeated, one
  process per file, a row summing a corpus's files as in S2-A203. Tool
  versions and arguments as S2-A203 (the 7z PPMd row through the same
  temp-file wrapper); this runner is a different CPU from pass A's, so
  these rates compare with each other only. Corpus: the 12 Silesia files
  (211,938,580 bytes) and 11 Canterbury files (2,810,784 bytes) at the
  `bench/corpus.toml` pins, each pin's SHA-256 checked on download.
  Canterbury, 2,810,784 bytes:

  | row | b/B | encode MB/s | decode MB/s | peak MiB |
  |---|---|---|---|---|
  | mothergod -4 | **1.0480** | 0.034 | 0.083 | 319.6 |
  | bzip2 -9 | 1.5447 | 15.703 | 31.941 | 7.8 |
  | brotli -q 11 | 1.3965 | 0.564 | 80.308 | 55.9 |
  | bzip3 | 1.3074 | 4.654 | 4.358 | 69.9 |
  | 7z PPMd -mx=9 | 1.6365 | 7.152 | 6.839 | 18.8 |
  | zstd --ultra -22 --long=31 | 1.4690 | 0.226 | 61.104 | 1670.4 |
  | xz -9e | 1.4036 | 1.287 | 54.054 | 45.1 |

  Silesia, six tools whole, 211,938,580 bytes:

  | row | b/B | encode MB/s | decode MB/s | peak MiB |
  |---|---|---|---|---|
  | bzip2 -9 | 2.0575 | 11.752 | 28.131 | 8.7 |
  | brotli -q 11 | 1.8709 | 0.465 | 218.719 | 238.1 |
  | bzip3 | **1.7715** | 10.276 | 9.233 | 100.4 |
  | 7z PPMd -mx=9 | 1.7999 | 5.107 | 4.824 | 264.2 |
  | zstd --ultra -22 --long=31 | 1.9766 | 1.336 | 377.115 | 1734.1 |
  | xz -9e | 1.8291 | 1.421 | 87.796 | 568.1 |

  `-4` on Silesia: five of twelve files timed (`xml`, `ooffice`, `sao`,
  `reymont`, `x-ray`, 33,850,858 bytes), reading 0.025 MB/s encode and
  0.077 MB/s decode, peak 453.1 MiB, over 20 minutes of encode alone on
  that third of the corpus. The other seven (178 MB, `mozilla` 51 MB the
  largest) need about 2.6 hours more at that rate. That fits the
  240-minute job cap and breaks two other limits: the push credential
  dies an hour into the session, and `mozilla`'s encode alone, about 35
  minutes, passes the 30-minute ceiling on one foreground command
  (CLAUDE.md rule 12). So no Silesia aggregate for `-4` exists in this
  pass and none is stated. | Decision rule (2), written in the charter before these
  numbers: "a tool at `-4`'s size within 10x of its rate" **does not fire,
  on size alone**, which no rate reading changes. On Canterbury, measured
  here, the smallest tool is bzip3 at 1.3074 b/B, 24.8% over `-4`'s
  1.0480; the `-4` size reproduces the published 1.047952 to four places.
  On Silesia the smallest tool is bzip3 at 1.7715, 16.4% over the
  published `-4` aggregate of 1.521331 (`docs/benchmarks/silesia.md`, a
  report taken at `402e5b3`; four cuts to `src/` have merged
  since, and `-4`'s Silesia size was not re-read here). Every tool's size
  is the same on any runner, so the gap holds although the rates do not
  compare across passes. Rates, for the record: `-4` encodes Canterbury at
  0.034 MB/s; the tools encode it at 6.6x (zstd), 16.6x (brotli), 37.9x
  (xz) and 137x (bzip3) that rate, so only zstd is within 10x, and it is
  at 1.4690 b/B, not at `-4`'s size. #2131's bar is therefore not re-read by this class. Whether
  any tool joins the pinned field stays a corpus-policy decision on both
  passes (S2-A203 and this), in its own issue. | Verdict: **accepted** as
  a partial pass B; #2148 stays open for `-4`'s Silesia timing, which
  needs seven files in seven commands and the push inside the credential's
  hour, so the timing runs first and the records land after, or the
  timing is split across sessions on one pinned runner image.
  **Not measured:** `-4`'s Silesia aggregate in this pass, its rates on
  the seven untimed files, the size of `-4` on Silesia at `bc83038`, any
  CPU but this one, a second timing of any row.
  `research/progress.jsonl` it478.

- S2-A205 | ACCEPTED | Charter #2131 candidate 3, a different `ln` under
  every `stretch`: a bucket table and a short series in place of the
  14-term atanh series, `FORMAT_VERSION` 26 to 27, ADR-0091. Hypothesis
  (S2-R54's next cut): `stretch` is 40% of `-4`'s encode and 46% of its
  decode, the series is most of it, and a table lookup with a short
  residual series keeps `ln`'s 1e-12 relative contract and the size while
  cutting both times. | Mechanism: `logistic::ln` rounds the mantissa to
  the nearest of 256 buckets by adding half a bucket to the bit pattern
  (a carry moves the exponent, so `x` just under a power of two reads as
  bucket 0 of the next binade), then `k ln 2 + ln(c) + ln(1 + r)` with
  `|r| <= 2^-9` and five terms; the reciprocal and `ln(c)` of each bucket
  are a `static` evaluated at compile time, bucket 0 exact. No branch,
  no divide in the series, no first-use check. | Measured, main
  `76140d4`, rustc 1.100.1, release, AMD EPYC 9V74 4 logical cores.
  Corpus: the first try's slices, Silesia `xml`, `dickens`, `ooffice` and
  `mr`, one 1 MiB slice each from the file's midpoint rounded down to
  4096 (4,194,304 bytes), `mothergod -4 -c` through the CLI, user
  seconds. Frames: **865,531 bytes on main and on every try below, file by
  file equal**, each frame decoding back to its slice; the frames differ in
  their bytes, because the probabilities differ in the last bits. Accuracy
  of the keeper against the old series, 50,000,000 random odds in
  `[1e-6, 1e6]`: largest absolute difference 1.8e-15, relative 1.8e-13;
  `ln`'s existing 1e-12 sweep and exact zero at one half pass unchanged,
  and a new sweep over every bucket edge and power of two passes. Tries,
  four slices at once on four cores, summed seconds (main 307.2 encode):
  five terms of the old split in Horner form 273.4 (it480), three terms
  248.4 (it481), 128 buckets with a three-term residual 234.5, which
  fails the two `ln` tests it must not weaken (it482), and the keeper, 256
  buckets with five terms, 247.9 (it483). Serial, interleaved base then
  new per file, two rounds, summed over eight runs of the four slices:
  encode **413.85 to 351.13 s (-15.2%)**, decode **82.27 to 74.40 s
  (-9.6%)**. The four-at-once runs read 1.24x on encode and, on the 128
  bucket try, 1.36x on decode, and the serial runs do not repeat them; the
  cause is not isolated, so the four-at-once figures are not a speed claim. Gates: `baseline_gate measure` then `delta`,
  train mean **+0.000000** b/B at the default level and at `--level 4`
  over 11 cases, sealed **+0.000000** over 2 cases at both. `speed`, three
  reads each, 5.28, 5.26, 5.28 to 5.26, 5.26, 5.24 fp steps a byte (the
  default level's walk is the integer one, so little changes there);
  `baseline_gate pair <main's binary>`: `bench speed pair: head/base
  decode time 0.9968, median of 7 pairs, range 0.9923 to 1.0008, margin
  4.0% (PAIR_NOISE_FLOOR): no reading (inside the margin) on AMD EPYC
  9V74 80-Core Processor`, so no default-level speed is claimed. |
  Verdict: **accepted** as a cut that costs no bytes: `-4` encodes 15%
  and decodes 10% faster on these slices at an equal size, for one table
  and a version bump that retires version 26 before any release (ADR-0063).
  It is one part of a route, not the route: `-4` reads about 0.1 MB/s
  decode on these slices against the bar's 1, and the cut takes a quarter
  of `stretch`'s ceiling (S2-R54: 1.65x encode, 1.85x decode with
  `stretch` free). What remains of the share is the divide in
  `p / (1 - p)`, the clamp and the table load, and `squash`'s `exp`, which
  no entry has priced. Open leads: the same bucket idea for `exp`;
  `stretch` from a 4096-entry table over a quantized `p`, which moves every
  probability by more than the last bits and needs its own ratio reading.
  | **Not measured:** all 12 Silesia files and Canterbury at `-4` (2.5
  hours a pass), the CLI's `-4` on a CPU other than this one, `-1` to
  `-3` encode time, `exp`'s share, `research/progress.jsonl` it480
  to it483.

- S2-A206 | ACCEPTED | Issue #2177, S2-A202's unread done-when, a
  reading with no source change, hypothesis refuted. Hypothesis: after
  S2-A198, S2-A199, S2-A200 and S2-A202 a 180-byte `roundtrip` execution
  within 10x of release is one cause away, and a profile names it. |
  Mechanism: the nightly toolchain and `cargo-fuzz` 0.13.2 installed on the runner, so
  the fuzz build ran for the first time in this thread; `perf record -e
  cpu-clock -F 5000 -g` on the compress leg, `-runs=100`, with
  `perf_event_paranoid` lowered to 1 for the run and put back to 4. A
  temporary `MG_LEG` switch in `fuzz/fuzz_targets/roundtrip.rs`, reverted
  and not committed, split an execution into compress, decode and writer
  legs. | Measured, main `baa490b`, Intel Xeon 6975P-C 4 cores, nightly
  1.103.0 (2026-12-19), the issue's 180 bytes (`printf 'the quick brown
  fox jumps over the lazy dog. %.0s' 1 2 3 4`). Fuzz `roundtrip`,
  `-runs=200`, wall per execution: **15.9 ms** (one run of the unmodified
  target); with the switch, compress alone 13.6 and 14.1 ms, compress and
  decode 16.4 and 16.7, all three legs 17.0 and 17.1 (the switch itself
  adds about 1.1 ms over the unmodified 15.9), so in that build compress
  is about 13.9 ms of 17.0, decode 2.7, writer 0.4 to 0.6. Release, the
  same three calls, a scratch crate depending on this one by path, 200
  calls three times: 329.8, 322.7, 322.4 us, so the issue's ratio, the
  unmodified 15.9 ms over those, reads **49x** (48.2 to 49.3). The
  like-for-like prior reading is S2-A199's **18.6x**, the same quantity (a
  `roundtrip` execution over release) on README bytes and a Xeon Platinum
  8573C: the fuzz side reads about the same, 15.9 ms against 15.7 to 18.2,
  and release fell from 0.91 ms (`compress` plus `decompress`) to about
  0.32 ms (the target's three calls), so the move to 49x is the moving
  denominator S2-A199 named. Profile of the compress leg, 9,822
  samples, all threads: libFuzzer's five compare hooks
  (`__sanitizer_cov_trace_const_cmp1`, `cmp8`, `const_cmp8`,
  `const_cmp4`, `cmp4`) are **57%** of them, before `ValueBitMap::AddValue`
  and the recent-compares table. By nearest `mothergod` frame,
  hook time charged to its caller, so these shares are inclusive of the
  57% and do not add to the remainder: `parse_rounds` 21.7%,
  `suffix_common_len` 9.8%, `Order1::entropy` 9.7%, `relax_rep_candidates`
  8.6%, `try_filled_vec::<u32>` 8.2%, `relax_match_candidate` 5.8%, the
  match finder's closure 4.0%, `extend_prices` 6.8% across two frames,
  `rank_by_delta` 2.5%; no frame passes a quarter. | Verdict: **accepted**
  as a reading; no frame, `FORMAT_VERSION` or ratio moves. What remains of
  the execution is the encoder's own compute under per-compare
  instrumentation, spread over the parse, the match search and the filter
  pick, with no fill or allocation left that stands out (`try_filled_vec`
  8.2% is the models' slot fills S2-A199 priced, and needs a zero-niche
  slot to go). The issue's bar, a ratio to release, falls as release
  gets faster. S2-A199's 7.6x is a different quantity, its probe's own:
  a scratch build with the fuzz flags (ASan, coverage, trace-compares)
  timed the compress leg alone, 6.6 to 6.8 ms against release `compress`,
  while this target's compress leg reads about 13.9 ms on another CPU and
  input, so probe and target differ by about 2x before any ratio; that
  entry does not say whether the runtime hooks were present. A build with
  the hooks stubbed would split instrumentation from the rest and price
  that 2x; whether removing work alone can meet the bar is open. The
  cause #2177 named, the 512 KiB `head` fill, is gone (#2225).
  **Not measured:** other CPU models, `-1`, `-2`, `-4`, inputs
  between 180 bytes and 512 (the target's cap, #1865), `frame_recipe` and
  `frame_mutate`, a build with the hooks stubbed to split instrumentation
  from the rest. `research/progress.jsonl` it484.

- S2-A207 | ACCEPTED | Charter #2131 candidate 3, a different `exp` under
  `squash` and the literal weight update: 64 steps per binade from a table
  and a cubic residual in place of a degree-7 series and a `2^k` loop,
  `FORMAT_VERSION` 27 to 28, ADR-0092. Hypothesis (S2-A205's open lead):
  `exp` runs about eight times a bit on `-4`'s walk (the mixer's `squash`
  and six weight updates, plus the literal's own `squash`), its range
  reduction divides and its `2^k` is a loop with a branch, so the same
  table idea cuts both times at an equal size. | Mechanism: `x = n s + r`
  with `s = ln(2) / 64`, `n` from a multiply by `64 / ln(2)` and
  `nearest`, `|r| <= s / 2`; `2^(n >> 6)` is an exponent field built from
  the bits, `2^((n & 63) / 64)` one load from a `static` evaluated at
  compile time, `e^r` three terms, first omitted `r^4 / 24` below 4e-11,
  against the old series' 2.5e-8. Entry 0 is exactly 1, so `exp(0)` is
  exactly 1. | Measured, main `a4db3af`, rustc 1.100.1, release, AMD EPYC
  7763 4 cores, `mothergod -4 -c` and `-d -c` through the CLI, user
  seconds, base and new interleaved. Corpus A: the first 524,288 bytes of
  `cat src/*.rs src/*/*.rs docs/*.md research/JOURNAL.md` at that commit
  (a local text sample, not Silesia, whose host answered 403 from this
  runner on 2026-12-20): frame **100,354 bytes on both**, encode 22.80 and
  23.37 s before, 21.96 and 22.19 after (**-4.4%**), decode 5.26, 5.27,
  5.28, 5.29, 5.40 before and 5.11, 5.05, 5.06, 5.10, 5.17 after
  (**-3.8%**). Corpus B: the first 524,288 bytes of main's release
  `mothergod` binary: frame **173,540 bytes on both**, encode 28.99, 29.04,
  29.67 before and 28.21, 28.31, 28.49 after (**-3.1%**), decode 5.39,
  5.40, 5.71 before and 5.27, 5.29, 5.32 after (**-3.8%**); every frame
  decoded back to its input. Accuracy: `exp` within 1e-9 relative of
  `f64::exp` over the clamped range, at every range-reduction tie and a
  0.001 sweep, and exactly 1 at zero; the test that pinned `exp` to the old
  implementation's bits is replaced by those two. Gates, `baseline_gate
  measure` on main then `delta` on the keeper: train mean **+0.000000**
  over 11 cases at the default level, **-0.000015** at `--level 4` (one case,
  `entropy_ladder_h1`, 0.00016 lower, none higher), sealed **+0.000000**
  over 2 cases at both. `speed`, three reads each, interleaved, 5.31,
  5.32, 5.35 to 5.30, 5.30, 5.46 fp steps a byte (the default level's walk
  is the integer one, and the last head read is noise: the medians are
  5.32 and 5.30). The coded stream of `cm_path`'s mixed-input pin
  keeps its length, 66,673 bytes, and its CRC moves. `baseline_gate pair
  <main's binary>`: `bench speed pair: head/base decode time 1.0029,
  median of 7 pairs, range 0.9930 to 1.0069, margin 4.0%
  (PAIR_NOISE_FLOOR): no reading (inside the margin) on AMD EPYC 7763
  64-Core Processor`, so no default-level speed is claimed (that walk is
  the integer one). `bump_fixtures`: 14 golden pairs re-recorded at equal
  lengths, 25 adversarial seeds re-stamped; `write` held 10 baseline cases
  at values below what main already measures, a drift this change did not
  make (its delta at the default level is zero). | Verdict: **accepted**
  as a cut that costs no bytes: `-4` encodes about 4% and decodes about 4%
  faster on these two samples at an equal size, for a table and a version
  bump that retires version 27 before any release (ADR-0063). It is a
  small part of a route: `exp` is a fraction of `stretch`'s share, and
  `-4` stays near 0.1 MB/s decode against the bar's 1. Open leads: the
  4096-entry `stretch` table over a quantized `p` (S2-A205), still needing
  its own ratio reading. | **Not measured:** Silesia and Canterbury at
  `-4`, a CPU other than this one, `-1` to `-3` encode time, what share of
  the cut is the divide and what is the `2^k` loop. `research/progress.jsonl`
  it485.
- S2-A208 | ACCEPTED | Charter #2131 candidate 3, `stretch` as an
  interpolated table: 128 nodes per binade of `q = min(p, 1 - p)` and a
  linear step in place of the divide and `ln`, `FORMAT_VERSION` 28 to 29,
  ADR-0093. Hypothesis (S2-A205's open lead, reshaped): `stretch` is still
  the largest share of `-4`'s walk after S2-A205 and S2-A207, about 22
  calls a bit, and most of what it costs is not the series but the divide
  and six `mul_add` calls, each an out-of-line libm `fma` because baseline
  x86-64 has no `fma` instruction (S2-R43 counts those leaves); a lookup
  with plain multiply and add keeps the size and cuts both times. |
  Mechanism: every caller clamps `p` to `[2^-12, 1 - 2^-12]`, so `q` spans
  eleven binades; the node index is the top bits of `q`'s bit pattern and
  the fraction its next 32, so there is no divide, no branch and no
  `fma`; the sign is `copysign` of `p - 1/2`, so oddness is exact. Nodes
  are `ln(q / (1 - q))` evaluated at compile time from the atanh series,
  each exact in `q` and `1 - q`; the line between two is within `h^2 / 8`
  of the curve, `3.1e-5` at 64 nodes and `7.8e-6` at 128, the contract
  `stretch` loses from `ln`'s 1e-12. `logistic::ln`, its table and its two
  accuracy tests are deleted with the only caller they had, `cm_path`'s
  clamping wrapper is deleted because `stretch` saturates itself, and
  `sse::MIN_PROBABILITY` is `STRETCH_FLOOR`. | Measured, main `2b8627e`,
  rustc 1.100.1, release, Intel Xeon Platinum 8573C 4 cores (a different
  model from S2-A205 and S2-A207), `mothergod -4 -c` and `-d -c` through
  the CLI, user seconds, base and new interleaved. Corpus A: the first
  524,288 bytes of `cat src/*.rs src/*/*.rs docs/*.md research/JOURNAL.md`
  at `2b8627e` (a local text sample, not Silesia, whose host answered 403
  to S2-A207's runner and was not retried): frame **100,419 bytes on
  both**, encode 24.15, 24.22 before and 16.45, 16.21 after (**-32%**),
  decode 5.70, 5.69, 5.69 before and 3.69, 3.68, 3.72 after (**-35%**).
  Corpus B: the first 524,288 bytes of main's release `mothergod` binary:
  frame **173,542 bytes on both**, encode 30.81, 30.79 before and 20.92,
  20.98 after (**-32%**), decode 5.77, 5.80, 5.83 before and 3.80, 3.81,
  3.81 after (**-34%**); both frames decode back to their input. Gates,
  `baseline_gate measure` on main then `delta` on the keeper: train mean
  **+0.000000** over 11 cases at the default level and at `--level 4`, every
  case identical, sealed **+0.000000** over 2 cases at both. `baseline_gate
  pair <main's gate binary>`: `bench speed pair: head/base decode time
  1.0007, median of 7 pairs, range 0.9998 to 1.0039, margin 4.0%
  (PAIR_NOISE_FLOOR): no reading (inside the margin) on INTEL(R)
  XEON(R) PLATINUM 8573C`, so no default-level speed is claimed (that
  walk is the integer one); `speed`, three reads each, 4.95, 4.96, 4.95
  to 4.96, 4.95, 4.96 fp steps a byte. `baseline_gate check` passes. Tries, in order:
  64 nodes per binade, train mean **+0.000015** at `--level 4` (one case
  one byte longer) and **+0.000029** at the default level (two cases one
  byte longer each), the same encode and decode times and frames equal
  to the byte on both samples, reverted for the policy's train rule, its
  bytes being single-byte noise of a `3.1e-5` perturbation (it486); 128
  nodes, the keeper (it487). | Verdict: **accepted** as a cut that costs no
  bytes: `-4` encodes about 32% and decodes about 35% faster on these two
  samples at an equal size, for an 11 KB table and a version bump that
  retires version 28 before any release (ADR-0063). It is a larger part of
  a route than S2-A205 or S2-A207 and still not the route: `-4` decodes
  near 0.14 MB/s on these samples against the bar's 1. | **Not measured:**
  Silesia and Canterbury at `-4`, a CPU other than this one, `-1` to `-3`
  encode time, whether the 11 KB table costs L1 hits to the context tables
  on a CPU with a smaller L1, 256 nodes per binade. `research/progress.jsonl`
  it486, it487.
- S2-A209 | ACCEPTED | Issue #1184 finish line step 2, first slice: a
  reading of the pinned total `Ir` per decoded byte that gates nothing.
  First written as S2-A205, which cites in #2245 mean; the `ln` table owns
  S2-A205.
  Hypothesis: `baseline_gate instructions`, `decode-once` under
  `valgrind --tool=callgrind --toggle-collect=mothergod::decompress` with
  `GLIBC_TUNABLES` pinned, prints one figure that repeats to a few parts
  per million on one runner, the unit S2-A196 found equal on two models. |
  Mechanism: the mode is the thread's 2026-12-19 repro as a command; the
  parent reads callgrind's `Collected :` total from stderr and divides by
  the gate cases' bytes, so no callgrind file is parsed (the choice the
  thread made, 2026-12-19 12:39). The child decodes each case once where
  `decode-seconds` decodes five times for a minimum, because an
  instruction count has none to find. | Measured, main `bc83038`
  (version 26) with this build, release, rustc 1.100.1, valgrind 3.26.0,
  glibc 2.43, AMD EPYC 7763 4 cores, the 11 `baseline::cases()` at 50,000
  bytes, 550,000 decoded bytes: **264,059,883** and **264,060,228**
  instructions, 480.11 per byte both runs; 345 apart (1.3e-6), 37 s a run
  wall. S2-A196's 1,441,7xx,xxx is five decodes at `0d19d5f`: 288.3M a
  decode, and this build reads 8.4% under it because seven `src/` commits
  between the two (`git log 0d19d5f..bc83038 -- src`) cut decode work, so
  the two do not compare as one series. | Verdict: **accepted**; a
  bench-only mode, no `src/`, frame or ratio change.
  Not finished: the gate still counts seconds. The swap needs `valgrind` on the `ratio` runner, a `.github/workflows/ci.yml`
  edit this seat cannot push, then `MAX_SLOWDOWN` from the instruction
  spread and both kernels deleted. **Not measured:** a second CPU model
  with this mode (S2-A196 read two with the recipe it automates), the
  `ratio` job's minutes with valgrind in it, a different glibc than 2.43
  (the runner image's libc is 0.6% of the total when pinned).
  `research/progress.jsonl` it479.
- S2-A210 | ACCEPTED | Charter #2131, capability patch: `baseline_gate
  pair --level <1-4>`. A `-4` decode speed claim had no driver line:
  `pair` timed the default level only, so S2-A205, S2-A207 and S2-A208
  each stated `-4`'s speed as hand-run CLI user seconds, the alternation
  #1978 retired for `-3`, and S2-A208's one `pair` line read the integer
  walk `-4` does not use. Hypothesis: the gate cases compressed at the
  level named time that level's decoder, and a base that cannot honour
  the level is refused rather than paired. | Mechanism:
  `speed::decode_seconds` takes the level and compresses through
  `compress_level`; `decode-seconds --level <1-4>` prints the level as
  the seconds line's last field (`... bytes at -4`); `pair --level` hands
  it to both children and refuses a reading at another level. A build
  from before this patch ignores the option and prints no level, which
  reads as the default, so an old base still pairs at `-3` and is refused
  at `-4` with both levels named. The report line opens with the level
  (`mothergod -4 head/base decode time ...`). | Measured, this build,
  release, rustc 1.100.1, AMD EPYC 9V74 4 cores: `decode-seconds --level
  4` read 2.915735478 s over the 11 `baseline::cases()`' 550,000 bytes,
  25 s wall a child, where the default level read 0.0299 s, so the level
  reaches the decoder timed. Against main `22e9bf2`'s build as base,
  `--level 4 --pairs 1` exits 1 with `timed mothergod -3 where the pair
  reads mothergod -4`, and the default level pairs: `bench speed pair:
  mothergod -3 head/base decode time 0.9921, median of 3 pairs, range
  0.9888 to 0.9962, margin 4.0% (PAIR_NOISE_FLOOR): no reading (inside
  the margin) on AMD EPYC 9V74 80-Core Processor`. This build against a
  copy of itself: `bench speed pair: mothergod -4 head/base decode time
  0.9999, median of 7 pairs, range 0.9933 to 1.0237, margin 4.0%
  (PAIR_NOISE_FLOOR): no reading (inside the margin) on AMD EPYC 9V74
  80-Core Processor`, about six minutes. | Verdict: **accepted**; bench
  only, no `src/`, frame or ratio change. The first `-4` claim a base
  can carry is one whose base is main after this patch. Profile of `-4`
  decode at `22e9bf2` on a 262,144-byte local text sample, `perf` flat,
  same CPU, for the next slice's choice: `Contexts::claim_nibble` 18.6%,
  the wire model's `refine_then_update` 17.0%, the calibration's
  `refine`, `position` and `update` 7.1%, 7.1% and 2.1%,
  `Contexts::update` 9.3%, `Contexts::map` with `stretch` 7.7%, libm
  `round` 3.7% (`Slot::update`). **Not measured:** the `-4` pair's
  layout spread across builds of one commit, the reading
  `PAIR_NOISE_FLOOR` rests on for `-3` (S2-A174, S2-A176); a CPU other
  than this one. `research/progress.jsonl` it488.
- S2-A211 | ACCEPTED | Charter #2131 candidate 3, the libm `round` in
  S2-A210's `-4` decode profile: `Slot::update`, the one rounding site on
  the walk that never adopted `round::nearest` (S2-A157, issue #1979).
  Hypothesis: on baseline x86-64 `f64::round` is an out-of-line call that
  spills the update's live values, and `nearest` gives the identical
  integer inline, so `-4` decodes faster with every frame bit for bit. |
  Mechanism: `nearest` in place of `round`, the float `min` replaced by an
  integer `clamp(0, max)`; the floor keeps the old saturating cast's zero
  for a negative scale, which `adapt` never produces. A test holds the
  update to the old formula as an oracle over every 127th probability unit
  at five counts and 200,000 random states, and a truncating mutant fails
  it. | Measured, main `cf694d1`, rustc 1.100.1, release, AMD EPYC 9V45 4
  cores. Binary: in main's `baseline_gate`, `Contexts::update` holds the
  one call through the GOT slot of `round`; in this build no call reaches
  it. `baseline_gate measure` on main then `delta` on this build, train
  mean **+0.000000** over 11 cases at the default level and at `--level 4`,
  sealed **+0.000000** over 2 cases at both; `baseline_gate check`: 13
  cases, output unchanged, decode speed within margin. `baseline_gate pair
  <main's gate binary> --level 4`: `bench speed pair: mothergod -4
  head/base decode time 0.9800, median of 7 pairs, range 0.9525 to 0.9943,
  margin 4.4% (this run's spread): no reading (inside the margin) on AMD
  EPYC 9V45 96-Core Processor`, so the slice claims no speed. | Verdict:
  **accepted** as work removed by construction: one libm call a slot
  update gone from the binary, the walk's rounding now in the one function
  that proves it, no frame, `FORMAT_VERSION` or ratio change. Of S2-A210's
  profile the large parts stand: `claim_nibble`, the wire model's
  `refine_then_update`, the calibration. A libm call remains in the
  calibration: `sse`'s interpolation is a `mul_add`, an out-of-line `fma`
  on this target (`src/logistic.rs` says so of `mul_add`), whose
  replacement moves bits and so the format; its share is not measured. |
  **Not measured:** a profile after the cut, a CPU other than this one, the
  default level (its walk is the integer one and has no `Slot`).
  `research/progress.jsonl` it489.
- S2-R55 | REJECTED | Charter #2131 candidate 3, the two parts of S2-A210's
  `-4` decode profile a cut can reach with no format change or a price
  first: `Contexts::claim_nibble`'s bucket loads and `sse`'s `mul_add`,
  the leftover S2-A211 names. Hypothesis: the 20 hashed tables, 64-byte
  buckets in four-way sets, `CONTEXTS << ORDER_BUCKET_BITS` buckets or
  80 MiB, make each claim a cache miss that main's early-exit loop
  serializes behind its branches, so reading every set before branching
  on any decodes faster bit for bit; and the out-of-line `fma` costs
  enough to be worth a format bump. | Mechanism and profile: main
  `1f59c69`, rustc 1.100.1, release, AMD EPYC 9V74 4 cores, `perf record
  -F 5000 -g` on `mothergod -d -c` of a 262,144-byte local text sample
  (the first bytes of `cat src/*.rs src/*/*.rs docs/*.md
  research/JOURNAL.md`, `-4` frame 53,199 bytes): `claim_nibble` 20.4%,
  the literal's `refine_then_update` with the whole node closure inlined
  17.1%, `Contexts::update` 11.1%, `Calibration::refine`'s closure 8.3%,
  `Contexts::map` with `stretch` 7.2%, `Logit::position` 6.7%, `fma`
  0.56%. 57% of `claim_nibble`'s samples sit on the branch that consumes
  the first way's check. The direct cut, `_mm_prefetch` of each set,
  does not compile: the intrinsic takes a raw pointer and needs an
  `unsafe` block, which the crate's `forbid(unsafe_code)` refuses, and
  that guard stays. Two safe tries and one ceiling, each frame equal to
  main's on the sample and decoded back to it. (1) Two passes: a
  branch-free owner search over all four ways of every set, then the
  evictions; `baseline_gate pair <main's gate binary> --level 4`: `bench
  speed pair: mothergod -4 head/base decode time 1.0011, median of 7
  pairs, range 0.9725 to 1.0162, margin 4.5% (this run's spread): no
  reading (inside the margin) on AMD EPYC 9V74 80-Core Processor`. It
  loads all four lines of a set where main stops at the owner. (2) Only
  way 0's check of every set in the branch-free pass, then main's claim
  for the rest, so the lines touched are main's: `bench speed pair:
  mothergod -4 head/base decode time 0.9827, median of 7 pairs, range
  0.9607 to 1.0085, margin 5.0% (this run's spread): no reading (inside
  the margin) on AMD EPYC 9V74 80-Core Processor`. Arithmetic on the
  profile: 262,144 bytes, two nibbles, 20 contexts are 10.5M claims in
  about 0.30 s of `claim_nibble`, about 28 ns a claim. That is an average
  over all 20 tables, whose low orders are small enough to stay in cache,
  so it fits overlapped DRAM misses and serialized cache hits alike, and
  57% of samples on the first way's check is what a stalled load looks
  like; whether main's misses overlap is not measured. A
  diagnostic, hand-run and not a speed claim: main's binary under
  `GLIBC_TUNABLES=glibc.malloc.hugetlb=1` read 1.41, 1.41, 1.42 user
  seconds against 1.47, 1.48, 1.45 without, so TLB walks are a small part
  and a library cannot ask for huge pages without `libc` anyway. (3) The
  ceiling of S2-A211's leftover: `Table::interpolate` as a plain multiply
  and add, which moves bits and would be a format change: train mean
  **+0.000000** over 11 cases at `--level 4` (`baseline_gate measure` on
  main, `delta` on the try), and `bench speed pair: mothergod -4
  head/base decode time 0.9962, median of 7 pairs, range 0.9663 to 1.0567,
  margin 9.4% (this run's spread): no reading (inside the margin) on AMD
  EPYC 9V74 80-Core Processor`; `speed`, three reads each, 5.31, 5.28,
  5.29 to 5.25, 5.25, 5.24 fp steps a byte, so `decode_cost_delta`
  -0.04 is the change in the median of three. (1) and (2) carry no
  `decode_cost_delta` on purpose: their frames are main's, and
  research/README.md asks for it only on a kept slice that changes what
  `decode` does. | Verdict: **rejected**, no code. (1) and (2) add a pass
  for no reading, which is entanglement and not work removed. What they
  show is a bound: a bit-identical reordering of the claim gains less
  than 4.5% and 5.0% on this host, and nothing about another CPU. Why
  `claim_nibble` costs what it does, overlapped misses or serialized
  ones, remains to be tested, so a loop-shape cut is not closed. (3)
  shows `fma` at 0.56% of samples and no reading at a 9.4% margin, so on
  this host it does not pay for a version bump. | **Not measured:**
  encode; Silesia and Canterbury; a CPU other than this one; this host's
  miss latency and whether `claim_nibble`'s misses overlap; try (3)'s
  sealed delta and its default-level delta, being no keeper.
  `research/progress.jsonl` it490 to it492.
- S2-A212 | ACCEPTED | Charter #2131, S2-R53's lead (1): `-4`'s literal
  input swapped, not dropped. Hypothesis: the six-expert floating-point
  literal walk (`Literal::walk_logit_sse`) that drives `CmPath`'s bit tree
  and feeds its first mixer input is about a fifth of `-4`'s time, and
  `BitMix`, the integer walk every `Lz` literal codes through since
  version 23 (S2-A177), keeps the order-1 view the twenty hashed contexts
  lack, so `-4` encodes and decodes over 10% faster at a train and sealed
  cost under the 0.66% S2-R53 read for dropping the input. | Mechanism:
  `CmPath` holds a fresh `BitMix` and walks each byte with it; the mixer's
  first input is `stretch` of its 24-bit fixed-point probability divided
  by `2^24`, exact. A fresh mixer still weighs that input 1 and every other
  0. `FORMAT_VERSION` 29 to 30, ADR-0094, version 29 retired under
  ADR-0063. | Measured, main `754f3f6`, rustc 1.100.1, release, AMD EPYC
  9V45 4 cores. `baseline_gate measure` on main then `delta` on this
  build at `--level 4`: train mean **-0.000567** over 11 cases
  (`interleaved_audio16` -0.016000, `x86_dense_code` +0.006400,
  `sqlite_like_records` +0.003840, `base64_wrapped` +0.000960, the rest
  within 0.0013); sealed **-0.022320** over 2 cases, `gradient_image`
  -0.044960, `access_log` +0.000320 (2 bytes). Default level train and
  sealed **+0.000000**, as it must be: `Lz` frames do not touch `CmPath`.
  `baseline_gate pair <main's gate binary> --level 4`: `bench speed pair:
  mothergod -4 head/base decode time 0.8464, median of 7 pairs, range
  0.8324 to 0.8632, margin 4.0% (PAIR_NOISE_FLOOR): head decode time
  -15.4% on AMD EPYC 9V45 96-Core Processor`. `speed`, three reads each,
  5.01, 5.02, 5.06 to 5.05, 5.02, 5.07 fp steps a byte, the default level's
  walk, unchanged. `baseline_gate check`: 13 cases, no regression, output
  unchanged. Encode, the session's clock, `mothergod -4 -c`, user seconds,
  base and new alternated, three rounds: the first 262,144 bytes of `cat
  src/*.rs src/*/*.rs docs/*.md research/JOURNAL.md` at `754f3f6`, 5.87,
  5.89, 5.66 to **4.87, 4.75, 4.81** (-17%), frame 53,204 to 53,604 bytes
  (+0.75%); the first 524,288 bytes of main's release `mothergod`, 15.17,
  15.81, 15.60 to **13.08, 13.65, 13.68** (-13%), frame 176,678 to 178,009
  (+0.75%). Peak RSS of `-4` decode on the text sample 135,828 to 127,100
  KiB. Silesia, read for the charter's bar and not for the verdict, `xml`,
  `dickens`, `ooffice`, `mr`, `sao`, `osdb` and `x-ray` at the
  `bench/corpus.toml` pins (SHA-256 checked), one 1 MiB slice each from the
  file's midpoint rounded down to 4096, as S2-R53 cut them, `mothergod
  -4`: `xml` 18,340 to 18,396 (+0.31%), `dickens` 252,168 to 252,576
  (+0.16%), `ooffice` 353,633 to 355,535 (+0.54%), `mr` 241,390 to
  241,259 (-0.05%), `sao` 565,842 to 566,103 (+0.05%), `osdb` 250,607 to
  252,133 (+0.61%), `x-ray` 479,138 to 478,807 (-0.07%); 2,161,118 to
  **2,164,809** bytes (+0.17%). Every new frame decodes back to its input.
  | Verdict: **accepted**, the corpus policy's rule met on the means as
  S2-A181 read it: train and sealed means both fall, and `access_log`
  rises 2 bytes. The trade sits on text and program code, about +0.75% on
  the two local samples and +0.17% on the Silesia slices, against about
  15% of decode time and 13% to 17% of encode time. The `Cm` model and the
  `Lz` literal stream now share one literal model. `Literal::walk_logit_sse`
  and `SurpriseLogisticMix` have no frame left that codes through them,
  and their removal is its own slice. `-4` stays far from the bar. |
  **Not measured:** whole Silesia and Canterbury files; decode time on the
  Silesia slices; a CPU other than this one; whether order 1 as a hashed
  context now prices differently than S2-A150 read against the old
  literal model. `research/progress.jsonl` it493.
- S2-A213 | ACCEPTED | Charter #2131, S2-A212's named follow-up (issue
  #2260): the six-expert literal model deleted once no frame coded through
  it, and the literal pairing driver's champion repointed at `BitMix`.
  Hypothesis: `Literal`, `SurpriseLogisticMix` and everything only they
  reached are dead on every wire path since version 30, so deleting them
  moves no frame. | Mechanism: deleted with their tests: the two types,
  `bittree`'s calibrated cumulative walk (`walk_nodes`, `sse_context`,
  `ideal_cost_bits_sse`), the linear-spaced `sse::Sse` and
  `refine_then_update`, `Rate` and `rescale_bank`, and `Context`'s
  `position` and `word_hash`, which only the alignment and word experts
  read, so `Context::after_copy` no longer folds a hash over every copied
  byte. The vendored `exp` moved to `logistic` beside `squash`, its one
  caller. `literal_pairing::champion` prices through `BitMix`, and the
  driver's pricers take `(Context, u8)` with their model in the closure.
  `bit_mix_rate`'s six-expert pairing left with its champion; the lanes
  pairing stays. `decode_profile` lost the rules and the two stages only
  deleted functions fed. | Measured, main `f25bb7f`, rustc 1.100.1,
  release, AMD EPYC 9V45 4 cores, `baseline_gate measure` on main then
  `delta` on this build: train mean **+0.000000** over 11 cases at the
  default level and at `--level 4`, every case unchanged; sealed
  **+0.000000** over 2 cases at both. `baseline_gate check`: 13 cases, no
  regression, output unchanged. `baseline_gate pair <main's gate binary>`:
  `bench speed pair: mothergod -3 head/base decode time 0.9708, median of 7
  pairs, range 0.9369 to 0.9769, margin 4.3% (this run's spread): no
  reading (inside the margin) on AMD EPYC 9V45 96-Core Processor`, so no
  speed is claimed. | Verdict: **accepted** as work removed by
  construction, no frame, `FORMAT_VERSION` or ratio change. Consequence
  for comparison: a literal candidate priced from here is priced against
  `BitMix`'s ideal cost, and the S2-A1xx literal pairings against the
  six-expert model's, so the two series do not compare. | **Not
  measured:** `-4` decode time; a CPU other than this one.
  `research/progress.jsonl` it494.
- S2-R56 | REJECTED | Charter #2131 candidate 2, block-split streams
  decoded in parallel, priced on the whole of Silesia. Hypothesis: `-4`
  frames cut shorter than `BLOCK_LEN`'s 16 MiB and decoded four at a time
  buy the about 4x on decode the bar still needs, inside its size slack. |
  Mechanism: a measurement, no code. Every Silesia file at the
  `bench/corpus.toml` pins (SHA-256 checked), cut by `split -b` into 16, 8
  and 4 MiB pieces, each piece one `mothergod -4 -c` run, so one stream
  with its own frame, the shape a shorter `BLOCK_LEN` would write; main
  `8ea1e13`, version 30, rustc 1.100.1, release, AMD EPYC 9V74 4 cores.
  Bytes, the whole file as `-4` writes it today, against 8 and 4 MiB
  pieces summed:

  | file | input | whole | 8 MiB | 4 MiB |
  |---|---|---|---|---|
  | dickens | 10,192,446 | 2,270,551 | 2,296,051 (+1.12%) | 2,318,982 (+2.13%) |
  | mozilla | 51,220,480 | 11,945,153 | 12,003,666 (+0.49%) | 12,104,977 (+1.34%) |
  | mr | 9,970,564 | 2,162,637 | 2,169,407 (+0.31%) | 2,180,001 (+0.80%) |
  | nci | 33,553,445 | 1,339,815 | 1,345,824 (+0.45%) | 1,354,489 (+1.10%) |
  | ooffice | 6,152,192 | 1,868,543 | one piece | 1,889,280 (+1.11%) |
  | osdb | 10,085,684 | 2,248,178 | 2,272,905 (+1.10%) | 2,301,374 (+2.37%) |
  | reymont | 6,627,202 | 934,364 | one piece | 954,481 (+2.15%) |
  | samba | 21,606,400 | 3,312,539 | 3,322,922 (+0.31%) | 3,364,968 (+1.58%) |
  | sao | 7,251,944 | 3,827,419 | one piece | 3,840,992 (+0.35%) |
  | webster | 41,458,703 | 6,524,704 | 6,638,832 (+1.75%) | 6,835,632 (+4.77%) |
  | x-ray | 8,474,240 | 3,670,634 | 3,670,460 (-0.00%) | 3,669,143 (-0.04%) |
  | xml | 5,345,280 | 358,203 | one piece | 348,638 (-2.67%) |
  | total | 211,938,580 | 40,462,740 | 40,708,596 (+0.61%) | 41,162,957 (+1.73%) |

  Aggregate **1.527338** b/B whole, 1.536619 at 8 MiB, **1.553769** at 4
  MiB. The 16 MiB pieces of the four files over 16 MiB sum to the
  whole-file stream byte for byte, because `compress` already cuts there
  (S2-A116): today's `-4` streams are block-split, and what is serial is
  `decompress_bounded`'s frame loop. Webster, dictionary-ordered, pays
  most, as in S2-A116; `xml` at 4 MiB comes out smaller, a restart
  helping where the statistics drift. Decode concurrency, a diagnostic,
  hand-run and not a speed claim: four 1 MiB slices at offset 4 MiB of
  `samba`, `nci`, `mozilla` and `webster`, each a `-4` stream decoded back
  to its input under `cmp`; three rounds, one after another 18.21, 18.14,
  18.19 s, two at a time 10.26, 10.45, 10.66 s, four at a time 7.80, 7.81,
  7.76 s. Alone they take 5.62, 3.47, 4.91 and 5.07 s, so four at once run
  each decode about 1.39x slower than alone (7.8 s against the slowest's
  5.62), and two at once read no slowdown. Arithmetic on those parts, not
  a measurement: four workers taking each file's frames in order, time
  proportional to bytes, lift Silesia's aggregate decode rate 1.62x at 16
  MiB, 1.95x at 8 MiB, 2.77x at 4 MiB and 3.50x at 2 MiB; with the 1.39x
  applied to every file of three frames or more, 1.47x, 1.65x, 2.13x and
  2.52x. | Verdict: **rejected** as the route. The four slices decode at
  0.23 MB/s, about 4.3x under the bar, and 4 MiB blocks reach 2.1x to 2.8x
  for +1.73% of size; even 2 MiB at its time-follows-bytes ceiling falls
  short. It is a factor of a route, multiplying whatever per-byte cut
  lands, and its first slice costs nothing on the wire: frames already
  decode independently (ADR-0067), so running today's 16 MiB frames
  concurrently is a decoder-only change at no size and no
  `FORMAT_VERSION` bump (#2266), and a shorter `-4` block is an
  encoder-only choice priced by the table above. Each concurrent `-4`
  decode holds its own model, about 127 MB (S2-A212's RSS), so the thread
  count is a constant memory multiple. | **Not measured:** 2 MiB pieces,
  cut for the session's clock; a threaded decoder, this being processes;
  Canterbury; a CPU other than this one; whether the 1.39x is memory
  bandwidth or the shared 32 MiB L3; per-byte decode time per file, which
  the four slices put at 3.5 to 5.6 s a MiB, so time-follows-bytes is an
  approximation. `research/progress.jsonl` it495.
- S2-A214 | ACCEPTED | Charter #2131 candidate 2, S2-R56's free slice
  (issue #2266): the frames of one stream decoded concurrently by
  `decompress_bounded`, no format or encoder change. Hypothesis: a stream
  `compress` cut into 16 MiB frames decodes in a fraction of the serial
  time, because each frame restarts its models (ADR-0067) and nothing but
  the frame loop was serial. | Mechanism: frames are split and admitted by
  the `Budget` in batches of up to four (`MAX_CONCURRENT_DECODES`), as the
  serial loop did, before any decode. A batch with two or more coded frames
  declaring at least 64 KiB (`CONCURRENT_MIN_OUTPUT`) decodes on `fan_out`
  threads, at most one per core, each taking the next frame off an atomic
  counter into its own slot; the outputs append in frame order, so the
  first error is the one a serial decode meets, and a split or budget
  error after the batch waits for the batch's decode errors. Any other
  batch decodes on the calling thread and starts none, so a one-frame
  stream allocates only what its decode does. The threshold is measured
  here: a thread start and join cost about 32 us, a tiny `Lz` frame's
  decode 0.2 us, so a `cat` of small frames spawning threads would run
  about 500x slower. `decompress_to_writer`, and so the CLI, is unchanged.
  | Measured, main `5635234`, rustc 1.100.1, release, AMD EPYC 7763 4
  cores, the four Silesia files over 16 MiB at the `bench/corpus.toml`
  pins (SHA-256 checked), each compressed once by main's library, then
  decoded by `mothergod::decompress` under main's build and this one, two
  interleaved rounds of three decodes each, every output compared with
  its file. Seconds, the median of each round's three:

  | file | frames | `-3` main | `-3` this | `-1` main | `-1` this |
  |---|---|---|---|---|---|
  | mozilla | 4 | 2.181, 2.199 | 1.269, 1.236 | 3.015, 3.000 | 1.363, 1.362 |
  | webster | 3 | 0.806, 0.788 | 0.402, 0.397 | 0.742, 0.732 | 0.373, 0.375 |
  | nci | 2 | 0.282, 0.281 | 0.144, 0.145 | 0.401, 0.399 | 0.203, 0.197 |
  | samba | 2 | 0.554, 0.553 | 0.482, 0.483 | 0.537, 0.538 | 0.480, 0.480 |

  The four together decode **1.66x to 1.69x** faster at `-3` and 1.99x
  to 2.02x at `-1`. samba gains least because its second frame is 4.6
  MiB, so the first frame alone sets the time; nci, two frames of 16 MiB,
  is near its 2x ceiling. Peak RSS of the `mozilla`
  `-3` decode, the probe process holding the file and its stream too:
  134,520 KiB main, 134,336 KiB this build, so an `Lz` decode's model adds
  nothing visible at four. `baseline_gate check`: 13 cases, no
  regression, output unchanged; its decode cost reads medians 7.30 main
  and 7.50 this build over 4 and 5 alternating runs, ranges 7.22 to 7.50
  and 7.10 to 7.73, overlapping. `baseline_gate pair <main's gate
  binary>` on the one-frame cases: `bench speed pair: mothergod -3
  head/base decode time 0.9957, median of 7 pairs, range 0.9852 to
  1.0027, margin 4.0% (PAIR_NOISE_FLOOR): no reading (inside the
  margin)`, so the one-frame path costs nothing measurable.
  `concurrent_decode_is_the_serial_decode`
  checks the output and the first error against the serial loop over
  streams drawn from good, corrupt, damaged, `Stored` and truncated frames
  with tight bounds, and fails on each of three mutants: the merge
  reversed, the end error reported before the batch's, and the threaded
  path keeping one frame. | Verdict: **accepted**, decoder only, every
  frame unchanged. The Silesia files under 16 MiB are one frame and
  decode as before by construction, and so does all of Canterbury. |
  **Not measured:** `-4`, whose four files take about 2.5 hours to
  encode; there each concurrent decode holds about 127 MB (S2-A212), so
  four add about 380 MB over a serial decode, arithmetic and not a
  reading, and S2-R56's 1.39x contention applies. Also not measured:
  Silesia's aggregate rate, which the next report pass reads; a CPU
  other than this one; why `mozilla`, three frames of 16 MiB and one of
  0.85 MiB, gains 1.8x of about 3x at `-3`, whether unequal frame costs
  or shared cache.
  `research/progress.jsonl` it496.
- S2-A215 | ACCEPTED | Issue #2271 item 1, M9: `decompress_to_writer`,
  and so `mothergod -d`, decodes a stream's frames concurrently, as
  `decompress_bounded` has since S2-A214, no format or encoder change.
  Hypothesis: the CLI's serial frame loop was the only reason a user of
  the binary got none of S2-A214's gain, and a bounded look-ahead buys it
  without giving up the streaming bound on any frame `compress` writes. |
  Mechanism: the same `Batch` of up to four admitted frames. The first
  frame streams onto the writer on the calling thread, as the serial loop
  wrote it; each later frame that is coded and declares 64 KiB to 16 MiB
  (`Frame::decodes_ahead`, `BLOCK_LEN` the cap) decodes whole on a helper
  thread meanwhile, and once the first ends the rest are written in frame
  order. The cap is the memory bound: a hostile frame declaring up to
  `codec::MAX_DECODED_LEN` streams in its turn, so the look-ahead holds at
  most three 16 MiB outputs and their decode state. A frame decoded ahead
  that failed is written again by the serial path, so the partial output
  and the error are the serial loop's by construction, at the cost of one
  more decode of the stream's last frame. | Measured, main `d3b2974`,
  rustc 1.101.0, release, Intel Xeon Platinum 8573C 4 cores: 64 MiB of
  system binaries (`cat /usr/bin/* /usr/lib/x86_64-linux-gnu/*.so* |
  head -c 64MiB`, the runner image of 2026-12-24), compressed once at
  `-3` by main's CLI to 17,188,880 bytes, four frames, decoded by
  `mothergod -d -c` under main's build and this one, three interleaved
  runs, `/usr/bin/time`: main 2.34, 2.35, 2.36 s and 36,336 to 36,476
  KiB peak; this build 0.95, 0.97, 0.96 s and 86,100 to 86,224 KiB,
  **2.45x** faster for 49,748 KiB more, about three 16 MiB outputs. Both outputs
  `cmp`-identical to the input. `memory-check` on this build: decode peak
  54,992 KiB on zeros (256 MiB plus one byte, 17 frames) and 52,296 KiB
  on its words input, the 1 GiB bound unchanged. `baseline_gate check`:
  13 cases, no regression, output unchanged.
  `concurrent_write_is_the_serial_write` checks the written bytes and the
  first error against the serial loop over the S2-A214 pool with tight
  bounds, and fails when a failed look-ahead frame returns its error
  without the serial rewrite. | Verdict: **accepted**, decoder only. |
  **Not measured:** `-4`, where each frame decoded ahead adds about
  127 MB of model (S2-A212); Silesia, whose next report pass times
  `decompress`, not the CLI; why the CLI gains 2.45x on four frames where
  S2-A214's `decompress` gains 1.8x on `mozilla`, a different input and
  CPU, whether the streamed first frame or the absent output merge.
  `research/progress.jsonl` it497.
- S2-R57 | REJECTED | Charter #2273, M9: `-3` frames cut at 8 or 4 MiB
  instead of `BLOCK_LEN`'s 16 MiB, so that S2-A214's concurrent decode
  reaches the eight Silesia files that are one frame today. Hypothesis:
  a size exists where rung 1 holds on both finals and Silesia's decode
  share of xz -9e reads 0.5 or more; keep rule the charter's, written
  before the numbers. | Mechanism: a measurement, no code kept. A scratch
  child of `field`'s instrument cut each file into pieces of the frame
  length, ran `mothergod::compress_level` at `-3` on each and
  concatenated the streams, the stream a shorter `BLOCK_LEN` writes;
  `mothergod::decompress` decoded it in a second process, checked equal
  to the file. Rows: that cut at 16, 8 and 4 MiB, `compress -3` itself,
  and `xz -9e` (as `field` runs it, and with `-T0` and `-T1`) and
  `zstd -19`, every process one at a time, two rounds, each process's
  quicker time kept (`FieldPoint::faster`), aggregated and shared by
  `frontier::Row::aggregate` and `speed_shares`. Main `fd98572`,
  version 30, rustc 1.101.0, release, AMD EPYC 9V74, 4 logical cores on
  2 physical, xz 5.8.3, zstd 1.6.0, both finals at the
  `bench/corpus.toml` pins (SHA-256 checked). Silesia:

  | row | bytes | b/B | decode MB/s | decode share | encode MB/s | peak KiB |
  |---|---|---|---|---|---|---|
  | `compress -3` | 52,597,032 | 1.985369 | 49.691 | 0.411 | 1.568 | 930,848 |
  | cut at 16 MiB | 52,597,032 | 1.985369 | 48.623 | 0.402 | 1.677 | 907,072 |
  | cut at 8 MiB | 52,922,153 | 1.997641 | 51.267 | 0.424 | 1.633 | 494,200 |
  | cut at 4 MiB | 53,394,924 | 2.015487 | 59.721 | 0.494 | 1.410 | 290,184 |
  | `zstd -19` | 52,895,306 | 1.996628 | 590.623 | 4.881 | 2.611 | 146,184 |
  | `xz -9e` | 48,456,100 | 1.829062 | 121.007 | 1.000 | 1.991 | 581,724 |

  Each round alone reads the cut's decode share at 0.411 and 0.409 (16
  MiB), 0.434 and 0.434 (8 MiB), **0.506 and 0.507** (4 MiB); the table's
  lower figures are the two rounds folded, xz's quicker time included.
  The 16 MiB cut writes `compress`'s bytes file for file, so the
  instrument is the codec's. Seconds to decode, folded, with each cut's
  frame count and its bytes against 16 MiB:

  | file | frames | 16 MiB | 8 MiB | 4 MiB | xz -9e | 8 MiB bytes | 4 MiB bytes |
  |---|---|---|---|---|---|---|---|
  | dickens | 1, 2, 3 | 0.212 | 0.177 | 0.119 | 0.077 | +1.48% | +3.23% |
  | mozilla | 4, 7, 13 | 1.116 | 1.113 | 1.070 | 0.496 | +0.64% | +1.39% |
  | mr | 1, 2, 3 | 0.286 | 0.244 | 0.203 | 0.107 | -2.30% | -7.89% |
  | nci | 2, 4, 8 | 0.159 | 0.132 | 0.139 | 0.093 | +1.37% | +2.96% |
  | ooffice | 1, 1, 2 | 0.241 | 0.240 | 0.178 | 0.082 | 0 | +1.01% |
  | osdb | 1, 2, 3 | 0.389 | 0.332 | 0.204 | 0.095 | +1.11% | +2.34% |
  | reymont | 1, 1, 2 | 0.104 | 0.103 | 0.069 | 0.041 | 0 | +3.02% |
  | samba | 2, 3, 6 | 0.434 | 0.358 | 0.357 | 0.129 | +0.42% | +2.24% |
  | sao | 1, 1, 2 | 0.650 | 0.652 | 0.391 | 0.126 | 0 | +0.34% |
  | webster | 3, 5, 10 | 0.385 | 0.406 | 0.356 | 0.317 | +2.01% | +4.86% |
  | x-ray | 1, 2, 3 | 0.334 | 0.328 | 0.428 | 0.170 | 0 | -0.00% |
  | xml | 1, 1, 2 | 0.050 | 0.051 | 0.035 | 0.020 | 0 | +0.01% |

  Two walls. Ratio: `-3` sits 0.011 b/B under `zstd -19` on Silesia, and
  the 8 MiB cut spends 0.012 of it, so rung 1 fails by 0.05%; 4 MiB
  spends 0.030 and fails by 0.94%. Cores: the files already split gain
  next to nothing from more frames, `mozilla` 1.116 s at four frames and
  1.070 s at thirteen, `webster` 0.385 and 0.356, so two physical cores
  are the ceiling and the 4 MiB share comes mostly from the files that
  were one frame, 0.64 of its 0.81 s saved. Canterbury: every file is under 4 MiB, so each cut writes
  `compress`'s 475,401 bytes, 1.353077 b/B against `zstd -19`'s 1.469332,
  and decodes at 0.562 to 0.568 of xz -9e's rate, as today. xz's threads:
  the default writes `-T0`'s bytes, and neither `-T0` (1.007) nor `-T1`
  (0.998) moves its Silesia decode past the rounds' spread; xz's man page
  puts the threaded block at three times the 64 MiB dictionary, over
  every Silesia file. Encode: the cut runs its pieces one after another,
  each spending both encode workers on its trials, where `compress` runs
  two blocks at once, so its rates compare only among the cuts; the
  encode peak follows the piece, 4 MiB holding a third of 16 MiB's. The
  decode peak stays at 84,808 to 87,136 KiB in every row. | Verdict:
  **rejected**, no size passes. The best share is 4 MiB's, 0.494 folded
  and 0.506 to 0.507 per round, at +1.52% of Silesia's size and 0.94%
  over `zstd -19`; the best that holds rung 1 is today's 16 MiB, 0.40 to
  0.41 on this runner class against the published 0.275 that predates
  #2270. The measured ceiling of the route goes to #2183. | **Not
  measured:** 2 MiB, which pays more than 4 MiB's ratio, already over
  rung 1; a runner with more than 2 physical cores; the CLI, whose
  look-ahead (S2-A215) differs from `decompress`'s batches; why `x-ray`
  decodes slower in three frames than in one; encode through
  `write::Encoder` at a shorter block, which no public API reaches.
  `research/progress.jsonl` it498.
- S2-R58 | REJECTED | Charter #2131 candidate 5, a BWT front end with a
  context-mixing back end, read first as a ceiling: the class's two
  public members built here, at blocks spanning each whole file, on both
  finals. Hypothesis: bsc `-e2` or bzip3, the class's strongest public
  members, reaches the bar's size, 10% under xz -9e on each final
  (1.6462 b/B on Silesia, 1.2633 on Canterbury), at 1 MB/s or more both
  ways, so the route's cost is engineering a back end the class already
  carries. | Mechanism: a
  measurement, no code. `field::measure_processes` (the instrument of
  `frontier_section`) driven by a scratch binary, deleted with its one
  `pub` edit to `field.rs`; one process at a time on stdin, GNU `time -f
  %M`, every decode equal to its input. main `fd98572`, version 30,
  rustc 1.101.0, AMD EPYC 9V74 4 cores, one runner, one timing per row;
  the four whole-file rows of each corpus were run a second time and
  read byte-identical sizes. Tools built from source: bsc 3.4.1
  (libbsc `6542faa`), no OpenMP, native compilation off, through a `/tmp`
  shell wrapper that copies stdin to a temp file and the output back,
  both inside the timed process; bzip3 1.5.3 (`53984ef`), CMake Release,
  native off, one thread. `-e2` is bsc's adaptive QLFC coder, `p` turns
  off its LZP and other preprocessing, `s` adds segmentation and `r`
  structured reordering; `-b2047` and bzip3's `-b 64` hold every file in
  one block (`mozilla`, 48.8 MiB, is the largest). xz 5.8.3 `-9e` and
  bzip3 `-b 16` reproduce S2-A203's sizes to the byte. Silesia,
  211,938,580 bytes:

  | row | bytes | b/B | vs xz -9e | encode MB/s | decode MB/s | peak MiB |
  |---|---|---|---|---|---|---|
  | xz -9e | 48,456,100 | 1.8291 | 0 | 2.002 | 120.696 | 567.9 |
  | bsc `-b25e1` (default) | 47,428,196 | 1.7903 | -2.12% | 27.143 | 39.164 | 136.8 |
  | bsc `-b2047e2` | 46,536,916 | 1.7566 | -3.96% | 19.714 | 22.181 | 231.5 |
  | bsc `-b2047e2p` | 46,635,908 | 1.7604 | -3.76% | 19.849 | 22.409 | 249.7 |
  | bsc `-b2047e2sr` | 46,859,995 | 1.7688 | -3.29% | 16.365 | 22.384 | 231.8 |
  | bzip3 `-b 16` | 46,929,960 | 1.7715 | -3.15% | 12.811 | 11.795 | 100.4 |
  | bzip3 `-b 64` | **46,426,530** | **1.7525** | -4.19% | 11.672 | 10.263 | 358.3 |
  | best of the three bsc `-b2047` rows and bzip3 `-b 64`, per file | 46,129,111 | 1.7412 | -4.80% | | | |

  A second session rebuilt both tools at those commits (bsc by CMake
  without OpenMP or native code, bzip3 by `gcc -O2` on its two sources)
  and read every size of the three bsc `-b2047` rows, both bzip3 rows
  and the per-file row to the byte, bsc on file arguments rather than
  the wrapper; adding bzip3 `-b 16` to the per-file set moves no byte.

  Canterbury, 2,810,784 bytes, every file under 16 MiB, so bzip3's
  block size moves no byte (`-b 64` and `-b 511` read 459,337 too):

  | row | bytes | b/B | vs xz -9e | encode MB/s | decode MB/s | peak MiB |
  |---|---|---|---|---|---|---|
  | xz -9e | 493,168 | 1.4036 | 0 | 1.879 | 68.356 | 45.1 |
  | bsc `-b25e1` (default) | 494,208 | 1.4066 | +0.21% | 14.466 | 16.803 | 9.3 |
  | bsc `-b2047e2` | 457,620 | 1.3025 | -7.21% | 12.526 | 13.272 | 9.2 |
  | bsc `-b2047e2p` | 456,962 | 1.3006 | -7.34% | 12.892 | 13.477 | 9.3 |
  | bsc `-b2047e2sr` | **456,502** | **1.2993** | -7.43% | 10.599 | 13.129 | 8.7 |
  | bzip3 `-b 16` | 459,337 | 1.3074 | -6.86% | 5.284 | 5.357 | 70.1 |
  | best of the three bsc `-b2047` rows and bzip3 `-b 64`, per file | 454,689 | 1.2941 | -7.80% | | | |

  Per Silesia file, the best block-sorting size against `-4`'s whole-file
  bytes in S2-R56 (version 30, whose total is the published 1.527338):
  smaller on `nci` -9.77%, `mr` -1.97%, `dickens` -1.61%, `osdb` -1.30%,
  `webster` -1.19% and `x-ray` -0.37%; larger on `mozilla` +32.55%,
  `ooffice` +32.35%, `sao` +22.10%, `samba` +18.03%, `reymont` +4.93% and
  `xml` +4.17%. | Verdict: **rejected** for bsc and bzip3, not for the
  class. Rate is not these tools' binding axis: on one core every `-e2`
  row clears 1 MB/s by 10x or more, and bzip3 by 5x. Size is: the
  per-file best of these tools sits **5.78% over the bar on Silesia**
  and 2.44% over it on Canterbury, and 14.0% and 23.2% over `-4`'s
  published 1.527338 and 1.050719 (the report pass of
  2026-12-24T07:23:20Z). They lose where the input is code and mixed
  binary (`mozilla`, `ooffice`, `samba`, `sao`) and win on text and
  records; why is not measured. The unspent rate is the open variant: a
  heavier context-mixing back end over the BWT may spend it on size, and
  nothing here measures that. A run of that variant reaches the bar at
  or under 1.6462 b/B on Silesia and 1.2633 on Canterbury: 5.46% and
  2.38% under the per-file rows above, 6.07% under bzip3 `-b 64` on
  Silesia. Arithmetic on the per-file lines, not a
  measurement: `-4` with each file coded by whichever is smaller comes to
  40,132,432 bytes, 1.514870 b/B, -0.82% against `-4`, with 46.3% of
  Silesia's bytes still on the context-mixing path; if those decode at
  `-4`'s rate and the rest in negligible time, the aggregate rate rises
  at most 2.16x, under the bar's need on decode and encode both, so a
  per-frame choice is a factor of a route like S2-R56's, not a route. |
  **Not measured:** mothergod's own model as the back end over a BWT;
  bcm and other members of the class, not built; bsc's sort transform
  (`-m3` to `-m8`) and its OpenMP build; a per-frame BWT method beside
  `Cm`, a format change, and the rate of `-4` per file, which the
  arithmetic above assumes follows bytes; any CPU but this one.
  `research/progress.jsonl` it499.
