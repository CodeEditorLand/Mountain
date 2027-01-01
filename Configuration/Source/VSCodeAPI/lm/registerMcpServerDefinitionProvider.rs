//! # VSCodeAPI::lm::registerMcpServerDefinitionProvider: the lm.registerMcpServerDefinitionProvider tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/lm/registerMcpServerDefinitionProvider`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/lm/registerMcpServerDefinitionProvider`.
//! - `Contract::MATCH::Const`: `exact`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line) naming the stock MainThread owner endpoint.
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: validates JSON
//!   `Args` and returns the typed instruction naming the stock MainThread
//!   endpoint (`surface`, `method`, `endpoint`, `group`, `owner`, `via`, `args`).
//! - `lmregisterMcpServerDefinitionProvider` (`ImplSurface`) implements `Surface::Projection::Contract::Surface`
//!   under `Surface_Generated`: `Handle(Args)` delegates to
//!   `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure instruction only: it does not execute the stock endpoint, mutate
//!   renderer state, or reimplement any stock registration/factory logic; the
//!   generated dispatch routes the instruction to the stock renderer owner.
//! - `Handle` and `lmregisterMcpServerDefinitionProvider` exist only with `Surface_Generated`.
//!
//! Because:
//! the vscode.lm.registerMcpServerDefinitionProvider member is served by the stock ExtHostLanguageModels endpoint registerMcpServerDefinitionProvider;
//! the stock extension host and stock workbench renderer own the behavior in-process,
//! and Mountain contributes only the host-boundary instruction for that endpoint.

/// `lmregisterMcpServerDefinitionProvider` implementation of the generated `Surface` contract.
#[cfg(feature = "Surface_Generated")]
pub struct lmregisterMcpServerDefinitionProvider;

#[path = "registerMcpServerDefinitionProvider/Contract.rs"]
pub mod Contract;

#[path = "registerMcpServerDefinitionProvider/Effect.rs"]
pub mod Effect;

#[path = "registerMcpServerDefinitionProvider/ImplSurface.rs"]
pub mod ImplSurface;
