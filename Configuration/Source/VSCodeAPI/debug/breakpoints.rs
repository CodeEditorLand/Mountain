//! # VSCodeAPI::debug::breakpoints: the debug.breakpoints tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/debug/breakpoints`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/debug/breakpoints`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: validates Args as
//!   JSON and returns the Debug:GetBreakpoints read instruction.
//! - `debugbreakpoints` (`ImplSurface`) implements
//!   `Surface::Projection::Contract::Surface` under `Surface_Generated`:
//!   `Handle(Args)` delegates to `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not perform the provider call or emit; the
//!   caller owns `RunTime.Environment` and performs it.
//! - `Handle` and `debugbreakpoints` exist only with `Surface_Generated`.
//!
//! Because: borrowed from
//! Configuration/Source/ApplicationState/State/FeatureState/Debug.rs:291-303.

/// `debugbreakpoints` implementation of the generated `Surface` contract.
#[cfg(feature = "Surface_Generated")]
pub struct debugbreakpoints;

#[path = "breakpoints/Contract.rs"]
pub mod Contract;

#[path = "breakpoints/Effect.rs"]
pub mod Effect;

#[path = "breakpoints/ImplSurface.rs"]
pub mod ImplSurface;
