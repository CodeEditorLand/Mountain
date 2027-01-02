//! # LibraryMountain::Environment::Language::ReactorProviders::Test::Catalog::NonProviderProtocols: catalog_maps_non_provider_apis_to_protocols

/// Every registration API outside the provider kinds maps to a derived
/// protocol descriptor rather than staying unmapped. `FileDecoration` is a
/// relay-derived kind covered by
/// `catalog_derives_file_decoration_relay_kind`, so its API row is not listed
/// here.
#[test]
fn Fn() {

	let catalog = Catalog::Current();

	for (key, protocol) in [
		(
			"authentication.registerAuthenticationProvider",

			"ExtHostAuthentication",
		),

		("debug.registerDebugConfigurationProvider", "ExtHostDebugService"),

		("lm.registerLanguageModelChatProvider", "ExtHostChatProvider"),

		("lm.registerMcpServerDefinitionProvider", "ExtHostMcp"),

		(
			"notebooks.registerNotebookCellStatusBarItemProvider",

			"ExtHostNotebook",
		),

		("tasks.registerTaskProvider", "ExtHostTask"),

		("window.registerCustomEditorProvider", "ExtHostCustomEditors"),

		("window.registerTerminalLinkProvider", "ExtHostTerminalService"),

		("window.registerTerminalProfileProvider", "ExtHostTerminalService"),

		("window.registerTreeDataProvider", "ExtHostTreeViews"),

		("window.registerWebviewViewProvider", "ExtHostWebviewViews"),

		("workspace.registerFileSystemProvider", "ExtHostFileSystem"),

		("workspace.registerTaskProvider", "ExtHostTask"),

		(
			"workspace.registerTextDocumentContentProvider",

			"ExtHostDocumentContentProviders",
		),

		("workspace.registerTimelineProvider", "ExtHostTimeline"),

		("workspace.registerWorkspaceTimelineProvider", "ExtHostTimeline"),
	] {
		let api = catalog.api(key).expect("registration API row");

		assert_eq!(api.provider_kind, None, "{key} must not invent a kind");

		assert_eq!(api.protocol.as_deref(), Some(protocol), "{key}");

		assert!(api.gaps.is_empty(), "{key} must have no API gap");

		assert!(
			catalog.protocol(protocol).is_some(),

			"{key} protocol {protocol} must be in the catalog"
		);
	}

	assert!(catalog.protocol("ExtHostLanguageFeatures").is_none());

	assert!(
		catalog.protocol("ExtHostAiSettingsSearch").is_some(),

		"AI settings-search protocol must be retained through the provider \
		 reverse-request allow-list"
	);

	assert_eq!(catalog.protocols().len(), catalog.summary().protocols);
}

use crate::Environment::Language::ReactorProviders::Providers::Catalog::Catalog;
