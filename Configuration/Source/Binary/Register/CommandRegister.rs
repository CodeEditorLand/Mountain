//! # Mountain::Binary::Register::CommandRegister
//!
//! ## What this is
//!
//! Registers native commands with the Tauri application by delegating to
//! `Command::Bootstrap::RegisterNativeCommands` (TreeView, language features,
//! SCM, keybinding and UI request dispatchers); UI-owned commands are
//! registered only when the composition carries a relay.
//!
//! ## What it refuses
//!
//! - Registration failures: `"Failed to register native commands: …"`.

use std::sync::Arc;

use crate::{
	ApplicationState::State::ApplicationState::ApplicationState,
	Command::{self, Composition},
};

/// Registers all native commands with the Tauri application.
///
/// # Arguments
///
/// * `ApplicationHandle` - The Tauri application handle
/// * `AppState` - The application state structure
/// * `Relay` - The composition's UI-side command bridge, or `None` where the
///   composition carries no workbench. Commands owned by the UI side are
///   registered only when a relay is present.
///
/// # Returns
///
/// A `Result` indicating success or failure.
///
/// # Registered Commands
///
/// This function delegates to `Command::Bootstrap::RegisterNativeCommands`
/// which registers all native commands for frontend communication:
/// - TreeView commands (GetTreeViewChildren)
/// - Language features (ProvideHover, ProvideCompletions, ProvideDefinition,
///   ProvideReferences)
/// - Source Control Management commands
/// - Keybinding commands
/// - UI request dispatchers (DispatchFrontendCommand, ResolveUIRequest)
///
/// # Errors
///
/// Returns an error if command registration fails.
pub fn CommandRegister(
	ApplicationHandle:&tauri::AppHandle,

	AppState:&Arc<ApplicationState>,

	Relay:Composition::Relay,
) -> Result<(), String> {
	Command::Bootstrap::RegisterNativeCommands(
		ApplicationHandle,
		AppState,
		Relay,
	)
	.map_err(|Error| {
		format!("Failed to register native commands: {}", Error)
	})?;

	Ok(())
}
