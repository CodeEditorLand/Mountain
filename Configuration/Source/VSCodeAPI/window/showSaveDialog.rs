//! # VSCodeAPI::window::showSaveDialog: the window.showSaveDialog tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/window/showSaveDialog`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/window/showSaveDialog`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: parses Args and
//!   returns the UserInterface:ShowSaveDialog instruction with the options
//!   argument.
//! - `windowshowSaveDialog` (`ImplSurface`) implements
//!   `Surface::Projection::Contract::Surface` under `Surface_Generated`:
//!   `Handle(Args)` delegates to `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not perform the provider call or emit; the
//!   caller owns `RunTime.Environment` and performs it.
//! - `Handle` and `windowshowSaveDialog` exist only with `Surface_Generated`.
//!
//! Because: borrowed from
//! Configuration/Source/Track/Effect/CreateEffectForRequest/UserInterface/
//! CreateEffect.rs: 130-146.

/// `windowshowSaveDialog` implementation of the generated `Surface` contract.
#[cfg(feature = "Surface_Generated")]
pub struct windowshowSaveDialog;

#[path = "showSaveDialog/Contract.rs"]
pub mod Contract;

#[path = "showSaveDialog/Effect.rs"]
pub mod Effect;

#[path = "showSaveDialog/ImplSurface.rs"]
pub mod ImplSurface;
