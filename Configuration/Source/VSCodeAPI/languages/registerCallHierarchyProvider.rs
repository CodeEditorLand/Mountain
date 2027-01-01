//! # VSCodeAPI::languages::registerCallHierarchyProvider: the languages.registerCallHierarchyProvider tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/languages/registerCallHierarchyProvider`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/languages/registerCallHierarchyProvider`.
//! - `Contract::MATCH::Const`: `exact`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line) naming the stock MainThread owner endpoint.
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: validates JSON
//!   `Args` and returns the typed instruction naming the stock MainThread
//!   endpoint (`surface`, `method`, `endpoint`, `group`, `owner`, `via`, `args`).
//! - `languagesregisterCallHierarchyProvider` (`ImplSurface`) implements `Surface::Projection::Contract::Surface`
//!   under `Surface_Generated`: `Handle(Args)` delegates to
//!   `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure instruction only: it does not execute the stock endpoint, mutate
//!   renderer state, or reimplement any stock registration/factory logic; the
//!   generated dispatch routes the instruction to the stock renderer owner.
//! - `Handle` and `languagesregisterCallHierarchyProvider` exist only with `Surface_Generated`.
//!
//! Because:
//! the vscode.languages.registerCallHierarchyProvider member is served by the stock MainThreadLanguageFeatures endpoint registerCallHierarchyProvider;
//! the stock extension host and stock workbench renderer own the behavior in-process,
//! and Mountain contributes only the host-boundary instruction for that endpoint.

/// `languagesregisterCallHierarchyProvider` implementation of the generated `Surface` contract.
#[cfg(feature = "Surface_Generated")]
pub struct languagesregisterCallHierarchyProvider;

#[path = "registerCallHierarchyProvider/Contract.rs"]
pub mod Contract;

#[path = "registerCallHierarchyProvider/Effect.rs"]
pub mod Effect;

#[path = "registerCallHierarchyProvider/ImplSurface.rs"]
pub mod ImplSurface;
