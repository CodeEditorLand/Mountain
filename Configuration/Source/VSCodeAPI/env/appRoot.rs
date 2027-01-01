//! # VSCodeAPI::env::appRoot: the env.appRoot tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/env/appRoot`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/env/appRoot`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: validates Args as
//!   JSON and returns the Environment:GetValue read instruction for key
//!   appRoot.
//! - `envappRoot` (`ImplSurface`) implements
//!   `Surface::Projection::Contract::Surface` under `Surface_Generated`:
//!   `Handle(Args)` delegates to `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not perform the provider call or emit; the
//!   caller owns `RunTime.Environment` and performs it.
//! - `Handle` and `envappRoot` exist only with `Surface_Generated`.
//!
//! Because: borrowed from
//! Configuration/Source/ProcessManagement/InitializationData.rs:453,1078.

/// `envappRoot` implementation of the generated `Surface` contract.
#[cfg(feature = "Surface_Generated")]
pub struct envappRoot;

#[path = "appRoot/Contract.rs"]
pub mod Contract;

#[path = "appRoot/Effect.rs"]
pub mod Effect;

#[path = "appRoot/ImplSurface.rs"]
pub mod ImplSurface;
