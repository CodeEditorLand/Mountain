//! # VSCodeAPI::workspace::isTrusted: the workspace.isTrusted tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/workspace/isTrusted`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/workspace/isTrusted`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: validates Args as
//!   JSON and returns the Workspace:GetTrustStatus read instruction.
//! - `workspaceisTrusted` (`ImplSurface`) implements
//!   `Surface::Projection::Contract::Surface` under `Surface_Generated`:
//!   `Handle(Args)` delegates to `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not perform the provider call or emit; the
//!   caller owns `RunTime.Environment` and performs it.
//! - `Handle` and `workspaceisTrusted` exist only with `Surface_Generated`.
//!
//! Because: borrowed from
//! Configuration/Source/ApplicationState/State/WorkspaceState/WorkspaceState.
//! rs:103-116.

/// `workspaceisTrusted` implementation of the generated `Surface` contract.
#[cfg(feature = "Surface_Generated")]
pub struct workspaceisTrusted;

#[path = "isTrusted/Contract.rs"]
pub mod Contract;

#[path = "isTrusted/Effect.rs"]
pub mod Effect;

#[path = "isTrusted/ImplSurface.rs"]
pub mod ImplSurface;
