//! # VSCodeAPI::workspace::workspaceFile: the workspace.workspaceFile tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/workspace/workspaceFile`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/workspace/workspaceFile`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: validates Args as
//!   JSON and returns the Workspace:GetConfigurationPath read instruction.
//! - `workspaceworkspaceFile` (`ImplSurface`) implements
//!   `Surface::Projection::Contract::Surface` under `Surface_Generated`:
//!   `Handle(Args)` delegates to `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not perform the provider call or emit; the
//!   caller owns `RunTime.Environment` and performs it.
//! - `Handle` and `workspaceworkspaceFile` exist only with `Surface_Generated`.
//!
//! Because: borrowed from
//! Configuration/Source/Environment/WorkspaceProvider.rs:291-295.

/// `workspaceworkspaceFile` implementation of the generated `Surface` contract.
#[cfg(feature = "Surface_Generated")]
pub struct workspaceworkspaceFile;

#[path = "workspaceFile/Contract.rs"]
pub mod Contract;

#[path = "workspaceFile/Effect.rs"]
pub mod Effect;

#[path = "workspaceFile/ImplSurface.rs"]
pub mod ImplSurface;
