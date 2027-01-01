//! # VSCodeAPI::window::showOpenDialog: the window.showOpenDialog tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/window/showOpenDialog`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/window/showOpenDialog`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: parses Args and
//!   returns the UserInterface:ShowOpenDialog instruction with the options
//!   argument.
//! - `windowshowOpenDialog` (`ImplSurface`) implements
//!   `Surface::Projection::Contract::Surface` under `Surface_Generated`:
//!   `Handle(Args)` delegates to `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not perform the provider call or emit; the
//!   caller owns `RunTime.Environment` and performs it.
//! - `Handle` and `windowshowOpenDialog` exist only with `Surface_Generated`.
//!
//! Because: borrowed from
//! Configuration/Source/Track/Effect/CreateEffectForRequest/UserInterface/
//! CreateEffect.rs: 112-128.

/// `windowshowOpenDialog` implementation of the generated `Surface` contract.
#[cfg(feature = "Surface_Generated")]
pub struct windowshowOpenDialog;

#[path = "showOpenDialog/Contract.rs"]
pub mod Contract;

#[path = "showOpenDialog/Effect.rs"]
pub mod Effect;

#[path = "showOpenDialog/ImplSurface.rs"]
pub mod ImplSurface;
