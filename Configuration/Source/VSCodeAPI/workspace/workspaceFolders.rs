//! # VSCodeAPI::workspace::workspaceFolders: the workspace.workspaceFolders tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/workspace/workspaceFolders`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/workspace/workspaceFolders`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: validates Args as
//!   JSON and returns the Workspace:GetWorkspaceFolders read instruction.
//! - `workspaceworkspaceFolders` (`ImplSurface`) implements
//!   `Surface::Projection::Contract::Surface` under `Surface_Generated`:
//!   `Handle(Args)` delegates to `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not perform the provider call or emit; the
//!   caller owns `RunTime.Environment` and performs it.
//! - `Handle` and `workspaceworkspaceFolders` exist only with
//!   `Surface_Generated`.
//!
//! Because: borrowed from
//! Configuration/Source/Environment/WorkspaceProvider.rs:231-250.

/// `workspaceworkspaceFolders` implementation of the generated `Surface`
/// contract.
#[cfg(feature = "Surface_Generated")]
pub struct workspaceworkspaceFolders;

#[path = "workspaceFolders/Contract.rs"]
pub mod Contract;

#[path = "workspaceFolders/Effect.rs"]
pub mod Effect;

#[path = "workspaceFolders/ImplSurface.rs"]
pub mod ImplSurface;
