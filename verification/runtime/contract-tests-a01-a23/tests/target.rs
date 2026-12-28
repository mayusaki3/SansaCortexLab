//! Product binding placeholder. This cannot validate or run a product.
//! Replace with observation-only binding to the actual adapter/OS/HTTP doubles
//! when product implementation is authorized. Tests provide no expected verdict.
use super::contract::*;

/// The preparation gate accepts only this explicit blocked marker.
fn unavailable<T>() -> T { panic!("RT_BINDING_UNAVAILABLE: product Runtime not implemented") }
pub fn manifest(_: Identity) -> Decision { unavailable() }
pub fn file(_: FileStimulus) -> Decision { unavailable() }
pub fn hash(_: HashInput) -> HashObserved { unavailable() }
pub fn resources(_: Resources) -> Decision { unavailable() }
pub fn start(_: StartInput) -> StartObserved { unavailable() }
pub fn load(_: LoadInput) -> LoadObserved { unavailable() }
pub fn http(_: HttpInput) -> HttpObserved { unavailable() }
pub fn body(_: BodyInput) -> BodyObserved { unavailable() }
pub fn json(_: JsonInput) -> JsonObserved { unavailable() }
pub fn infer(_: InferInput) -> InferObserved { unavailable() }
pub fn completion(_: CompletionInput) -> CompletionObserved { unavailable() }
pub fn timing(_: TimingInput) -> TimingObserved { unavailable() }
pub fn sessions(_: SessionInput) -> SessionObserved { unavailable() }
pub fn cleanup(_: CleanupInput) -> CleanupObserved { unavailable() }
pub fn measure(_: MeasureInput) -> MeasureObserved { unavailable() }
