//! # LibraryMountain::ApplicationState::State::ExtensionState::ExtensionRegistry::Reactor::Test::IndependentStateAreas: IndependentStateAreas

#[test]
fn Fn() {

	let First = ExtensionRegistry::default();

	let Second = ExtensionRegistry::default();

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		// Scan paths, enabled proposed APIs, commands and the provider-handle
		// counter are independent state areas: writing one leaves the others
		// unchanged.
		First.SetExtensionScanPaths(vec![PathBuf::from("/first")]).await;

		assert_eq!(
			First.GetExtensionScanPaths(),

			vec![PathBuf::from("/first")]
		);

		assert!(First.GetEnabledProposedAPIs().is_empty());

		assert!(First.GetCommands().is_empty());

		assert_eq!(First.GetNextProviderHandle().await, 1);

		First
			.EnableProposedAPI("ext.a".to_string(), "api.one".to_string())
			.await;

		assert_eq!(
			First.GetExtensionScanPaths(),

			vec![PathBuf::from("/first")]
		);

		assert!(First.GetCommands().is_empty());

		assert_eq!(First.GetNextProviderHandle().await, 2);

		First
			.RegisterCommand(
				"alpha".to_string(),

				CommandHandler::<Wry>::Proxied {
					SideCarIdentifier:"cocoon-main".to_string(),
					CommandIdentifier:"alpha".to_string(),
				},
			)
			.await;

		assert_eq!(
			First.GetExtensionScanPaths(),

			vec![PathBuf::from("/first")]
		);

		assert_eq!(
			First.GetEnabledProposedAPIs().get("ext.a").cloned(),

			Some(vec!["api.one".to_string()])
		);

		assert_eq!(First.GetNextProviderHandle().await, 3);

		// Separate registry instances have separate snapshots, actors and
		// counters.
		assert!(Second.GetExtensionScanPaths().is_empty());

		assert!(Second.GetEnabledProposedAPIs().is_empty());

		assert!(Second.GetCommands().is_empty());

		assert_eq!(Second.GetNextProviderHandle().await, 1);
	});
}

use std::path::PathBuf;

use tauri::Wry;

use crate::{
	ApplicationState::State::ExtensionState::ExtensionRegistry::ExtensionStateExtensionRegistryRow as ExtensionRegistry,
	Environment::CommandProvider::Types::CommandHandler::TypesCommandHandler as CommandHandler,
};
