# ADR-0088: Token symbols code as binary decisions through the binary coder; version 25

Status: accepted · Date: 2026-12-17 · Applies ADR-0063 · Extends ADR-0085 and ADR-0087 · Serves ADR-0084's bar, issue #2125 · `FORMAT_VERSION` 24 to 25

## Context

ADR-0084 holds release 0.1 on the default level decoding at no less than half of xz -9e's rate.
At version 23 the token stages alone took 1.18x that whole budget on Silesia (`research/JOURNAL.md` S2-A178).
ADR-0087 moved the raw bits off the range coder.
What stayed on it were the flag, the length and distance buckets and the rep slot, each an order-0 frequency table: a division for the target, two more to narrow, and a linear scan of the table, per symbol.
Charter #2125's direction of 2026-12-17 names the move of these symbols onto `coder::binary`, the division-free coder the literals already use, as the second slice of step 2.

## Decision

Every token symbol codes as binary decisions through `coder::binary`, one probability slot a decision.
A flag and a rep slot are unary runs; a length bucket and a distance bucket are five-decision trees; a length's modeled residual bits are one slot each, as before.
A slot is the literal walk's own adaptive counter (`literal::bit_mix::Slots`), so there is one learning rule in the format for both.
The layout of runs and trees is in `docs/format/SPEC.md`.
A decoder rejects a bucket symbol past its alphabet as `Corrupt`, because a tree has more leaves than the alphabets it codes.
The header and the three streams keep their layout; the token stream is now a binary coder stream.

`FORMAT_VERSION` becomes 25 and, under ADR-0063, retires version 24 in the same PR.
`Model`, the frequency table, has no caller left and is replaced in `src/model.rs` by the decision tables.
`Method::Cm` frames are untouched but for their version byte and check value.

## Consequences

A token decision costs a shift, a multiply and a compare on the binary coder's chain, where a symbol cost three divisions and a scan.
The decode and ratio readings are in `research/JOURNAL.md` S2-A181; the ratio moves with the new adaptive rule, not with a header field.
A file an earlier build wrote no longer decodes and must be re-compressed, which no release has had to promise against (ADR-0050).
The dividing coder's frequency interface (`Encoder::encode`, `Decoder::decode`, `Decoder::target`) now serves tests alone, since `Method::Cm` codes bits only; deleting it is a separate change.
The token and literal streams stay two, each with its own flush; merging them is untried.

## Rejected alternatives

**A shift-based probability per slot, LZMA's rule.**
Fewer instructions per update, and no count to carry.
It is a second learning rule in the format beside the literal walk's, and not built.

**A binary tree for every symbol, flag included.**
One decomposition for all.
A flag has three symbols, and a binary tree over them splits a literal and a match from a rep first, where a unary run asks the question the data answers most often, literal or copy, in one decision.
