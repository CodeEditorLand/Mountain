//! # VSCodeAPI::env::remoteName: the env.remoteName tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/env/remoteName`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/env/remoteName`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: validates Args as
//!   JSON and returns JSON null because the environment is not remote.
//! - `Struct` (`ImplSurface`) implements `Surface::Projection::Contract::Surface`
//!   under `Surface_Generated`: `Handle(Args)` delegates to
//!   `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not perform the provider call or emit; the
//!   caller owns `RunTime.Environment` and performs it.
//! - `Handle` and `Struct` exist only with `Surface_Generated`.
//!
//! Because: borrowed from
//! Configuration/Source/ProcessManagement/InitializationData.rs:1116-1123.

/// `Struct` implementation of the generated `Surface` contract.
#[cfg(feature = "Surface_Generated")]
pub struct envremoteName;

#[path = "remoteName/Contract.rs"]
pub mod Contract;

#[path = "remoteName/Effect.rs"]
pub mod Effect;

#[path = "remoteName/ImplSurface.rs"]
pub mod ImplSurface;
