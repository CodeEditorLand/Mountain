//! # VSCodeAPI::workspace::rootPath: the workspace.rootPath tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/workspace/rootPath`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/workspace/rootPath`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: validates Args as
//!   JSON and returns the Workspace:GetRootPath read instruction.
//! - `workspacerootPath` (`ImplSurface`) implements
//!   `Surface::Projection::Contract::Surface` under `Surface_Generated`:
//!   `Handle(Args)` delegates to `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not perform the provider call or emit; the
//!   caller owns `RunTime.Environment` and performs it.
//! - `Handle` and `workspacerootPath` exist only with `Surface_Generated`.
//!
//! Because: borrowed from
//! Configuration/Source/Environment/WorkspaceProvider.rs:231-250.

/// `workspacerootPath` implementation of the generated `Surface` contract.
#[cfg(feature = "Surface_Generated")]
pub struct workspacerootPath;

#[path = "rootPath/Contract.rs"]
pub mod Contract;

#[path = "rootPath/Effect.rs"]
pub mod Effect;

#[path = "rootPath/ImplSurface.rs"]
pub mod ImplSurface;
