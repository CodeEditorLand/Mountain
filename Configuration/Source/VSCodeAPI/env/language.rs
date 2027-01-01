//! # VSCodeAPI::env::language: the env.language tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/env/language`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/env/language`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: validates Args as
//!   JSON and returns the resolved UI language from
//!   `EnvironmentProvider::ResolveLanguage` (`VSCODE_NLS_CONFIG`/`VSLANG`/
//!   `LC_ALL`/`LANG`, normalized, default `en`).
//! - `envlanguage` (`ImplSurface`) implements `Surface::Projection::Contract::Surface`
//!   under `Surface_Generated`: `Handle(Args)` delegates to
//!   `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not perform the provider call or emit; the
//!   caller owns `RunTime.Environment` and performs it.
//! - Does not read the `locale` configuration setting (the synchronous tile has
//!   no environment); the ext-host `env.language` comes from the init-data
//!   `environment.appLanguage`, which uses the full `GetLanguage` resolution.
//! - `Handle` and `envlanguage` exist only with `Surface_Generated`.
//!
//! Because: borrowed from
//! Configuration/Source/ProcessManagement/InitializationData.rs:462,1090.

/// `envlanguage` implementation of the generated `Surface` contract.
#[cfg(feature = "Surface_Generated")]
pub struct envlanguage;

#[path = "language/Contract.rs"]
pub mod Contract;

#[path = "language/Effect.rs"]
pub mod Effect;

#[path = "language/ImplSurface.rs"]
pub mod ImplSurface;
