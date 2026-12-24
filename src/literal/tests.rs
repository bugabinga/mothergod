use super::*;

#[test]
fn context_after_literal_tracks_previous_bytes() {
    let context = Context::default();
    let context = context.after_literal(b'a');
    assert_eq!(context.prev1, b'a');
    assert_eq!(context.prev2, 0);
    assert!(!context.after_copy);
    let context = context.after_literal(b'b');
    assert_eq!(context.prev1, b'b');
    assert_eq!(context.prev2, b'a');
}

#[test]
fn context_after_copy_of_zero_bytes_keeps_previous_bytes() {
    let context = Context::default().after_literal(b'a').after_literal(b'b');
    let after = context.after_copy(&[]);
    assert_eq!(after.prev1, context.prev1);
    assert_eq!(after.prev2, context.prev2);
    assert!(after.after_copy);
}

#[test]
fn context_after_copy_of_one_byte_shifts_prev1_into_prev2() {
    let context = Context::default().after_literal(b'a');
    let after = context.after_copy(b"z");
    assert_eq!(after.prev1, b'z');
    assert_eq!(after.prev2, b'a');
}

#[test]
fn context_after_copy_of_many_bytes_uses_last_two() {
    let after = Context::default().after_copy(b"hello");
    assert_eq!(after.prev1, b'o');
    assert_eq!(after.prev2, b'l');
}

#[test]
fn weight_index_keys_the_high_nibble_and_the_copy_flag_apart() {
    let mut seen = [false; WEIGHT_CONTEXTS];
    for prev1 in [0x00, 0x1F, 0x25, 0xF0, 0xFF] {
        for after_copy in [false, true] {
            let key = weight_index(Context {
                prev1,
                prev2: 0,
                after_copy,
            });
            assert_eq!(key, usize::from(prev1 >> 4) + usize::from(after_copy) * 16);
            seen[key] = true;
        }
    }
    // Four high nibbles (0xF0 and 0xFF share one) times the copy flag.
    assert_eq!(seen.iter().filter(|&&s| s).count(), 8);
    // The byte two back never reaches the key.
    let base = Context {
        prev1: 0x25,
        prev2: 0,
        after_copy: false,
    };
    assert_eq!(
        weight_index(base),
        weight_index(Context {
            prev2: 0xFF,
            ..base
        })
    );
}

/// `#783`: pins the gradient step's arithmetic against hand-computed
/// values (`error = bit - p`, `weight += rate * error * stretched`),
/// independent of the bit-tree walk, so a mutated `-`, `+=`, or `*`
/// in [`logistic_gradient_step`] lands on a wrong number instead of
/// surviving under the walk's chained, hard-to-hand-check state.
#[test]
fn logistic_gradient_step_matches_hand_computed_error_and_delta() {
    let stretched = [1.0, -1.0, 2.0, 0.0, 0.5, -0.25];

    // bit = true: error = 1.0 - p = 0.7, delta = rate * error * s.
    let mut weights = [0.0; 6];
    logistic_gradient_step(&mut weights, &stretched, 0.1, true, 0.3);
    let expected = [0.07, -0.07, 0.14, 0.0, 0.035, -0.0175];
    for (got, want) in weights.iter().zip(&expected) {
        assert!((got - want).abs() < 1e-12, "{weights:?}");
    }

    // bit = false: error = 0.0 - p = -0.4, delta = rate * error * s,
    // the opposite sign from the bit = true case above.
    let mut weights = [0.0; 6];
    logistic_gradient_step(&mut weights, &stretched, 0.2, false, 0.4);
    let expected = [-0.08, 0.08, -0.16, 0.0, -0.04, 0.02];
    for (got, want) in weights.iter().zip(&expected) {
        assert!((got - want).abs() < 1e-12, "{weights:?}");
    }

    // Nonzero starting weights: `+=` accumulates onto them rather
    // than replacing or subtracting.
    let mut weights = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
    logistic_gradient_step(&mut weights, &[1.0; 6], 0.05, true, 0.25);
    let expected = [1.0375, 2.0375, 3.0375, 4.0375, 5.0375, 6.0375];
    for (got, want) in weights.iter().zip(&expected) {
        assert!((got - want).abs() < 1e-12, "{weights:?}");
    }
}
