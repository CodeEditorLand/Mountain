//! # VSCodeAPI::window::showWorkspaceFolderPick: the window.showWorkspaceFolderPick tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`:
//!   `Mountain/VSCodeAPI/window/showWorkspaceFolderPick`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/window/showWorkspaceFolderPick`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: parses Args and
//!   returns the Command:PickWorkspaceFolder instruction with the options
//!   argument.
//! - `windowshowWorkspaceFolderPick` (`ImplSurface`) implements
//!   `Surface::Projection::Contract::Surface` under `Surface_Generated`:
//!   `Handle(Args)` delegates to `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not perform the provider call or emit; the
//!   caller owns `RunTime.Environment` and performs it.
//! - `Handle` and `windowshowWorkspaceFolderPick` exist only with
//!   `Surface_Generated`.
//!
//! Because: borrowed from Configuration/Source/Command/Bootstrap.rs:540-619.

/// `windowshowWorkspaceFolderPick` implementation of the generated `Surface`
/// contract.
#[cfg(feature = "Surface_Generated")]
pub struct windowshowWorkspaceFolderPick;

#[path = "showWorkspaceFolderPick/Contract.rs"]
pub mod Contract;

#[path = "showWorkspaceFolderPick/Effect.rs"]
pub mod Effect;

#[path = "showWorkspaceFolderPick/ImplSurface.rs"]
pub mod ImplSurface;
