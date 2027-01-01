//! # VSCodeAPI::env::uriScheme: the env.uriScheme tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/env/uriScheme`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/env/uriScheme`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: validates Args as
//!   JSON and returns the resolved product URI scheme from
//!   `EnvironmentProvider::ResolveURIScheme` (`ProductURLProtocol`, lowercased
//!   and validated, default `fiddee`).
//! - `envuriScheme` (`ImplSurface`) implements `Surface::Projection::Contract::Surface`
//!   under `Surface_Generated`: `Handle(Args)` delegates to
//!   `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not perform the provider call or emit; the
//!   caller owns `RunTime.Environment` and performs it.
//! - `Handle` and `envuriScheme` exist only with `Surface_Generated`.
//!
//! Because: borrowed from
//! Configuration/Source/ProcessManagement/InitializationData.rs:460,1096.

/// `envuriScheme` implementation of the generated `Surface` contract.
#[cfg(feature = "Surface_Generated")]
pub struct envuriScheme;

#[path = "uriScheme/Contract.rs"]
pub mod Contract;

#[path = "uriScheme/Effect.rs"]
pub mod Effect;

#[path = "uriScheme/ImplSurface.rs"]
pub mod ImplSurface;
