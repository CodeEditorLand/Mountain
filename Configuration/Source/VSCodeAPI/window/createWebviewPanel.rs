//! # VSCodeAPI::window::createWebviewPanel: the window.createWebviewPanel tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/window/createWebviewPanel`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/window/createWebviewPanel`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: parses Args and
//!   returns the sky://webview/create event instruction with Args as the
//!   payload.
//! - `windowcreateWebviewPanel` (`ImplSurface`) implements
//!   `Surface::Projection::Contract::Surface` under `Surface_Generated`:
//!   `Handle(Args)` delegates to `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not perform the provider call or emit; the
//!   caller owns `RunTime.Environment` and performs it.
//! - `Handle` and `windowcreateWebviewPanel` exist only with
//!   `Surface_Generated`.
//!
//! Because: borrowed from
//! Configuration/Source/Track/Effect/CreateEffectForRequest/Webview/
//! CreateEffect.rs:469-535.

/// `windowcreateWebviewPanel` implementation of the generated `Surface`
/// contract.
#[cfg(feature = "Surface_Generated")]
pub struct windowcreateWebviewPanel;

#[path = "createWebviewPanel/Contract.rs"]
pub mod Contract;

#[path = "createWebviewPanel/Effect.rs"]
pub mod Effect;

#[path = "createWebviewPanel/ImplSurface.rs"]
pub mod ImplSurface;
