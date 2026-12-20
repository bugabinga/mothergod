//! The logit-domain transfer pair a logistic mixer is built on:
//! [`stretch`] `= ln(p / (1 - p))` and its inverse [`squash`]
//! `= 1 / (1 + e^-x)` (PAQ7 onward, Mahoney 2005), for
//! [`crate::literal::SurpriseLogisticMix`] (`research/JOURNAL.md` S1-P8, S2-A101).
//!
//! `clippy.toml` forbids the libm transcendental family crate-wide
//! (ADR-0024), so both are built from IEEE-754 basic operations only:
//! [`squash`] reuses [`crate::literal`]'s vendored `exp`, and [`ln`] is
//! vendored here. Invariant every caller relies on: [`ln`] is only ever
//! called on a positive, finite, normal `f64`; [`stretch`] guarantees that
//! for any `p` strictly inside `(0, 1)` whose odds ratio is itself normal.

/// IEEE-754 binary64 exponent bias, mantissa width, and mantissa mask, for
/// [`ln`]'s exact split of `x` into `m * 2^k`.
const EXPONENT_BIAS: i64 = 1023;
const MANTISSA_BITS: u32 = 52;
const MANTISSA_MASK: u64 = (1 << MANTISSA_BITS) - 1;

/// Buckets [`ln`] splits a mantissa into, as a power of two. A bucket's
/// half width is `2^-(BUCKET_BITS + 1)`, which bounds the residual `r` of
/// [`ln`]'s series, and so how many terms it needs.
const BUCKET_BITS: u32 = 8;
const BUCKETS: usize = 1 << BUCKET_BITS;
/// Position of a bucket's lowest bit in the mantissa field.
const BUCKET_SHIFT: u32 = MANTISSA_BITS - BUCKET_BITS;

/// One bucket's centre `c = 1 + i / BUCKETS`: its reciprocal and `ln(c)`.
struct Bucket {
    inverse: f64,
    ln: f64,
}

/// [`ln`]'s table, evaluated at compile time with IEEE-754 basic
/// operations, so a lookup is one load and no first-use check. Bucket 0 is
/// `c = 1` with `inverse` and `ln` both exact, which keeps `ln(1) == 0`
/// and the relative accuracy of `ln(x)` as `x` approaches `1`.
static BUCKET_TABLE: [Bucket; BUCKETS] = bucket_table();

const fn bucket_table() -> [Bucket; BUCKETS] {
    let mut table = [const {
        Bucket {
            inverse: 1.0,
            ln: 0.0,
        }
    }; BUCKETS];
    let mut i = 1;
    while i < BUCKETS {
        #[allow(
            clippy::cast_precision_loss,
            reason = "i < 256 and BUCKETS = 256, both exact in f64"
        )]
        let c = 1.0 + i as f64 / BUCKETS as f64;
        table[i] = Bucket {
            inverse: 1.0 / c,
            ln: atanh_ln(c),
        };
        i += 1;
    }
    table
}

/// `ln(c)` for `c` in `[1, 2)` as `2 * atanh((c - 1) / (c + 1))`, summed to
/// `s^59`, whose first omitted term is below `1e-30` at `s <= 1/3`. Only
/// [`bucket_table`] calls it.
const fn atanh_ln(c: f64) -> f64 {
    let s = (c - 1.0) / (c + 1.0);
    let s2 = s * s;
    let mut term = s;
    let mut series = 0.0;
    let mut denominator = 1.0;
    let mut n = 0;
    while n < 30 {
        series += term / denominator;
        term *= s2;
        denominator += 2.0;
        n += 1;
    }
    2.0 * series
}

/// Natural logarithm of `x`, from IEEE-754 basic operations and bit
/// manipulation only (no libm call).
///
/// `x = scaled * 2^k` exactly, with `scaled` within `2^-9` of `c`, the
/// centre of one of [`BUCKETS`] buckets of `[1, 2)` (or of `1` from below,
/// for `x` just under a power of two: adding half a bucket to the bit
/// pattern rounds to the nearest bucket and lets the carry move the
/// exponent). Then `ln(x) = k * ln(2) + ln(c) + ln(1 + r)` with `r =
/// scaled / c - 1`, `|r| <= 2^-9`, and `ln(1 + r)` the series `r - r^2/2 +
/// ... + r^5/5`, whose first omitted term is below `1e-14 * |r|`'s scale
/// (`2^-54 / 6` at the bound). `r` is exact where it matters: at bucket 0
/// `c = 1` and `scaled - 1` is exact (Sterbenz), so the result keeps its
/// relative accuracy as `ln(x)` approaches `0`.
///
/// Precondition: `x` positive, finite and normal (see the module doc);
/// checked in debug builds only, because every caller derives `x` from a
/// probability it already bounds away from `0` and `1`.
#[must_use]
pub fn ln(x: f64) -> f64 {
    debug_assert!(
        x.is_normal() && x > 0.0,
        "ln: x must be positive and normal, got {x}"
    );
    let bits = x.to_bits();
    let rounded = bits + (1 << (BUCKET_SHIFT - 1));
    let field = bits >> MANTISSA_BITS;
    let rounded_field = rounded >> MANTISSA_BITS;
    let k = i64::try_from(rounded_field).expect("an 11-bit exponent fits i64") - EXPONENT_BIAS;
    let index = usize::try_from((rounded & MANTISSA_MASK) >> BUCKET_SHIFT)
        .expect("a bucket index fits usize");
    // `x / 2^k`: only the exponent field moves, to 1023, or to 1022 when the
    // rounding carried into the next binade.
    let scaled_field = field + EXPONENT_BIAS.unsigned_abs() - rounded_field;
    let scaled = f64::from_bits((bits & MANTISSA_MASK) | (scaled_field << MANTISSA_BITS));
    let bucket = &BUCKET_TABLE[index];
    let r = scaled.mul_add(bucket.inverse, -1.0);
    let series = r * r.mul_add(
        r.mul_add(r.mul_add(r.mul_add(1.0 / 5.0, -0.25), 1.0 / 3.0), -0.5),
        1.0,
    );
    #[allow(
        clippy::cast_precision_loss,
        reason = "|k| <= 1075 for any normal f64, exact in f64"
    )]
    let k = k as f64;
    k.mul_add(std::f64::consts::LN_2, bucket.ln + series)
}

/// `ln(p / (1 - p))`: a probability in `(0, 1)` mapped to the logit
/// domain, where a logistic mixer adds evidence instead of averaging it.
#[must_use]
pub fn stretch(p: f64) -> f64 {
    ln(p / (1.0 - p))
}

/// `1 / (1 + e^-x)`, [`stretch`]'s inverse. `exp` clamps its argument to
/// `[-30, 30]`, so the result stays strictly inside `(0, 1)` for every
/// finite `x`.
#[must_use]
pub fn squash(x: f64) -> f64 {
    1.0 / (1.0 + crate::literal::exp(-x))
}

#[cfg(test)]
mod tests;
