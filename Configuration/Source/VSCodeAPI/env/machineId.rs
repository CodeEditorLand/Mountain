//! # VSCodeAPI::env::machineId: the env.machineId tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/env/machineId`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/env/machineId`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: validates Args as
//!   JSON and returns the Environment:GetValue read instruction for key
//!   machineId.
//! - `machineID` (`ImplSurface`) implements `Surface::Projection::Contract::Surface`
//!   under `Surface_Generated`: `Handle(Args)` delegates to
//!   `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not perform the provider call or emit; the
//!   caller owns `RunTime.Environment` and performs it.
//! - `Handle` and `machineID` exist only with `Surface_Generated`.
//!
//! Because: borrowed from
//! Configuration/Source/ProcessManagement/InitializationData.rs:439,1130.

/// `machineID` implementation of the generated `Surface` contract.
#[cfg(feature = "Surface_Generated")]
pub struct machineID;

#[path = "machineId/Contract.rs"]
pub mod Contract;

#[path = "machineId/Effect.rs"]
pub mod Effect;

#[path = "machineId/ImplSurface.rs"]
pub mod ImplSurface;
