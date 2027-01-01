//! # VSCodeAPI::tasks::taskExecutions: the tasks.taskExecutions tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/tasks/taskExecutions`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/tasks/taskExecutions`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: validates Args as
//!   JSON and returns the Tasks:GetTaskExecutions read instruction.
//! - `taskstaskExecutions` (`ImplSurface`) implements `Surface::Projection::Contract::Surface`
//!   under `Surface_Generated`: `Handle(Args)` delegates to
//!   `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not perform the provider call or emit; the
//!   caller owns `RunTime.Environment` and performs it.
//! - `Handle` and `taskstaskExecutions` exist only with `Surface_Generated`.
//!
//! Because: borrowed from
//! Configuration/Source/ApplicationState/State/FeatureState/Tasks.rs:37-74.

/// `taskstaskExecutions` implementation of the generated `Surface` contract.
#[cfg(feature = "Surface_Generated")]
pub struct taskstaskExecutions;

#[path = "taskExecutions/Contract.rs"]
pub mod Contract;

#[path = "taskExecutions/Effect.rs"]
pub mod Effect;

#[path = "taskExecutions/ImplSurface.rs"]
pub mod ImplSurface;
