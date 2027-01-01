//! # VSCodeAPI::languages::setTextDocumentLanguage: the languages.setTextDocumentLanguage tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`:
//!   `Mountain/VSCodeAPI/languages/setTextDocumentLanguage`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/languages/setTextDocumentLanguage`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: parses Args and
//!   returns the sky://languages/setDocumentLanguage event instruction with uri
//!   and languageId.
//! - `languagessetTextDocumentLanguage` (`ImplSurface`) implements
//!   `Surface::Projection::Contract::Surface` under `Surface_Generated`:
//!   `Handle(Args)` delegates to `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not perform the provider call or emit; the
//!   caller owns `RunTime.Environment` and performs it.
//! - `Handle` and `languagessetTextDocumentLanguage` exist only with
//!   `Surface_Generated`.
//!
//! Because: borrowed from
//! Configuration/Source/Track/Effect/CreateEffectForRequest/Languages/
//! CreateEffect.rs: 274-306.

/// `languagessetTextDocumentLanguage` implementation of the generated `Surface`
/// contract.
#[cfg(feature = "Surface_Generated")]
pub struct languagessetTextDocumentLanguage;

#[path = "setTextDocumentLanguage/Contract.rs"]
pub mod Contract;

#[path = "setTextDocumentLanguage/Effect.rs"]
pub mod Effect;

#[path = "setTextDocumentLanguage/ImplSurface.rs"]
pub mod ImplSurface;
