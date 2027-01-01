//! # LibraryMountain::Command::Relay::SkyCommandRelay: Sky relay record
//!
//! ## Contract
//!
//! - `RelaySkyCommandRelay` holds the application handle used to resolve the
//!   `main` webview per call; `Struct::New(ApplicationHandle)` builds it.
//! - `RelaySkyCommandRelay` implements `CommandRelay::RelayCommandRelay`:
//!   resolves the `main` webview window per call and emits
//!   `sky://command/execute` with `{ args, id }` for `Execute`, or `{
//!   RequestIdentifier, Payload: { args, id } }` for `ExecuteAwait` through
//!   `UserInterfaceProvider::Request::SendUserInterfaceRequest::Fn`, which
//!   awaits the matching `ResolveUIRequest` reply (300 s timeout).
//!
//! ## Limits
//!
//! - Does not hold or cache the main window: it is resolved from the handle on
//!   each call.
//! - Does not implement any command itself; it only emits to Sky.

/// Relay constructor.
pub mod New;

/// `CommandRelay::RelayCommandRelay` implementation.
pub mod ImplCommandRelay;

/// Relay for a composition that carries a Sky workbench.
///
/// Emits `sky://command/execute`, which
/// `Element/Sky/Source/Function/Sky/Bridge/InstallCommands.ts` maps onto
/// `ICommandService.executeCommand`.
pub struct RelaySkyCommandRelay {
	/// The application handle used to resolve the `main` webview per call.
	ApplicationHandle: AppHandle<Wry>,
}

use tauri::{AppHandle, Wry};
