//! # LibraryMountain::ApplicationState::State::ExtensionState::ExtensionRegistry::Reactor::Test::ConcurrentWrites: ConcurrentWrites

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_multi_thread()
		.worker_threads(4)
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		// All writers race the very first write, so they race both lazy actor
		// starts as well as each other's command-map updates.
		let State = ExtensionRegistry::default();

		let mut Tasks = Vec::new();

		for Index in 0..32 {
			let State = State.clone();

			Tasks.push(tokio::spawn(async move {
				let CommandName = format!("cmd-{Index}");

				State
					.RegisterCommand(
						CommandName.clone(),

						CommandHandler::<Wry>::Proxied {
							SideCarIdentifier:"cocoon-main".to_string(),
							CommandIdentifier:CommandName,
						},
					)
					.await;

				State
					.AddExtensionScanPath(PathBuf::from(format!(
						"/ext/{Index}"
					)))
					.await;

				State
					.EnableProposedAPI(
						format!("ext-{Index}"),

						format!("api-{Index}"),
					)
					.await;

				State.GetNextProviderHandle().await
			}));
		}

		let mut Handles = Vec::new();

		for Task in Tasks {
			Handles.push(Task.await.expect("writer task"));
		}

		Handles.sort_unstable();

		assert_eq!(Handles, (1..=32).collect::<Vec<u32>>());

		let Commands = State.GetCommands();

		assert_eq!(Commands.len(), 32);

		for Index in 0..32 {
			assert!(
				Commands.contains_key(&format!("cmd-{Index}")),

				"missing cmd-{Index}"
			);
		}

		let Paths = State.GetExtensionScanPaths();

		assert_eq!(Paths.len(), 32);

		for Index in 0..32 {
			assert!(
				Paths.contains(&PathBuf::from(format!("/ext/{Index}"))),

				"missing /ext/{Index}"
			);
		}

		let APIs = State.GetEnabledProposedAPIs();

		assert_eq!(APIs.len(), 32);

		for Index in 0..32 {
			assert_eq!(
				APIs.get(&format!("ext-{Index}")).cloned(),

				Some(vec![format!("api-{Index}")]),

				"missing ext-{Index}"
			);
		}

		// Concurrent appends to the same extension's API list are serialized by
		// the state actor, so no appended name is lost.
		let mut SharedTasks = Vec::new();

		for Index in 0..16 {
			let State = State.clone();

			SharedTasks.push(tokio::spawn(async move {
				State
					.EnableProposedAPI(
						"shared".to_string(),

						format!("shared-api-{Index}"),
					)
					.await;
			}));
		}

		for Task in SharedTasks {
			Task.await.expect("shared writer task");
		}

		let Shared = State
			.GetEnabledProposedAPIs()
			.get("shared")
			.cloned()
			.expect("shared extension list");

		assert_eq!(Shared.len(), 16);

		for Index in 0..16 {
			assert!(
				Shared.contains(&format!("shared-api-{Index}")),

				"missing shared-api-{Index}"
			);
		}
	});
}

use std::path::PathBuf;

use tauri::Wry;

use crate::{
	ApplicationState::State::ExtensionState::ExtensionRegistry::ExtensionStateExtensionRegistryRow as ExtensionRegistry,
	Environment::CommandProvider::Types::CommandHandler::TypesCommandHandler as CommandHandler,
};
