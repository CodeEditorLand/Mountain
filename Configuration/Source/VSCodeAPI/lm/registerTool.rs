//! # VSCodeAPI::lm::registerTool: the lm.registerTool tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/lm/registerTool`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/lm/registerTool`.
//! - `Contract::MATCH::Const`: `exact`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line) naming the stock MainThread owner endpoint.
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: validates JSON
//!   `Args` and returns the typed instruction naming the stock MainThread
//!   endpoint (`surface`, `method`, `endpoint`, `group`, `owner`, `via`, `args`).
//! - `lmregisterTool` (`ImplSurface`) implements `Surface::Projection::Contract::Surface`
//!   under `Surface_Generated`: `Handle(Args)` delegates to
//!   `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure instruction only: it does not execute the stock endpoint, mutate
//!   renderer state, or reimplement any stock registration/factory logic; the
//!   generated dispatch routes the instruction to the stock renderer owner.
//! - `Handle` and `lmregisterTool` exist only with `Surface_Generated`.
//!
//! Because:
//! the vscode.lm.registerTool member is served by the stock ExtHostLanguageModels endpoint registerTool;
//! the stock extension host and stock workbench renderer own the behavior in-process,
//! and Mountain contributes only the host-boundary instruction for that endpoint.

/// `lmregisterTool` implementation of the generated `Surface` contract.
#[cfg(feature = "Surface_Generated")]
pub struct lmregisterTool;

#[path = "registerTool/Contract.rs"]
pub mod Contract;

#[path = "registerTool/Effect.rs"]
pub mod Effect;

#[path = "registerTool/ImplSurface.rs"]
pub mod ImplSurface;
