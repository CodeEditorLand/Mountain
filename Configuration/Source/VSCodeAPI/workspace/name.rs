//! # VSCodeAPI::workspace::name: the workspace.name tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/workspace/name`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/workspace/name`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: validates Args as
//!   JSON and returns the Workspace:GetName read instruction.
//! - `workspacename` (`ImplSurface`) implements `Surface::Projection::Contract::Surface`
//!   under `Surface_Generated`: `Handle(Args)` delegates to
//!   `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not perform the provider call or emit; the
//!   caller owns `RunTime.Environment` and performs it.
//! - `Handle` and `workspacename` exist only with `Surface_Generated`.
//!
//! Because: borrowed from
//! Configuration/Source/Environment/WorkspaceProvider.rs:275-290.

/// `workspacename` implementation of the generated `Surface` contract.
#[cfg(feature = "Surface_Generated")]
pub struct workspacename;

#[path = "name/Contract.rs"]
pub mod Contract;

#[path = "name/Effect.rs"]
pub mod Effect;

#[path = "name/ImplSurface.rs"]
pub mod ImplSurface;
