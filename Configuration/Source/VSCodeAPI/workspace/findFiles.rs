//! # VSCodeAPI::workspace::findFiles: the workspace.findFiles tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/workspace/findFiles`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/workspace/findFiles`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: parses Args and
//!   returns the Workspace:FindFiles instruction with pattern and options.
//! - `workspacefindFiles` (`ImplSurface`) implements `Surface::Projection::Contract::Surface`
//!   under `Surface_Generated`: `Handle(Args)` delegates to
//!   `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not perform the provider call or emit; the
//!   caller owns `RunTime.Environment` and performs it.
//! - `Handle` and `workspacefindFiles` exist only with `Surface_Generated`.
//!
//! Because: borrowed from
//! Configuration/Source/Track/Effect/CreateEffectForRequest/Search/
//! CreateEffect.rs:68-149.

/// `workspacefindFiles` implementation of the generated `Surface` contract.
#[cfg(feature = "Surface_Generated")]
pub struct workspacefindFiles;

#[path = "findFiles/Contract.rs"]
pub mod Contract;

#[path = "findFiles/Effect.rs"]
pub mod Effect;

#[path = "findFiles/ImplSurface.rs"]
pub mod ImplSurface;
