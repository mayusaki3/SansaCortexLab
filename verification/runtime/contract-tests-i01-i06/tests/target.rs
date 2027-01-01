//! Unconnected test binding. The preparation verifier accepts this single
//! marker only. Actual product APIs and integration execution remain unimplemented.
use super::contract::*;
use std::path::Path;
fn unavailable<T>() -> T { panic!("RT_BINDING_UNAVAILABLE: product Runtime not implemented") }
pub fn activity(_:ActivityInput)->ActivityObserved { unavailable() }
pub fn wire(_: &Path, _:WireInput)->WireObserved { unavailable() }
/// Obtain the independently approved, fixed plan before any OS action.
pub fn os_plan(_:OsMode)->OsPlan { unavailable() }
pub fn os(_:OsInput, _: &OsPlan)->OsObserved { unavailable() }
pub fn disruption(_:DisruptionInput)->DisruptionObserved { unavailable() }
pub fn coverage(_:CoverageEvidence)->CoverageObserved { unavailable() }
