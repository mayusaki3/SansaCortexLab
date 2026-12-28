//! Pending test-only connection to the future product Runtime.
//! No expected results or case identifiers are accepted by these functions.
//! Replace the connection with actual API calls and recording mock drivers;
//! never normalize raw inputs, simulate the Runtime, or synthesize observations.
use crate::contract::*;
fn unavailable<T>() -> T { panic!("RT_BINDING_UNAVAILABLE: product Runtime not implemented") }
pub fn dispatch(_input: Dispatch) -> DispatchObserved { unavailable() }
pub fn respond(_input: Respond) -> RespondObserved { unavailable() }
pub fn run(_input: Run) -> RunObserved { unavailable() }
pub fn timing(_input: Timing) -> TimingObserved { unavailable() }
pub fn stop(_input: StopPlan) -> StopObserved { unavailable() }
pub fn recovery(_prior: StopPlan, _action: RecoveryAction) -> RecoveryObserved { unavailable() }
pub fn aggregate(_input: Aggregate) -> AggregateObserved { unavailable() }
pub fn public_record(_input: PublicInput) -> PublicObserved { unavailable() }
