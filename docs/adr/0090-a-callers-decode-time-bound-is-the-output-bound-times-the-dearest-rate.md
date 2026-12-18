# ADR-0090: A caller's decode time bound is its output bound times the dearest method's rate

Status: accepted · Date: 2026-12-18 · Amends ADR-0079 and ADR-0085 · Serves issues #2133 and #1920

## Context

ADR-0079 sized `cm_path::MAX_OUTPUT_LEN`, a `Cm` frame's output cap, so a hostile `Cm` frame at it decodes no slower than a hostile `Lz` frame at `codec::MAX_DECODED_LEN`.
`hostile_decode` enforced that ordering by exit code.
ADR-0085's `Lz` literal walk made an `Lz` byte about ten times cheaper and inverted it: `Cm` 213.5 s at 16 MiB against `Lz` 45.5 s at 256 MiB (issue #2133).
At version 26 on an AMD EPYC 9V45 the readings are `Cm` 176.50 s, 10,520 ns a byte, against `Lz` 24.42 s, 91 ns a byte (`cargo run -p mothergod-bench --release --bin hostile_decode`).

The ordering was a proxy for a bound no caller receives.
`docs/format/SPEC.md` caps the coded frames of a buffered stream together at `codec::MAX_DECODED_LEN`, so `decompress` admits sixteen `Cm` frames of 16 MiB.
A caller's worst case is never one frame.

## Decision

The decode time a caller has is the output bound they pass, at most `codec::MAX_DECODED_LEN` for the coded frames of a buffered stream, times the dearest method's per-byte rate.
No ordering between the methods' frame costs is held, and `cm_path::MAX_OUTPUT_LEN` stays the block length `compress` cuts at.
`hostile_decode` prints that product from its two measured rates and exits non-zero only when a decode stops short of its declared length.
`decompress`, `decompress_bounded` and `decompress_to_writer` state the bound in their rustdoc beside the memory bound, and `docs/format/SPEC.md` states it where it caps a `Cm` frame.

## Consequences

At version 26 on the EPYC 9V45 the bound at `MAX_DECODED_LEN` is `Cm`'s 10,520 ns a byte, 2,824 s.
A stream of 64 KiB, the 4,096:1 bound of `cm_path::MAX_EXPANSION` at 256 MiB, buys that from `decompress`; `decompress_to_writer` caps no total at a `max_len` of `MAX_DECODED_LEN` or more and buys it again per 64 KiB.
A caller who never accepts `-4` input has no way to refuse `Cm` frames; a decode option naming the accepted methods is decoder-only, needs no format change, and waits for a user who asks.
No frame changes and no `FORMAT_VERSION` bump.
`-4` keeps its ratio, which a lower cap would have cost for no bound.
The figures are a reading, not a contract: the bin prints the current ones, and the rates move with the decoder.
Issue #1920 closes, because a figure with no verdict needs no scheduled carrier.

## Rejected alternatives

**Lower `MAX_OUTPUT_LEN` to about 3.5 MiB.**
It restores the ordering per frame and leaves the stream product unchanged: 73 frames cost what 16 do.
It is a format change and a `-4` ratio loss.

**A bound in seconds checked by the bin.**
A seconds figure on one CPU cannot be checked on another, and it is again a frame figure.
