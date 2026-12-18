# ADR-0089: The literal walk drops its APM and alignment expert; version 26

Status: accepted · Date: 2026-12-18 · Applies ADR-0063 · Amends ADR-0085 · Serves ADR-0084's bar, issue #2183 · `FORMAT_VERSION` 25 to 26

## Context

ADR-0084 holds release 0.1 on the default level decoding at no less than half of xz -9e's rate, and lets the default spend rung 1's room to get there.
At version 25 the literal walk and its coder take 63.4% of `-3`'s Silesia decode, 235.6 ns a literal byte, where the bar allows about 134.6 (`research/JOURNAL.md` S2-A189).
Charter #2183's step 2 names fewer mixed decisions a byte as its first candidate.
The walk's nodes are one serial chain, and every node paid for three experts, a mixer, and an APM read and update.

## Decision

`literal::bit_mix::BitMix` keeps two experts, the previous byte and the byte two back, mixed with the bias as before.
The APM is gone: the mix's squashed probability, clamped, is the coded probability.
The alignment expert is gone with its table.
Weight sets, learning rates, tables and the coder are unchanged.

`FORMAT_VERSION` becomes 26 and, under ADR-0063, retires version 25 in the same PR.
`Method::Cm` frames are untouched but for their version byte and check value.

## Consequences

Each node does one stretch, one multiply-add and one slot update less, and no bin interpolation or bin update.
The ratio is spent from rung 1's room; the readings, on train, the sealed set and all 12 Silesia files, are in `research/JOURNAL.md` S2-A190.
The cost falls hardest where a 4-byte phase carried information: `x86_dense_code`, `mozilla`, `x-ray`.
A file an earlier build wrote no longer decodes and must be re-compressed, which no release has had to promise against (ADR-0050).
The walk alone does not reach the bar; the token path's slot rate and the charter's other two candidates remain.

## Rejected alternatives

**Coding the low nibble from the order-1 slot alone, unmixed.**
Half the nodes skip the mixer entirely, the shape the charter named.
It cost +0.237 b/B on train over the no-APM walk, `interleaved_audio16` +1.17, because the byte two back carries a 16-bit sample's high byte and only the mix reads it (S2-A190, it407).

**Keeping the APM and dropping an expert only.**
The APM is the larger cut of the two on the walk's chain and the cheaper in bits on train (it406 against it408), so it goes first.
