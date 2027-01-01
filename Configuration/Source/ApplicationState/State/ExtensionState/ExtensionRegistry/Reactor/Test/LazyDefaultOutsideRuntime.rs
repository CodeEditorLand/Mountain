//! # LibraryMountain::ApplicationState::State::ExtensionState::ExtensionRegistry::Reactor::Test::LazyDefaultOutsideRuntime: LazyDefaultOutsideRuntime

#[test]
fn Fn() {

	// `default()` must be valid outside a Tokio runtime: both reactor handles
	// start with empty snapshots and spawn nothing.
	let State = ExtensionRegistry::default();

	assert!(State.GetExtensionScanPaths().is_empty());

	assert!(State.GetEnabledProposedAPIs().is_empty());

	assert!(State.GetCommands().is_empty());

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		// The first async write lazily starts the state actor; the snapshot
		// reads below observe the published write.
		State.AddExtensionScanPath(PathBuf::from("/extensions/a")).await;

		assert_eq!(
			State.GetExtensionScanPaths(),

			vec![PathBuf::from("/extensions/a")]
		);

		State
			.EnableProposedAPI("ext.a".to_string(), "api.one".to_string())
			.await;

		assert_eq!(
			State.GetEnabledProposedAPIs().get("ext.a").cloned(),

			Some(vec!["api.one".to_string()])
		);

		assert_eq!(State.GetNextProviderHandle().await, 1);

		assert_eq!(State.GetNextProviderHandle().await, 2);

		assert!(State.GetCommands().is_empty());
	});
}

use std::path::PathBuf;

use crate::ApplicationState::State::ExtensionState::ExtensionRegistry::ExtensionStateExtensionRegistryRow as ExtensionRegistry;
