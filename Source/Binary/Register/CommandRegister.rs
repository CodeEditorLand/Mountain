//! # Command Register Module
//!
//! Registers native commands with the Tauri application.

use std::sync::Arc;

use crate::{
	ApplicationState::State::ApplicationState::ApplicationState,
	Command::{self, Relay::CommandRelay},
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

	Relay:Option<Arc<dyn CommandRelay>>,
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
