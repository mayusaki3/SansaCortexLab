//! RT-P04 fixture unit tests, intentionally outside the measured source.

use crate::choose;
use std::hint::black_box;

/// RT-P04-CASE-01: exercise the true arm of the sole condition.
#[test]
fn rt_p04_case_01_true() {
    assert_eq!(choose(black_box(true)), 11);
}

/// RT-P04-CASE-02: exercise the false arm of the sole condition.
#[test]
fn rt_p04_case_02_false() {
    assert_eq!(choose(black_box(false)), 22);
}
