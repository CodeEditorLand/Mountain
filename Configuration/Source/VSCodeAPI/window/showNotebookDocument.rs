//! # VSCodeAPI::window::showNotebookDocument: the window.showNotebookDocument tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/window/showNotebookDocument`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/window/showNotebookDocument`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: parses Args and
//!   returns the sky://editor/openDocument event instruction with the extracted
//!   URI.
//! - `windowshowNotebookDocument` (`ImplSurface`) implements
//!   `Surface::Projection::Contract::Surface` under `Surface_Generated`:
//!   `Handle(Args)` delegates to `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not perform the provider call or emit; the
//!   caller owns `RunTime.Environment` and performs it.
//! - `Handle` and `windowshowNotebookDocument` exist only with
//!   `Surface_Generated`.
//!
//! Because: borrowed from
//! Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/
//! MainThreadNotebooks/CreateEffect.rs: 216-386.

/// `windowshowNotebookDocument` implementation of the generated `Surface`
/// contract.
#[cfg(feature = "Surface_Generated")]
pub struct windowshowNotebookDocument;

#[path = "showNotebookDocument/Contract.rs"]
pub mod Contract;

#[path = "showNotebookDocument/Effect.rs"]
pub mod Effect;

#[path = "showNotebookDocument/ImplSurface.rs"]
pub mod ImplSurface;
