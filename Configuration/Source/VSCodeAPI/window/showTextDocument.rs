//! # VSCodeAPI::window::showTextDocument: the window.showTextDocument tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/window/showTextDocument`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/window/showTextDocument`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: parses Args and
//!   returns the sky://window/showTextDocument event instruction with the
//!   extracted URI.
//! - `windowshowTextDocument` (`ImplSurface`) implements
//!   `Surface::Projection::Contract::Surface` under `Surface_Generated`:
//!   `Handle(Args)` delegates to `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not perform the provider call or emit; the
//!   caller owns `RunTime.Environment` and performs it.
//! - `Handle` and `windowshowTextDocument` exist only with `Surface_Generated`.
//!
//! Because: borrowed from
//! Configuration/Source/Track/Effect/CreateEffectForRequest/Workspace/
//! CreateEffect.rs: 98-134.

/// `windowshowTextDocument` implementation of the generated `Surface` contract.
#[cfg(feature = "Surface_Generated")]
pub struct windowshowTextDocument;

#[path = "showTextDocument/Contract.rs"]
pub mod Contract;

#[path = "showTextDocument/Effect.rs"]
pub mod Effect;

#[path = "showTextDocument/ImplSurface.rs"]
pub mod ImplSurface;
