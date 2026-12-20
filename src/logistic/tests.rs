use super::*;

/// `ln(p / (1 - p))` from `f64::ln`, the libm reference [`stretch`] is
/// diffed against. `#[cfg(test)]`-gated, so it never reaches any coding
/// path.
fn reference_stretch(p: f64) -> f64 {
    #[allow(
        clippy::disallowed_methods,
        reason = "test-only oracle for the table's accuracy claim; #[cfg(test)] keeps it off every coding path"
    )]
    {
        (p / (1.0 - p)).ln()
    }
}

#[test]
fn stretch_of_one_half_is_zero_and_odd_around_it() {
    assert!(stretch(0.5).abs() < 1e-15);
    for p in [0.01, 0.1, 0.3, 0.45, 1.0 / 3.0, 1e-3] {
        assert_eq!(stretch(p), -stretch(1.0 - p), "p={p}");
        assert!(stretch(p) < 0.0, "p={p}");
    }
}

#[test]
fn stretch_stays_within_its_bound_of_the_exact_logit() {
    // 1,000,000 probabilities across the clamp's range, plus every
    // binade's edges, where the step is widest against `q`.
    let mut points = Vec::new();
    for i in 0..=1_000_000u32 {
        points.push(STRETCH_FLOOR + (1.0 - 2.0 * STRETCH_FLOOR) * f64::from(i) / 1_000_000.0);
    }
    for exponent in 1..=12u64 {
        let edge = f64::from_bits((EXPONENT_BIAS - exponent) << MANTISSA_BITS);
        points.extend([edge * (1.0 - 1e-12), edge, edge * (1.0 + 1e-12)]);
    }
    for p in points {
        let q = p.min(1.0 - p);
        if !(STRETCH_FLOOR..=0.5).contains(&q) {
            continue;
        }
        let (ours, reference) = (stretch(p), reference_stretch(p));
        assert!(
            (ours - reference).abs() <= 7.8e-6,
            "p={p}: table {ours} vs ln {reference}"
        );
    }
}

#[test]
fn stretch_is_exact_to_rounding_at_every_node() {
    for i in 0..=BINADES << STEP_BITS {
        let node = FIRST_NODE + u64::try_from(i).expect("a node index fits u64");
        let q = f64::from_bits(node << STEP_SHIFT);
        assert!(
            (stretch(q) - reference_stretch(q)).abs() <= 1e-13,
            "node {i}, q={q}"
        );
    }
}

#[test]
fn stretch_rises_with_p_across_the_whole_range() {
    let mut previous = stretch(STRETCH_FLOOR);
    for i in 1..=200_000u32 {
        let p = STRETCH_FLOOR + (1.0 - 2.0 * STRETCH_FLOOR) * f64::from(i) / 200_000.0;
        let current = stretch(p);
        assert!(current >= previous, "p={p}: {current} below {previous}");
        previous = current;
    }
}

#[test]
fn stretch_saturates_at_the_floor_and_survives_any_input() {
    let bound = stretch(1.0 - STRETCH_FLOOR);
    assert!((bound - reference_stretch(1.0 - STRETCH_FLOOR)).abs() <= 1e-13);
    for (p, expected) in [
        (0.0, -bound),
        (STRETCH_FLOOR / 2.0, -bound),
        (-1.0, -bound),
        (1.0, bound),
        (1.0 - STRETCH_FLOOR / 2.0, bound),
        (2.0, bound),
        (f64::INFINITY, bound),
        (f64::NEG_INFINITY, -bound),
    ] {
        assert_eq!(stretch(p), expected, "p={p}");
    }
    assert!(stretch(f64::NAN).abs() <= bound);
}

#[test]
fn squash_inverts_stretch() {
    for p in [3e-4, 0.01, 0.2, 0.5, 0.7, 0.99, 1.0 - 3e-4] {
        let back = squash(stretch(p));
        assert!((back - p).abs() <= 1e-4 * p.min(1.0 - p), "p={p}: {back}");
    }
}

#[test]
fn squash_stays_strictly_inside_zero_one() {
    assert!((squash(0.0) - 0.5).abs() < 1e-15);
    for x in [-1e6, -40.0, 40.0, 1e6] {
        let p = squash(x);
        assert!(p > 0.0 && p < 1.0, "x={x}: {p}");
    }
    assert!(squash(-1.0) < squash(1.0));
}
