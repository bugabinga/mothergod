# ADR-0093: `stretch` reads a table of 128 nodes per binade and interpolates; version 29

Status: accepted · Date: 2026-12-20 · Applies ADR-0063 · Supersedes ADR-0091 · Serves charter #2131, candidate 3 · `FORMAT_VERSION` 28 to 29

## Context

`stretch` was `ln(p / (1 - p))`: a divide, then ADR-0091's `ln`, a bucket table and a five-term series, six `mul_add` calls.
Baseline x86-64 has no `fma` instruction, so each `mul_add` is an out-of-line libm call (S2-R43's stage table counts those leaves).
`stretch` runs about 22 times a bit on `-4`'s walk and was the largest share left after ADR-0091 and ADR-0092 (`research/JOURNAL.md` S2-A205, S2-A207).
Every caller already clamped `p` to `[2^-12, 1 - 2^-12]`, so the function's whole input range is eleven binades of `q = min(p, 1 - p)`.

## Decision

`logistic::stretch` takes `q = min(p, 1 - p)` clamped up to `STRETCH_FLOOR = 2^-12`, reads the node index and a 32-bit fraction straight from `q`'s bit pattern, and returns the straight line between two neighbours of a table of `ln(q / (1 - q))`, carrying the sign of `p - 1/2`.
The table holds 128 nodes per binade, 1,410 entries, evaluated at compile time from the vendored atanh series with IEEE-754 basic operations.
Every node is exact in `q` and `1 - q`, so a node is exact to rounding and the interval between two is within `7.8e-6` of the curve.
The interpolation is a plain multiply and add, so the result is identical on every platform.
There is no divide, no branch and no `fma`.

`logistic::ln` is deleted: `stretch` was its only caller.
`sse::MIN_PROBABILITY` becomes `STRETCH_FLOOR`, one source for the clamp every probability path shares, and `cm_path`'s own clamping wrapper around `stretch` is deleted because `stretch` now saturates itself.

`FORMAT_VERSION` becomes 29 and, under ADR-0063, retires version 28 in the same PR.
No frame layout, method byte or model structure changes.

## Consequences

Every `Cm` probability differs from version 28's by up to `7.8e-6` in the logit domain, so a version 28 frame no longer decodes and must be re-compressed.
Output size is unchanged on every reading taken; `-4` encodes and decodes about a third faster, by the figures in S2-A208.
`stretch` loses its 1e-12 accuracy contract; nothing relied on it beyond the bit-exactness the version already pins.
The 11 KB table is read once per call, so it competes for L1 with the context tables, and the speed figures include that effect.
`-4` stays far from charter #2131's bar; this is one part of a route, not the route.

## Rejected alternatives

**64 nodes per binade.**
Read about as fast, with half the table, but moved three bytes across both levels' train cases against 128 nodes' none; its error bound is `3.1e-5`.

**Quantizing `p` to 12 bits and reading a 4096-entry table, as lpaq does.**
Its error near the ends of the range is the step times `1 / (p (1 - p))`, orders above this one's, and it was not run; the interpolated table keeps relative resolution in every binade.
