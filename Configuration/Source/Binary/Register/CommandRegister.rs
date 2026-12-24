//! # LibraryMountain::Binary::Register::CommandRegister: native command registration
//!
//! ## Contract
//!
//! - `CommandRegister(<ApplicationHandle>, <AppState>, <Relay>) -> Result<(),
//!   String>`: delegates to
//!   `Command::Bootstrap::Registration::RegisterNativeCommands::Fn`, which
//!   registers the local `mountain.*` commands, the routes from
//!   `Command::Registry::Routes()` and the explorer tree-view provider.
//! - `MUST` pass the composition's `Relay` through unchanged: relay-owned
//!   routes are registered only when it is `Some`.
//! - Refuses a registration failure: returned as `Err("Failed to register
//!   native commands: <Error>")` (mechanism: `Result`/`map_err`).
//!
//! ## Limits
//!
//! - `RegisterNativeCommands` currently returns `Ok(())` unconditionally, so
//!   the error branch is latent.
//! - Does not validate or dispatch commands itself; `Command::Bootstrap` owns
//!   registration.

/// Registers the native commands with the Tauri application.
///
/// `Relay` is the composition's UI-side command bridge; commands owned by the
/// UI side are registered only when it is `Some`.
///
/// # Errors
///
/// Returns `Err("Failed to register native commands: <Error>")` when
/// `Command::Bootstrap::Registration::RegisterNativeCommands::Fn` fails.
pub fn CommandRegister(
	ApplicationHandle:&tauri::AppHandle,

	AppState:&Arc<ApplicationState>,

	Relay:Composition::Relay,
) -> Result<(), String> {
	Command::Bootstrap::Registration::RegisterNativeCommands::Fn(
		ApplicationHandle,
		AppState,
		Relay,
	)
	.map_err(|Error| {
		format!("Failed to register native commands: {}", Error)
	})?;

	Ok(())
}

use std::sync::Arc;

use crate::{
	ApplicationState::State::ApplicationState::Struct as ApplicationState,
	Command::{self, Composition},
};
