# ADR-0085: The `Lz` literal walk is class (b) on a stream of its own; version 23

Status: accepted · Date: 2026-12-16 · Amended by ADR-0090 (the inverted ordering needs no repair) · Applies ADR-0080 and ADR-0063 · Supersedes ADR-0046 · Serves ADR-0084's bar, issues #1922 and #2124 · `FORMAT_VERSION` 22 to 23

## Context

ADR-0084 holds release 0.1 on the default level decoding at no less than half of xz -9e's rate, and S2-R43 read a literal byte through the six-expert mix at 2,409 ns against a budget of 147.
Charter #1922 priced and accepted class (b), `literal::bit_mix::BitMix`, three bit-level experts mixed in the logit domain behind one APM, and `coder::binary`'s division-free coder, at about 249 ns a literal byte (`research/JOURNAL.md` S2-A159, S2-A170, S2-A173).
Neither was in the bitstream: `Lz` frames coded every literal through `Literal::encode_logit_sse` into the one range-coded stream the tokens share, and a transposed frame through a column-keyed seventh expert (ADR-0046).
The two coders cannot share a stream, because the binary coder takes integer probabilities and the dividing coder's `Model` tables take counts.
The five weeks of train-driver cuts that followed left the published decode share unmoved, so the wiring is the next step (issue #1922, direction of 2026-12-16).

## Decision

A `Method::Lz` payload's header gains `literal_len`, a `u64`, between the token count and the coded length.
The coded length stays the header's last field and counts everything after it, so every method's extent reads the same.
The coded bytes are the token stream, then the literal stream, which is the last `literal_len` bytes.
Tokens (flag, length, offset, slot) code as before through the dividing coder into the token stream.
Every literal codes through `BitMix::walk` and `BinaryEncoder` into the literal stream, whatever the filter selector names.
A frame that codes no literal writes `literal_len` 0 and no literal stream.
A decoder rejects a `literal_len` past the coded bytes as `Corrupt`, compared with the bytes present and never a size.

`FORMAT_VERSION` becomes 23 and, under ADR-0063, retires version 22 in the same PR.
The column-keyed seventh expert has no wire path left, and ADR-0046 is superseded.
`Method::Cm` and its `Literal::walk_logit_sse` walk are untouched.

## Consequences

Whole `-3` decode on `bench/`'s gate cases falls from 95.92 to 14.55 calibration steps a byte, and 3.3x to 5.4x on real files read; the walk's floating-point work leaves the default level's decode path.
Train mean falls 0.022473 b/B and the two sealed cases 0.125120; `x86_dense_code` rises 0.00736 and source and prose files grow 0.3% to 0.75%, the cost of a model with no order-0, word, or fast and slow experts (`research/JOURNAL.md` S2-A177).
A frame carries 8 bytes of header and a 4-byte coder flush more than before, so a small input grows by up to about 12 bytes: a 1 KB file 3.5%.
Rung 1 on the finals is not read here; the next report pass reads it, and a loss reverts this wiring and not the class.
A hostile `Lz` frame at its 256 MiB cap now decodes in 45.5 s, under `Cm`'s 213.5 s at its 16 MiB cap, which inverts the ordering ADR-0079 sized the `Cm` cap by (issue #2133).
`Literal`'s `Lz` paths (`encode_logit_sse`, `encode_column` and their decoders) are no frame's wire path and remain until a follow-up removes them.
A file an earlier build wrote no longer decodes and must be re-compressed, which no release has had to promise against (ADR-0050).

## Rejected alternatives

**Keep the six-expert path for transposed frames.**
It keeps the column expert's ratio on tabular data and costs a second literal coder in the bitstream and a branch in the decoder's literal path.
The gate's `sqlite_like_records`, a table, falls 0.011 b/B through `BitMix` without the column expert, and the `tabular-columns` golden input grows 8 bytes, which is the header field and the flush; so the second coder buys nothing measured.

**One stream, the binary coder for tokens too.**
It removes the header field and the flush.
It rewrites four adaptive `Model` families and the residual trees onto a new coder, which is #2125's charter and a larger bump than this one.
