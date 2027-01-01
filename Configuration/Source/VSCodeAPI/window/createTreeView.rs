//! # VSCodeAPI::window::createTreeView: the window.createTreeView tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/window/createTreeView`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/window/createTreeView`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: parses Args and
//!   returns the sky://tree-view/create event instruction with viewId and
//!   options.
//! - `windowcreateTreeView` (`ImplSurface`) implements
//!   `Surface::Projection::Contract::Surface` under `Surface_Generated`:
//!   `Handle(Args)` delegates to `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not register the view nor emit; the caller
//!   owns `RunTime.Environment` and performs both.
//! - `Handle` and `windowcreateTreeView` exist only with `Surface_Generated`.
//!
//! Because: borrowed from
//! `Configuration/Source/Environment/TreeViewProvider/Registration.rs:46-112`
//! (`RegisterTreeDataProvider` inserts the view and emits `TreeViewCreate`).

/// `windowcreateTreeView` implementation of the generated `Surface` contract.
#[cfg(feature = "Surface_Generated")]
pub struct windowcreateTreeView;

#[path = "createTreeView/Contract.rs"]
pub mod Contract;

#[path = "createTreeView/Effect.rs"]
pub mod Effect;

#[path = "createTreeView/ImplSurface.rs"]
pub mod ImplSurface;
