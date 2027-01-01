//! # VSCodeAPI::window::showInformationMessage: the window.showInformationMessage tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`:
//!   `Mountain/VSCodeAPI/window/showInformationMessage`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/window/showInformationMessage`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: parses JSON call
//!   arguments (`[message, ...items]`, `{"message": message, "items": [...]}`
//!   or `{"0": message}`) and returns the message instruction
//!   `{"provider":"UserInterface:ShowMessage","severity":"info","message":
//!   message,"items":itemsOrNull,"success":true}`.
//! - `windowshowInformationMessage` (`ImplSurface`) implements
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
//! - `Handle` and `windowshowInformationMessage` exist only with
//!   `Surface_Generated`.
//!
//! Because: borrowed from
//! `Configuration/Source/RPC/CocoonService/Window/ShowInformationMessage.rs:
//! 31-60` (`Fn` forwards `Request.message` and optional `Request.items` to
//! `Environment.ShowMessage(Severity::Info, ...)` and returns `success: true`),
//! `Configuration/Source/RPC/CocoonService/GenericRequest/Dispatcher.rs:185,
//! 317` (`showInformation` route) and
//! `Configuration/Source/IPC/WindServiceHandlers/UI/NotificationShow.rs:42`
//! (`notification:show` emits `sky://notification/show`).

/// `windowshowInformationMessage` implementation of the generated `Surface`
/// contract.
#[cfg(feature = "Surface_Generated")]
pub struct windowshowInformationMessage;

#[path = "showInformationMessage/Contract.rs"]
pub mod Contract;

#[path = "showInformationMessage/Effect.rs"]
pub mod Effect;

#[path = "showInformationMessage/ImplSurface.rs"]
pub mod ImplSurface;
