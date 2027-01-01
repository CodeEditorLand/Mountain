//! # VSCodeAPI::window::showQuickPick: the window.showQuickPick tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/window/showQuickPick`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/window/showQuickPick`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: parses Args and
//!   returns the UserInterface:ShowQuickPick instruction with items and
//!   options.
//! - `windowshowQuickPick` (`ImplSurface`) implements `Surface::Projection::Contract::Surface`
//!   under `Surface_Generated`: `Handle(Args)` delegates to
//!   `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not perform the provider call or emit; the
//!   caller owns `RunTime.Environment` and performs it.
//! - `Handle` and `windowshowQuickPick` exist only with `Surface_Generated`.
//!
//! Because: borrowed from
//! Configuration/Source/Track/Effect/CreateEffectForRequest/UserInterface/
//! CreateEffect.rs: 58-93.

/// `windowshowQuickPick` implementation of the generated `Surface` contract.
#[cfg(feature = "Surface_Generated")]
pub struct windowshowQuickPick;

#[path = "showQuickPick/Contract.rs"]
pub mod Contract;

#[path = "showQuickPick/Effect.rs"]
pub mod Effect;

#[path = "showQuickPick/ImplSurface.rs"]
pub mod ImplSurface;
