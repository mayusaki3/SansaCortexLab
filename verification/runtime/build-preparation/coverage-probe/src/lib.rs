//! RT-P04: synthetic single-branch fixture, not product Runtime code.

/// Return a distinct value for the true and false arm of one condition.
/// The caller passes the branch direction, and the return value proves that arm.
#[inline(never)]
pub fn choose(direction: bool) -> u8 {
    if direction {
        11
    } else {
        22
    }
}

#[cfg(test)]
mod calibration_tests;
