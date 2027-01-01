//! # VSCodeAPI::env::uiKind: the env.uiKind tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/env/uiKind`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/env/uiKind`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: validates Args as
//!   JSON and returns the constant UIKind.Desktop numeric value 1.
//! - `envuiKind` (`ImplSurface`) implements
//!   `Surface::Projection::Contract::Surface` under `Surface_Generated`:
//!   `Handle(Args)` delegates to `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not perform the provider call or emit; the
//!   caller owns `RunTime.Environment` and performs it.
//! - `Handle` and `envuiKind` exist only with `Surface_Generated`.
//!
//! Because: borrowed from
//! Configuration/Source/ProcessManagement/InitializationData.rs:1138.

/// `envuiKind` implementation of the generated `Surface` contract.
#[cfg(feature = "Surface_Generated")]
pub struct envuiKind;

#[path = "uiKind/Contract.rs"]
pub mod Contract;

#[path = "uiKind/Effect.rs"]
pub mod Effect;

#[path = "uiKind/ImplSurface.rs"]
pub mod ImplSurface;
