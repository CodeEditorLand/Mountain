//! # VSCodeAPI::env::appHost: the env.appHost tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/env/appHost`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/env/appHost`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: validates Args as
//!   JSON and returns the constant appHost "desktop".
//! - `envappHost` (`ImplSurface`) implements
//!   `Surface::Projection::Contract::Surface` under `Surface_Generated`:
//!   `Handle(Args)` delegates to `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not perform the provider call or emit; the
//!   caller owns `RunTime.Environment` and performs it.
//! - `Handle` and `envappHost` exist only with `Surface_Generated`.
//!
//! Because: borrowed from
//! Configuration/Source/ProcessManagement/InitializationData.rs:461,1072.

/// `envappHost` implementation of the generated `Surface` contract.
#[cfg(feature = "Surface_Generated")]
pub struct envappHost;

#[path = "appHost/Contract.rs"]
pub mod Contract;

#[path = "appHost/Effect.rs"]
pub mod Effect;

#[path = "appHost/ImplSurface.rs"]
pub mod ImplSurface;
