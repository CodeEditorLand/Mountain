//! # LibraryMountain::ApplicationState::State::ExtensionState::ExtensionRegistry::Reactor::Test::UnregisterCommandBehaviorParity: UnregisterCommandBehaviorParity

#[test]
fn Fn() {
	let State = ExtensionRegistry::default();

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		// Unregistering an absent command is a no-op.
		State.UnregisterCommand("missing").await;

		assert!(State.GetCommands().is_empty());

		// Registration overwrites a same-named command.
		State
			.RegisterCommand(
				"dup".to_string(),
				CommandHandler::<Wry>::Proxied {
					SideCarIdentifier: "one".to_string(),
					CommandIdentifier: "dup".to_string(),
				},
			)
			.await;

		State
			.RegisterCommand(
				"dup".to_string(),
				CommandHandler::<Wry>::Proxied {
					SideCarIdentifier: "two".to_string(),
					CommandIdentifier: "dup".to_string(),
				},
			)
			.await;

		let Commands = State.GetCommands();

		assert_eq!(Commands.len(), 1);

		match Commands.get("dup") {
			Some(CommandHandler::Proxied { SideCarIdentifier, .. }) => {
				assert_eq!(SideCarIdentifier, "two")
			},

			_ => panic!("expected the overwritten proxied handler"),
		}

		// Unregistering removes the command; repeating it is a no-op.
		State.UnregisterCommand("dup").await;

		assert!(State.GetCommands().is_empty());

		State.UnregisterCommand("dup").await;

		assert!(State.GetCommands().is_empty());
	});
}

use tauri::Wry;

use crate::{
	ApplicationState::State::ExtensionState::ExtensionRegistry::ExtensionStateExtensionRegistryRow as ExtensionRegistry,
	Environment::CommandProvider::Types::CommandHandler::TypesCommandHandler as CommandHandler,
};
