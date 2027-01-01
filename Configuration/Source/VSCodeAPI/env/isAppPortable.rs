//! # VSCodeAPI::env::isAppPortable: the env.isAppPortable tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/env/isAppPortable`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/env/isAppPortable`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: validates Args as
//!   JSON and returns the constant portable flag false.
//! - `envisAppPortable` (`ImplSurface`) implements
//!   `Surface::Projection::Contract::Surface` under `Surface_Generated`:
//!   `Handle(Args)` delegates to `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not perform the provider call or emit; the
//!   caller owns `RunTime.Environment` and performs it.
//! - `Handle` and `envisAppPortable` exist only with `Surface_Generated`.
//!
//! Because: borrowed from
//! Configuration/Source/ProcessManagement/InitializationData.rs:518.

/// `envisAppPortable` implementation of the generated `Surface` contract.
#[cfg(feature = "Surface_Generated")]
pub struct envisAppPortable;

#[path = "isAppPortable/Contract.rs"]
pub mod Contract;

#[path = "isAppPortable/Effect.rs"]
pub mod Effect;

#[path = "isAppPortable/ImplSurface.rs"]
pub mod ImplSurface;
