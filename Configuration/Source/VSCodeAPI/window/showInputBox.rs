//! # VSCodeAPI::window::showInputBox: the window.showInputBox tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/window/showInputBox`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/window/showInputBox`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: parses Args and
//!   returns the UserInterface:ShowInputBox instruction with the options
//!   argument.
//! - `windowshowInputBox` (`ImplSurface`) implements
//!   `Surface::Projection::Contract::Surface` under `Surface_Generated`:
//!   `Handle(Args)` delegates to `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not perform the provider call or emit; the
//!   caller owns `RunTime.Environment` and performs it.
//! - `Handle` and `windowshowInputBox` exist only with `Surface_Generated`.
//!
//! Because: borrowed from
//! Configuration/Source/Track/Effect/CreateEffectForRequest/UserInterface/
//! CreateEffect.rs: 95-110.

/// `windowshowInputBox` implementation of the generated `Surface` contract.
#[cfg(feature = "Surface_Generated")]
pub struct windowshowInputBox;

#[path = "showInputBox/Contract.rs"]
pub mod Contract;

#[path = "showInputBox/Effect.rs"]
pub mod Effect;

#[path = "showInputBox/ImplSurface.rs"]
pub mod ImplSurface;
