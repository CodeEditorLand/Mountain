//! # VSCodeAPI::window::withProgress: the window.withProgress tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/window/withProgress`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/window/withProgress`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: parses Args and
//!   returns the UserInterface:WithProgress instruction with title, location
//!   and cancellable.
//! - `windowwithProgress` (`ImplSurface`) implements `Surface::Projection::Contract::Surface`
//!   under `Surface_Generated`: `Handle(Args)` delegates to
//!   `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not perform the provider call or emit; the
//!   caller owns `RunTime.Environment` and performs it.
//! - `Handle` and `windowwithProgress` exist only with `Surface_Generated`.
//!
//! Because: borrowed from
//! Configuration/Source/Track/Effect/CreateEffectForRequest/UserInterface/
//! CreateEffect.rs: 266-303.

/// `windowwithProgress` implementation of the generated `Surface` contract.
#[cfg(feature = "Surface_Generated")]
pub struct windowwithProgress;

#[path = "withProgress/Contract.rs"]
pub mod Contract;

#[path = "withProgress/Effect.rs"]
pub mod Effect;

#[path = "withProgress/ImplSurface.rs"]
pub mod ImplSurface;
