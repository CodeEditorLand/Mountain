//! # VSCodeAPI::env::sessionId: the env.sessionId tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/env/sessionId`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/env/sessionId`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: validates Args as
//!   JSON and returns the Environment:GetValue read instruction for key
//!   sessionId.
//! - `sessionID` (`ImplSurface`) implements `Surface::Projection::Contract::Surface`
//!   under `Surface_Generated`: `Handle(Args)` delegates to
//!   `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not perform the provider call or emit; the
//!   caller owns `RunTime.Environment` and performs it.
//! - `Handle` and `sessionID` exist only with `Surface_Generated`.
//!
//! Because: borrowed from
//! Configuration/Source/ProcessManagement/InitializationData.rs:441,1134.

/// `sessionID` implementation of the generated `Surface` contract.
#[cfg(feature = "Surface_Generated")]
pub struct sessionID;

#[path = "sessionId/Contract.rs"]
pub mod Contract;

#[path = "sessionId/Effect.rs"]
pub mod Effect;

#[path = "sessionId/ImplSurface.rs"]
pub mod ImplSurface;
