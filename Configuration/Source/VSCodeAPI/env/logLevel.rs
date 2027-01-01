//! # VSCodeAPI::env::logLevel: the env.logLevel tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/env/logLevel`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/env/logLevel`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: validates Args as
//!   JSON and returns the Environment:GetValue read instruction for key
//!   logLevel.
//! - `envlogLevel` (`ImplSurface`) implements `Surface::Projection::Contract::Surface`
//!   under `Surface_Generated`: `Handle(Args)` delegates to
//!   `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not perform the provider call or emit; the
//!   caller owns `RunTime.Environment` and performs it.
//! - `Handle` and `envlogLevel` exist only with `Surface_Generated`.
//!
//! Because: borrowed from
//! Configuration/Source/ProcessManagement/InitializationData.rs:443,1107.

/// `envlogLevel` implementation of the generated `Surface` contract.
#[cfg(feature = "Surface_Generated")]
pub struct envlogLevel;

#[path = "logLevel/Contract.rs"]
pub mod Contract;

#[path = "logLevel/Effect.rs"]
pub mod Effect;

#[path = "logLevel/ImplSurface.rs"]
pub mod ImplSurface;
