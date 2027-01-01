//! # VSCodeAPI::window::showErrorMessage: the window.showErrorMessage tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/window/showErrorMessage`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/window/showErrorMessage`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: parses JSON call
//!   arguments (`[message, ...items]`, `{"message": message, "items": [...]}`
//!   or `{"0": message}`) and returns the error instruction
//!   `{"provider":"UserInterface:ShowMessage","severity":"error","message":
//!   message,"items":itemsOrNull,"success":true}`.
//! - `windowshowErrorMessage` (`ImplSurface`) implements `Surface::Projection::Contract::Surface`
//!   under `Surface_Generated`: `Handle(Args)` delegates to
//!   `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not call `Environment.ShowMessage` nor emit
//!   `sky://notification/show`; the caller owns the provider and the emit.
//! - A non-string message becomes the empty string, matching
//!   `UI::NotificationShow::ArgString`.
//! - `Handle` and `windowshowErrorMessage` exist only with `Surface_Generated`.
//!
//! Because: borrowed from
//! `Configuration/Source/RPC/CocoonService/Window/ShowErrorMessage.rs:26`
//! (`Fn` forwards `Request.message` and optional `Request.items` to
//! `Environment.ShowMessage(Severity::Error, ...)` and returns `success:
//! true`), `Configuration/Source/RPC/CocoonService/GenericRequest/
//! Dispatcher.rs:252` (`showErrorMessage` route) and
//! `Configuration/Source/RPC/CocoonService/GenericRequest/WindowDialogs/
//! ShowMessage.rs:30` (shared message/items extraction).

/// `windowshowErrorMessage` implementation of the generated `Surface` contract.
#[cfg(feature = "Surface_Generated")]
pub struct windowshowErrorMessage;

#[path = "showErrorMessage/Contract.rs"]
pub mod Contract;

#[path = "showErrorMessage/Effect.rs"]
pub mod Effect;

#[path = "showErrorMessage/ImplSurface.rs"]
pub mod ImplSurface;
