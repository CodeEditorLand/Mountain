//! # VSCodeAPI::languages::setLanguageConfiguration: the languages.setLanguageConfiguration tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`:
//!   `Mountain/VSCodeAPI/languages/setLanguageConfiguration`.
//! - `Contract::SURFACE::Const`:
//!   `VSCodeAPI/languages/setLanguageConfiguration`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: parses Args and
//!   returns the sky://language/configure event instruction with language and
//!   configuration.
//! - `languagessetLanguageConfiguration` (`ImplSurface`) implements
//!   `Surface::Projection::Contract::Surface` under `Surface_Generated`:
//!   `Handle(Args)` delegates to `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not perform the provider call or emit; the
//!   caller owns `RunTime.Environment` and performs it.
//! - `Handle` and `languagessetLanguageConfiguration` exist only with
//!   `Surface_Generated`.
//!
//! Because: borrowed from
//! Configuration/Source/Track/Effect/CreateEffectForRequest/Languages/
//! CreateEffect.rs: 190-271.

/// `languagessetLanguageConfiguration` implementation of the generated
/// `Surface` contract.
#[cfg(feature = "Surface_Generated")]
pub struct languagessetLanguageConfiguration;

#[path = "setLanguageConfiguration/Contract.rs"]
pub mod Contract;

#[path = "setLanguageConfiguration/Effect.rs"]
pub mod Effect;

#[path = "setLanguageConfiguration/ImplSurface.rs"]
pub mod ImplSurface;
