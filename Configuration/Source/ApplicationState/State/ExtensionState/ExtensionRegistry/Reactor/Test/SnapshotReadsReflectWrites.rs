//! # LibraryMountain::ApplicationState::State::ExtensionState::ExtensionRegistry::Reactor::Test::SnapshotReadsReflectWrites: SnapshotReadsReflectWrites

#[test]
fn Fn() {

	let State = ExtensionRegistry::default();

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		State
			.RegisterCommand(
				"alpha".to_string(),

				CommandHandler::<Wry>::Proxied {
					SideCarIdentifier:"cocoon-main".to_string(),
					CommandIdentifier:"alpha".to_string(),
				},
			)
			.await;

		let Commands = State.GetCommands();

		assert_eq!(Commands.len(), 1);

		assert!(matches!(
			Commands.get("alpha"),

			Some(CommandHandler::Proxied { .. })
		));

		assert!(State.WithCommands(|Map| {
			Map.read("alpha", |_, Handler| {
				matches!(Handler, CommandHandler::Proxied { .. })
			})
			.unwrap_or(false)
		}));

		State.UnregisterCommand("alpha").await;

		assert!(State.GetCommands().is_empty());

		State
			.SetExtensionScanPaths(vec![
				PathBuf::from("/a"),

				PathBuf::from("/b"),
			])
			.await;

		assert_eq!(
			State.GetExtensionScanPaths(),

			vec![PathBuf::from("/a"), PathBuf::from("/b")]
		);

		State.AddExtensionScanPath(PathBuf::from("/c")).await;

		assert_eq!(
			State.GetExtensionScanPaths(),

			vec![PathBuf::from("/a"), PathBuf::from("/b"), PathBuf::from("/c")]
		);

		State
			.EnableProposedAPI("ext.a".to_string(), "api.one".to_string())
			.await;

		assert_eq!(
			State.GetEnabledProposedAPIs().get("ext.a").cloned(),

			Some(vec!["api.one".to_string()])
		);

		State
			.EnableProposedAPI("ext.a".to_string(), "api.two".to_string())
			.await;

		assert_eq!(
			State.GetEnabledProposedAPIs().get("ext.a").cloned(),

			Some(vec!["api.one".to_string(), "api.two".to_string()])
		);

		let mut Replacement = BBTreeMap::new();

		Replacement.insert("ext.b".to_string(), vec!["api.three".to_string()]);

		State.SetEnabledProposedAPIs(Replacement).await;

		let APIs = State.GetEnabledProposedAPIs();

		assert_eq!(APIs.len(), 1);

		assert_eq!(
			APIs.get("ext.b").cloned(),

			Some(vec!["api.three".to_string()])
		);

		assert_eq!(State.GetNextProviderHandle().await, 1);

		assert_eq!(State.GetNextProviderHandle().await, 2);

		assert_eq!(State.GetNextProviderHandle().await, 3);
	});
}

use std::path::PathBuf;

use tauri::Wry;

use crate::{
	ApplicationState::State::ExtensionState::ExtensionRegistry::ExtensionStateExtensionRegistryRow as ExtensionRegistry,
	Environment::CommandProvider::Types::CommandHandler::TypesCommandHandler as CommandHandler,
};

use bbtree::unsync::BBTreeMap;
