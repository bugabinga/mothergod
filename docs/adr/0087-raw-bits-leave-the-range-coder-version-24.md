# ADR-0087: Raw bits leave the range coder for a stream of their own; version 24

Status: accepted · Date: 2026-12-17 · Applies ADR-0063 and ADR-0065 · Extends ADR-0085 · Serves ADR-0084's bar, issue #2125 · `FORMAT_VERSION` 23 to 24

## Context

ADR-0084 holds release 0.1 on the default level decoding at no less than half of xz -9e's rate.
At version 23 the token stages alone took 1.18x that whole budget on Silesia, and `decode_bits` with `decode_offset` took 2.17 of the decode's 10.70 CPU seconds (`research/JOURNAL.md` S2-A178).
`decode_bits` read a distance's residual bits, and a length's below the four its tree models, through the frame's dividing range coder: one narrowing and one renormalization per bit, for bits no model predicts.
A bit at a fixed 50/50 costs one bit in any coder, so the coder bought nothing for that work.
Charter #2125's direction of 2026-12-17 names this the first slice of its step 2: the raw bits leave the range coder, wired, read on Silesia.

## Decision

A `Method::Lz` payload's header gains `raw_len`, a `u64`, after the token count and before `literal_len`.
The coded bytes are the token stream, then the raw bit stream, then the literal stream: the literal stream is the last `literal_len` bytes, the raw bit stream the `raw_len` bytes before it, and the token stream the rest.
Every raw bit goes to the raw bit stream as it is, each field most significant bit first, fields back to back across byte boundaries, the last byte padded with zero bits (`coder::raw`).
A frame whose tokens carry no raw bit writes `raw_len` 0 and no raw bit stream.
A decoder rejects a `raw_len` past the bytes the literal stream leaves as `Corrupt`, compared with the bytes present and never a size, as ADR-0085 rejects a `literal_len`.
A raw bit stream shorter than its reads reads as zero bits.

`FORMAT_VERSION` becomes 24 and, under ADR-0063, retires version 23 in the same PR.
The range coder's `encode_bits` and `decode_bits` have no caller left and are deleted.
`Method::Cm` frames are untouched but for their version byte and check value.

## Consequences

A raw field decodes as one 8-byte load and two shifts, whatever its width, off a chain of its own.
On the gate cases `-3` decode falls from 12.63 to 10.61 calibration steps a byte; on Silesia's `xml` and `samba` the raw-bit stage falls from 0.13 to 0.01 CPU seconds of a profiled decode (`research/JOURNAL.md` S2-A179).
Every `Lz` frame grows by the 8-byte field and up to one padding byte, and by nothing else: `bench/`'s train mean rises 0.001251 b/B and the two sealed cases 0.001360, each case 8 or 9 bytes.
That is ratio spent for the bar, the trade ADR-0084 admits inside rung 1's room, and not the train improvement `research/corpus/POLICY.md` asks of a ratio experiment.
The next finals pass reads rung 1 and the decode share.
A file an earlier build wrote no longer decodes and must be re-compressed, which no release has had to promise against (ADR-0050).

## Rejected alternatives

**LZMA's direct bits in `coder::binary`, inside the literal stream.**
No header field and no padding: the bits share the binary coder's state.
Each raw bit then costs a halving, a compare and a renormalization check on the same serial chain every literal decision runs on, where the raw stream reads a whole field with one load beside it.
Not built or measured; the 8 bytes it saves are the whole of this decision's ratio cost.

**Raw bits read backward from the end of the token stream's bytes.**
No header field either: the range decoder reads past its own flush as bits that cannot change a decision, so the two streams can share one region from opposite ends.
It makes the token decoder's correctness depend on that tolerance, an invariant held by the flush's construction and nothing else, to save 8 bytes a frame.

**A `u32` field.**
Four bytes a frame fewer.
No bound below `u64` is proved for what a frame's coders emit, the reason ADR-0065 and ADR-0085 sized theirs at `u64`.
