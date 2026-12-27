//! # LibraryMountain::ApplicationState::Internal::ExtensionScanner::LoadFromCache::Test: cache hydration regression tests
//!
//! ## Contract
//!
//! - `hydrates_enabled_api_proposals_from_cached_manifest`: the pre-baked
//!   `extensions.manifest.json` carries each raw package.json under `manifest`;
//!   hydration must copy `enabledApiProposals` onto the DTO (including an
//!   explicit empty array) so Cocoon's init data keeps the proposal
//!   declarations the extension host's gate checks.

/// Regression: cache-loaded descriptions used to omit `enabledApiProposals`,
/// so built-ins such as `vscode.git` reached the extension host with no
/// proposals and failed `CANNOT use API proposal: workspaceFolderLocations`.
#[test]
fn hydrates_enabled_api_proposals_from_cached_manifest() {
	let Unique = format!(
		"land-extension-cache-test-{}-{}",
		std::process::id(),
		std::time::SystemTime::now()
			.duration_since(std::time::UNIX_EPOCH)
			.expect("clock")
			.as_nanos()
	);

	let Directory = std::env::temp_dir().join(Unique);

	std::fs::create_dir_all(&Directory).expect("create temp directory");

	let Cache = serde_json::json!({
		"count": 3,
		"extensions": [
			{
				"builtin": true,
				"id": "vscode.git",
				"manifest": {
					"activationEvents": ["*"],
					"contributes": { "commands": [] },
					"enabledApiProposals": ["workspaceFolderLocations", "extensionsAny"],
					"main": "./out/main.js",
					"name": "git",
					"publisher": "vscode",
					"version": "10.0.0"
				},
				"path": "extensions/git"
			},
			{
				"builtin": true,
				"id": "vscode.emmet",
				"manifest": {
					"enabledApiProposals": [],
					"name": "emmet",
					"publisher": "vscode",
					"version": "10.0.0"
				},
				"path": "extensions/emmet"
			},
			{
				"builtin": true,
				"id": "vscode.bat",
				"manifest": {
					"name": "bat",
					"publisher": "vscode",
					"version": "10.0.0"
				},
				"path": "extensions/bat"
			}
		],
		"version": 1
	});

	std::fs::write(
		Directory.join("extensions.manifest.json"),
		serde_json::to_string(&Cache).expect("serialise cache"),
	)
	.expect("write cache");

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	let Loaded = Runtime
		.block_on(super::Fn(&Directory, &[]))
		.expect("cache load succeeds")
		.expect("cache hit");

	let Git = Loaded.get("vscode.git").expect("git hydrated");

	assert_eq!(
		Git.EnabledAPIProposals,
		vec![
			"workspaceFolderLocations".to_string(),
			"extensionsAny".to_string()
		]
	);

	// Existing manifest fields survive alongside the proposals.
	assert_eq!(Git.Name, "git");

	assert_eq!(Git.Version, "10.0.0");

	assert_eq!(Git.Main.as_deref(), Some("./out/main.js"));

	assert_eq!(Git.ActivationEvents, Some(vec!["*".to_string()]));

	assert!(Git.Contributes.is_some());

	// The serialised DTO - what `ConstructExtensionHostInitializationData`
	// places in `extensions.allExtensions` - uses the camelCase key the
	// extension host reads.
	let GitJSON = serde_json::to_value(Git).expect("serialise git DTO");

	assert_eq!(
		GitJSON.get("enabledApiProposals"),
		Some(&serde_json::json!(["workspaceFolderLocations", "extensionsAny"]))
	);

	let Emmet = Loaded.get("vscode.emmet").expect("emmet hydrated");

	assert!(Emmet.EnabledAPIProposals.is_empty());

	assert_eq!(
		serde_json::to_value(Emmet)
			.expect("serialise emmet DTO")
			.get("enabledApiProposals"),
		Some(&serde_json::json!([]))
	);

	let Bat = Loaded.get("vscode.bat").expect("bat hydrated");

	assert!(Bat.EnabledAPIProposals.is_empty());

	assert_eq!(
		serde_json::to_value(Bat)
			.expect("serialise bat DTO")
			.get("enabledApiProposals"),
		Some(&serde_json::json!([]))
	);

	let _ = std::fs::remove_dir_all(&Directory);
}
