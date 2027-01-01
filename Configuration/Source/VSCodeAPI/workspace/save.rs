//! # VSCodeAPI::workspace::save: the workspace.save tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/workspace/save`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/workspace/save`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: parses Args and
//!   returns the sky://workspace/save event instruction with the extracted URI.
//! - `workspacesave` (`ImplSurface`) implements
//!   `Surface::Projection::Contract::Surface` under `Surface_Generated`:
//!   `Handle(Args)` delegates to `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not perform the provider call or emit; the
//!   caller owns `RunTime.Environment` and performs it.
//! - `Handle` and `workspacesave` exist only with `Surface_Generated`.
//!
//! Because: borrowed from
//! Configuration/Source/Track/Effect/CreateEffectForRequest/Workspace/
//! CreateEffect.rs: 384-483.

/// `workspacesave` implementation of the generated `Surface` contract.
#[cfg(feature = "Surface_Generated")]
pub struct workspacesave;

#[path = "save/Contract.rs"]
pub mod Contract;

#[path = "save/Effect.rs"]
pub mod Effect;

#[path = "save/ImplSurface.rs"]
pub mod ImplSurface;
