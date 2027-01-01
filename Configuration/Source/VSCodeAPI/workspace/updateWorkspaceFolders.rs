//! # VSCodeAPI::workspace::updateWorkspaceFolders: the workspace.updateWorkspaceFolders tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`:
//!   `Mountain/VSCodeAPI/workspace/updateWorkspaceFolders`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/workspace/updateWorkspaceFolders`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: parses Args and
//!   returns the Workspace:UpdateWorkspaceFolders instruction with additions
//!   and removals.
//! - `workspaceupdateWorkspaceFolders` (`ImplSurface`) implements
//!   `Surface::Projection::Contract::Surface` under `Surface_Generated`:
//!   `Handle(Args)` delegates to `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not perform the provider call or emit; the
//!   caller owns `RunTime.Environment` and performs it.
//! - `Handle` and `workspaceupdateWorkspaceFolders` exist only with
//!   `Surface_Generated`.
//!
//! Because: borrowed from
//! Configuration/Source/Track/Effect/CreateEffectForRequest/Workspace/
//! CreateEffect.rs: 266-372.

/// `workspaceupdateWorkspaceFolders` implementation of the generated `Surface`
/// contract.
#[cfg(feature = "Surface_Generated")]
pub struct workspaceupdateWorkspaceFolders;

#[path = "updateWorkspaceFolders/Contract.rs"]
pub mod Contract;

#[path = "updateWorkspaceFolders/Effect.rs"]
pub mod Effect;

#[path = "updateWorkspaceFolders/ImplSurface.rs"]
pub mod ImplSurface;
