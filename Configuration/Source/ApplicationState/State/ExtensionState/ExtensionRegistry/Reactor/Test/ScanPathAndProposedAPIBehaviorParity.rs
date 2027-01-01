//! # LibraryMountain::ApplicationState::State::ExtensionState::ExtensionRegistry::Reactor::Test::ScanPathAndProposedAPIBehaviorParity: ScanPathAndProposedAPIBehaviorParity

#[test]
fn Fn() {

	let State = ExtensionRegistry::default();

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		// `AddExtensionScanPath` appends without deduplicating; `Set` replaces.
		State.AddExtensionScanPath(PathBuf::from("/a")).await;

		State.AddExtensionScanPath(PathBuf::from("/a")).await;

		assert_eq!(
			State.GetExtensionScanPaths(),

			vec![PathBuf::from("/a"), PathBuf::from("/a")]
		);

		State.SetExtensionScanPaths(vec![PathBuf::from("/b")]).await;

		assert_eq!(State.GetExtensionScanPaths(), vec![PathBuf::from("/b")]);

		// `EnableProposedAPI` creates an absent list and appends in order.
		State
			.EnableProposedAPI("ext.a".to_string(), "api.one".to_string())
			.await;

		State
			.EnableProposedAPI("ext.a".to_string(), "api.two".to_string())
			.await;

		State
			.EnableProposedAPI("ext.b".to_string(), "api.three".to_string())
			.await;

		let APIs = State.GetEnabledProposedAPIs();

		assert_eq!(APIs.len(), 2);

		assert_eq!(
			APIs.get("ext.a").cloned(),

			Some(vec!["api.one".to_string(), "api.two".to_string()])
		);

		assert_eq!(
			APIs.get("ext.b").cloned(),

			Some(vec!["api.three".to_string()])
		);

		// `SetEnabledProposedAPIs` replaces the whole map, dropping old keys.
		let mut Replacement = BBTreeMap::new();

		Replacement.insert("ext.c".to_string(), vec!["api.four".to_string()]);

		State.SetEnabledProposedAPIs(Replacement).await;

		let APIs = State.GetEnabledProposedAPIs();

		assert_eq!(APIs.len(), 1);

		assert!(!APIs.contains_key("ext.a"));

		assert!(!APIs.contains_key("ext.b"));

		assert_eq!(
			APIs.get("ext.c").cloned(),

			Some(vec!["api.four".to_string()])
		);
	});
}

use std::path::PathBuf;

use crate::ApplicationState::State::ExtensionState::ExtensionRegistry::ExtensionStateExtensionRegistryRow as ExtensionRegistry;

use bbtree::unsync::BBTreeMap;
