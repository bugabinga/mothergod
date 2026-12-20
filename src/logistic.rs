//! The logit-domain transfer pair a logistic mixer is built on:
//! [`stretch`] `= ln(p / (1 - p))` and its inverse [`squash`]
//! `= 1 / (1 + e^-x)` (PAQ7 onward, Mahoney 2005), for
//! [`crate::literal::SurpriseLogisticMix`] (`research/JOURNAL.md` S1-P8, S2-A101).
//!
//! `clippy.toml` forbids the libm transcendental family crate-wide
//! (ADR-0024), so both are built from IEEE-754 basic operations only:
//! [`squash`] reuses [`crate::literal`]'s vendored `exp`, and [`stretch`]
//! reads a table the compiler evaluates from a vendored series.

/// IEEE-754 binary64 mantissa width and exponent bias, for [`stretch`]'s
/// split of a probability into a table node and a fraction.
const MANTISSA_BITS: u32 = 52;
const MANTISSA_MASK: u64 = (1 << MANTISSA_BITS) - 1;
const EXPONENT_BIAS: u64 = 1023;

/// Nodes of [`stretch`]'s table per binade of `q`, as a power of two.
const STEP_BITS: u32 = 7;
/// Position of a node's lowest bit in the mantissa field.
const STEP_SHIFT: u32 = MANTISSA_BITS - STEP_BITS;
/// Binades `[2^-12, 2^-1)` of `q`, from [`STRETCH_FLOOR`] to one half.
const BINADES: usize = 11;
/// The table's nodes: one per step of every binade, one for `q = 1/2`,
/// and one past it so the last interval has a right end.
const NODES: usize = (BINADES << STEP_BITS) + 2;
/// The bit pattern of [`STRETCH_FLOOR`], shifted to node units: the
/// table's node 0.
const FIRST_NODE: u64 = (EXPONENT_BIAS - 12) << STEP_BITS;

/// The smallest probability [`stretch`] tells apart from zero, `2^-12`:
/// `stretch(p)` for any `p` closer than this to `0` or `1` is the value
/// at this distance. It is also the clamp every caller already applies.
pub(crate) const STRETCH_FLOOR: f64 = 1.0 / 4096.0;

/// `ln(x)` for a positive normal `x`, by the exact split `x = m * 2^k`
/// with `m` in `[1, 2)`; only [`node_table`] calls it.
#[allow(
    clippy::cast_possible_wrap,
    clippy::cast_precision_loss,
    reason = "a const fn cannot call `try_from`: the exponent field is 11 bits, |k| <= 1075, exact in i64 and f64"
)]
const fn const_ln(x: f64) -> f64 {
    let bits = x.to_bits();
    let k = (bits >> MANTISSA_BITS) as i64 - EXPONENT_BIAS as i64;
    let m = f64::from_bits((bits & MANTISSA_MASK) | (EXPONENT_BIAS << MANTISSA_BITS));
    k as f64 * std::f64::consts::LN_2 + atanh_ln(m)
}

/// `ln(c)` for `c` in `[1, 2)` as `2 * atanh((c - 1) / (c + 1))`, summed to
/// `s^59`, whose first omitted term is below `1e-30` at `s <= 1/3`. Only
/// [`const_ln`] calls it.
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

/// `ln(q / (1 - q))` at each node `q`: the bit pattern `FIRST_NODE + i`
/// in node units, so node `i + 1` is the next step of the mantissa's top
/// [`STEP_BITS`] bits. Evaluated at compile time with IEEE-754 basic
/// operations (ADR-0024), so a lookup is one load and no first-use check.
/// Every node `q` has at most 18 significant bits, so `1 - q` is exact.
static NODE_TABLE: [f64; NODES] = node_table();

const fn node_table() -> [f64; NODES] {
    let mut table = [0.0; NODES];
    let mut i = 0;
    while i < NODES {
        let q = f64::from_bits((FIRST_NODE + i as u64) << STEP_SHIFT);
        table[i] = const_ln(q) - const_ln(1.0 - q);
        i += 1;
    }
    table
}

/// `ln(p / (1 - p))`: a probability mapped to the logit domain, where a
/// logistic mixer adds evidence instead of averaging it.
///
/// Odd around one half by construction: `q = min(p, 1 - p)`, clamped up to
/// `2^-12`, is looked up and the result takes the sign of
/// `p - 1/2`. `q` lies between two of its binade's 128 table nodes, and the
/// result is the straight line between them, within `7.8e-6` of
/// `ln(q / (1 - q))` (`h^2 / 8` of a step `h <= q / 128`, times the curve's
/// `1 / q^2`); a node itself is exact to rounding. A `p` within `2^-12` of
/// `0` or `1`, or past either, or `NaN`, reads as that distance, so no input
/// panics.
#[must_use]
pub fn stretch(p: f64) -> f64 {
    let q = p.min(1.0 - p).max(STRETCH_FLOOR);
    let bits = q.to_bits();
    // `q` is in `[2^-12, 2^-1]`, so the index is in `0..=1408` and the
    // table's last node exists for the right end of the last interval.
    let index =
        usize::try_from((bits >> STEP_SHIFT) - FIRST_NODE).expect("a node index fits usize");
    // The 32 mantissa bits just under the node bits, as a fraction of the
    // step; the lower bits (under 2^-32 of a step) are dropped.
    let low = u32::try_from((bits >> (STEP_SHIFT - 32)) & 0xFFFF_FFFF).expect("32 bits fit u32");
    let fraction = f64::from(low) * (1.0 / 4_294_967_296.0);
    let (left, right) = (NODE_TABLE[index], NODE_TABLE[index + 1]);
    // Plain multiply and add, not `mul_add`: baseline x86-64 has no `fma`
    // instruction, so `mul_add` is a libm call.
    let magnitude = left + (right - left) * fraction;
    magnitude.copysign(p - 0.5)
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
