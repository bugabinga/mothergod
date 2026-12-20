# ADR-0091: `ln` reads a bucket table and a short series; version 27

Status: superseded by ADR-0093 · Date: 2026-12-20 · Applies ADR-0063 · Serves charter #2131, candidate 3 · `FORMAT_VERSION` 26 to 27

## Context

`stretch` is `ln(p / (1 - p))`, and `ln` was a 14-term series with a divide a term (ADR-0024 bars libm).
On `-4`'s walk `stretch` is about 40% of encode and 46% of decode, and no exact cut moves it, because every `ln` result must stay bit for bit within a version (`research/JOURNAL.md` S2-R54).
The next cut named there is a different `ln`, which changes the last bits of every probability and so is a format change.

## Decision

`logistic::ln` splits `x` into `scaled * 2^k`, rounds the mantissa to the nearest of 256 buckets, and returns `k ln 2 + ln(c) + ln(1 + r)`.
`c` is the bucket's centre, `r = scaled / c - 1` with `|r| <= 2^-9`, and `ln(1 + r)` is a five-term series.
The bucket's reciprocal and `ln(c)` come from a `static` table evaluated at compile time with IEEE-754 basic operations.
Bucket 0 is `c = 1` with both entries exact, so `ln(1)` is exactly 0 and relative accuracy holds as `ln(x)` approaches 0; rounding by adding half a bucket to the bit pattern lets a carry move the exponent, so `x` just under a power of two lands in bucket 0 of the next binade.
The accuracy contract is unchanged, 1e-12 relative to `f64::ln` over `[1e-6, 1e6]`, and `ln`'s tests are too.

`FORMAT_VERSION` becomes 27 and, under ADR-0063, retires version 26 in the same PR.
No frame layout, method byte or model structure changes.

## Consequences

Every `Cm` probability may differ from version 26's in its last bits, so a version 26 frame no longer decodes and must be re-compressed.
Output size is unchanged on every reading taken (S2-A205); encode and decode of `-4` take less time, by the figures there.
The rest of the stretch share, the divide in `p / (1 - p)` and the table loads, is untouched, and so is `squash`'s `exp`.
`-4` stays far from charter #2131's bar; this is one part of a route, not the route.

## Rejected alternatives

**Fewer series terms with the old split.**
Five and three terms read faster in S2-A205's tries, but a truncated atanh series loses the 1e-12 contract (its first omitted term is near 7e-10 at five terms), and the data-dependent branch and the two divides stay.

**A coarser table (128 buckets) with a three-term series.**
It read about as fast and failed both `ln` tests: exact zero at one half and 1e-12 relative near 1.
Keeping the tests whole cost two more multiply-adds a call.

**Quantizing `p` and reading `stretch` from a 4096-entry table, as lpaq does.**
It moves every probability by more than the last bits, so it needs its own ratio reading and sealed read, and was not run.
It stays an open lead (S2-A205).
