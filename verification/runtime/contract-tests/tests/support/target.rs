//! Test-only binding point. There is intentionally no Runtime implementation.
//! The exact marker distinguishes a blocked test from an assertion failure.
//! Once the product exists, replace these bindings with actual API calls and
//! spy observations. Expected results must remain solely in the test code.
use super::*;

pub const MISSING: &str = "RT_BINDING_UNAVAILABLE: product Runtime not implemented";

/// Stop before performing any simulated product action.
fn unavailable<T>() -> T { panic!("{MISSING}") }

/// Observe registration of the unmodified raw registry.
pub fn registry(_raw: Registry) -> Validation { unavailable() }
/// Observe preflight/entry for the fixed scenario, with recording backend.
pub fn scenario(_raw: ActivitySpec) -> Validation { unavailable() }
/// Observe each real allocation result (seed actions have no returned ID).
pub fn allocate(_actions: Vec<Allocate>) -> Vec<Result<QualifiedId, Fault>> { unavailable() }
/// Observe rejected competing operations while the owner is held at a barrier.
pub fn conflict(_initial: ActivitySpec, _stimulus: Conflict) -> ConflictObservation { unavailable() }
/// Observe a whole mock-backed S2 run with one raw input field varied.
pub fn input(_initial: ActivitySpec, _field: Field, _raw: Vec<u8>) -> ActivityObservation { unavailable() }
/// Observe a whole mock-backed S2 run with one inference result varied.
pub fn output(_initial: ActivitySpec, _kind: ArtifactKind, _raw: Vec<u8>) -> ActivityObservation { unavailable() }
/// Observe the actual composed-input limit seam with unmodified byte parts.
pub fn composition(_parts: Vec<Vec<u8>>) -> CompositionObservation { unavailable() }
