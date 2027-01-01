//! # VSCodeAPI::window::showWarningMessage: the window.showWarningMessage tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/window/showWarningMessage`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/window/showWarningMessage`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: parses JSON call
//!   arguments (`[message, ...items]`, `{"message": message, "items": [...]}`
//!   or `{"0": message}`) and returns the warning instruction
//!   `{"provider":"UserInterface:ShowMessage","severity":"warning","message":
//!   message,"items":itemsOrNull,"success":true}`.
//! - `windowshowWarningMessage` (`ImplSurface`) implements
//!   `Surface::Projection::Contract::Surface` under `Surface_Generated`:
//!   `Handle(Args)` delegates to `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not call `Environment.ShowMessage` nor emit
//!   `sky://notification/show`; the caller owns the provider and the emit.
//! - A non-string message becomes the empty string, matching
//!   `UI::NotificationShow::ArgString`.
//! - `Handle` and `windowshowWarningMessage` exist only with
//!   `Surface_Generated`.
//!
//! Because: borrowed from
//! `Configuration/Source/RPC/CocoonService/Window/ShowWarningMessage.rs:26`
//! (`Fn` forwards `Request.message` and optional `Request.items` to
//! `Environment.ShowMessage(Severity::Warning, ...)` and returns
//! `success: true`), `Configuration/Source/RPC/CocoonService/GenericRequest/
//! Dispatcher.rs:251` (`showWarningMessage` route) and
//! `Configuration/Source/RPC/CocoonService/GenericRequest/WindowDialogs/
//! ShowMessage.rs:30` (shared message/items extraction).

/// `windowshowWarningMessage` implementation of the generated `Surface`
/// contract.
#[cfg(feature = "Surface_Generated")]
pub struct windowshowWarningMessage;

#[path = "showWarningMessage/Contract.rs"]
pub mod Contract;

#[path = "showWarningMessage/Effect.rs"]
pub mod Effect;

#[path = "showWarningMessage/ImplSurface.rs"]
pub mod ImplSurface;
