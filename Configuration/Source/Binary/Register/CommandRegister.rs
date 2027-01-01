//! # LibraryMountain::Binary::Register::CommandRegister: native command registration
//!
//! ## Contract
//!
//! - `CommandRegister(<ApplicationHandle>, <AppState>, <Relay>) -> Result<(),
//!   String>`: delegates to
//!   `Command::Bootstrap::Registration::RegisterNativeCommands::Fn`, which
//!   registers the local `mountain.*` commands and the route-backed descriptors
//!   from the generated command gateway
//!   (`Command::Registry::Contribution_Gateway_Routed()`).
//! - `MUST` pass the composition's `Relay` through unchanged: relay-owned
//!   routes are registered only when it is `Some`.
//! - Refuses a registration failure: returned as `Err("Failed to register
//!   native commands: <Error>")` (mechanism: `Result`/`map_err`).
//!
//! ## Reactor mode
//!
//! Under `ReactorRegistry` the command registry writers are async, so
//! `RegisterNativeCommands::Fn` is an `async fn`. `CommandRegister` is then an
//! `async fn` too and awaits the registration chain. Default mode keeps the
//! synchronous signature and direct inserts.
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
///
/// Default mode only: the registration chain is synchronous. Under
/// `ReactorRegistry` this is the `async fn` below.
#[cfg(not(feature = "ReactorRegistry"))]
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

/// Registers the native commands with the Tauri application.
///
/// `Relay` is the composition's UI-side command bridge; commands owned by the
/// UI side are registered only when it is `Some`.
///
/// # Reactor mode
///
/// Under `ReactorRegistry` this is an `async fn`: it awaits
/// `RegisterNativeCommands::Fn`, whose `RegisterCommand` writes are typed
/// commands to the command registry reactor. The default mode signature is the
/// synchronous function above.
///
/// # Errors
///
/// Returns `Err("Failed to register native commands: <Error>")` when
/// `Command::Bootstrap::Registration::RegisterNativeCommands::Fn` fails.
#[cfg(feature = "ReactorRegistry")]
pub async fn CommandRegister(
	ApplicationHandle:&tauri::AppHandle,

	AppState:&Arc<ApplicationState>,

	Relay:Composition::Relay,
) -> Result<(), String> {

	Command::Bootstrap::Registration::RegisterNativeCommands::Fn(
		ApplicationHandle,

		AppState,

		Relay,
	)
	.await
	.map_err(|Error| {
		format!("Failed to register native commands: {}", Error)
	})?;

	Ok(())
}

use std::sync::Arc;

use crate::{
	ApplicationState::State::ApplicationState::StateApplicationState as ApplicationState,
	Command::{self, Composition},
};
