//! # VSCodeAPI::env::appName: the env.appName tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/env/appName`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/env/appName`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: validates Args as
//!   JSON and returns the constant product name from TauriConfig.
//! - `envappName` (`ImplSurface`) implements
//!   `Surface::Projection::Contract::Surface` under `Surface_Generated`:
//!   `Handle(Args)` delegates to `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not perform the provider call or emit; the
//!   caller owns `RunTime.Environment` and performs it.
//! - `Handle` and `envappName` exist only with `Surface_Generated`.
//!
//! Because: borrowed from
//! Configuration/Source/ProcessManagement/InitializationData.rs:1076.

/// `envappName` implementation of the generated `Surface` contract.
#[cfg(feature = "Surface_Generated")]
pub struct envappName;

#[path = "appName/Contract.rs"]
pub mod Contract;

#[path = "appName/Effect.rs"]
pub mod Effect;

#[path = "appName/ImplSurface.rs"]
pub mod ImplSurface;
