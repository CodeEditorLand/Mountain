//! # VSCodeAPI::extensions::all: the extensions.all tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/extensions/all`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/extensions/all`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: validates Args as
//!   JSON and returns the ExtensionManagement:GetAllExtensions read
//!   instruction.
//! - `extensionsall` (`ImplSurface`) implements `Surface::Projection::Contract::Surface`
//!   under `Surface_Generated`: `Handle(Args)` delegates to
//!   `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not perform the provider call or emit; the
//!   caller owns `RunTime.Environment` and performs it.
//! - `Handle` and `extensionsall` exist only with `Surface_Generated`.
//!
//! Because: borrowed from
//! Configuration/Source/Environment/MountainEnvironment.rs:502-523.

/// `extensionsall` implementation of the generated `Surface` contract.
#[cfg(feature = "Surface_Generated")]
pub struct extensionsall;

#[path = "all/Contract.rs"]
pub mod Contract;

#[path = "all/Effect.rs"]
pub mod Effect;

#[path = "all/ImplSurface.rs"]
pub mod ImplSurface;
