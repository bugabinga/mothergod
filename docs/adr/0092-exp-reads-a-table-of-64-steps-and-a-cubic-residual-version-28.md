# ADR-0092: `exp` reads a table of 64 steps per binade and a cubic residual; version 28

Status: accepted · Date: 2026-12-20 · Applies ADR-0063 · Serves charter #2131, candidate 3 · `FORMAT_VERSION` 27 to 28

## Context

`squash` is `1 / (1 + e^-x)`, and the literal mixer's weight update multiplies each weight by `e^gradient`, six experts a bit.
Both call `literal::exp`, which reduced its argument by `ln 2`, summed a degree-7 Taylor series accurate to about 2.5e-8, and built `2^k` by a loop of repeated squaring behind a branch on the sign of `k` (ADR-0024 bars libm).
ADR-0091 cut the `ln` under every `stretch` and named `squash`'s `exp` as the part of the share it left (`research/JOURNAL.md` S2-A205).
Replacing `exp` changes the last bits of every probability and weight, so it is a format change.

## Decision

`literal::exp` clamps its argument as before, then writes `x = n s + r` with `s = ln(2) / 64`, `n` the nearest integer to `x / s` (a multiply by the reciprocal constant, then `round::nearest`) and `|r| <= s / 2`.
The result is `2^(n >> 6) * 2^((n & 63) / 64) * e^r`.
The first factor is an exponent field built from the bits, the second one load from a 64-entry `static` evaluated at compile time with IEEE-754 basic operations, the third a cubic Taylor series whose first omitted term is below 4e-11 relative.
Entry 0 is exactly 1, so `exp(0)` is exactly 1 and a zero gradient leaves a weight untouched.
There is no branch and no divide.
The accuracy is better than the series it replaces, 2.5e-8, and the test that diffs `exp` against `f64::exp` now holds it to 1e-9 over the clamped range.

`FORMAT_VERSION` becomes 28 and, under ADR-0063, retires version 27 in the same PR.
No frame layout, method byte or model structure changes.

## Consequences

Every `Cm` probability and every literal mixing weight may differ from version 27's in its last bits, so a version 27 frame no longer decodes and must be re-compressed.
Output size is unchanged on every reading taken (S2-A207); encode and decode of `-4` take less time, by the figures there.
The test that pinned `exp` to the previous implementation's bits is gone with that implementation, replaced by the accuracy test and an exact-one test at zero.
`-4` stays far from charter #2131's bar; this is one part of a route, not the route.

## Rejected alternatives

**Keeping the series and replacing only the `2^k` loop.**
Not run: the series is still seven multiply-adds against three, and a version bump is spent either way.

**A 128-step table with a quadratic residual.**
Not run: the cubic already beats the old accuracy by three orders and a larger table pays cache for nothing the contract asks.

**Quantizing `p` and reading `stretch` from a 4096-entry table, as lpaq does.**
Unchanged from ADR-0091: it moves every probability by more than the last bits and needs its own ratio reading, and stays an open lead.
