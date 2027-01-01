//! # LibraryMountain::ApplicationState::State::ExtensionState::ExtensionRegistry::Reactor::CommandRegistryCommand: CommandRegistryCommand

use tauri::Wry;
use tokio::sync::oneshot;

use crate::Environment::CommandProvider::Types::CommandHandler::TypesCommandHandler as CommandHandler;

/// Typed commands accepted by the command registry reactor.
pub enum CommandRegistryCommand {
	/// Registers or overwrites a command by name.
	RegisterCommand {
		/// Command name to insert or overwrite.
		name: String,

		/// Handler stored under `name`.
		handler: CommandHandler<Wry>,

		/// Completes after the new map snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Removes a command by name; removing an absent command is a no-op.
	UnregisterCommand {
		/// Command name to remove.
		name: String,

		/// Completes after the new map snapshot has been published.
		reply: oneshot::Sender<()>,
	},
}
