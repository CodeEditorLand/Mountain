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
					"contributes": {
						"commands": [{"command": "git.cmd"}],
						"terminal": {
							"profiles": [{"id": "extension.js-debug.debugTerminal"}]
						}
					},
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

	let GitEvents = Git.ActivationEvents.as_ref().expect("normalized events");

	assert!(GitEvents.iter().any(|Each| Each == "*"));

	assert!(GitEvents.iter().any(|Each| Each == "onCommand:git.cmd"));

	assert!(GitEvents.iter().any(|Each| {
		Each == "onTerminalProfile:extension.js-debug.debugTerminal"
	}));

	assert!(Git.Contributes.is_some());

	let Rows = Git.ContributionRows.as_ref().expect("normalized rows");

	assert_eq!(
		Rows["activationEvents"],
		serde_json::to_value(GitEvents).expect("events json")
	);

	assert_eq!(Rows["commands"], serde_json::json!(["git.cmd"]));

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

/// Regression: the pre-baked manifest also records non-builtin entries from
/// the build machine's profile. A launch whose scan roots exclude that profile
/// (for example `Lodge` / `--extensions-dir` pointing at an isolated
/// directory) must not hydrate those entries, while non-builtin entries under
/// a configured root and all builtin entries still load.
#[test]
fn filters_cached_user_entries_outside_configured_scan_paths() {
	let Unique = format!(
		"land-extension-cache-isolation-test-{}-{}",
		std::process::id(),
		std::time::SystemTime::now()
			.duration_since(std::time::UNIX_EPOCH)
			.expect("clock")
			.as_nanos()
	);

	let Base = std::env::temp_dir().join(Unique);

	// Both roots end in `extensions` like the real user roots
	// (`~/.fiddee/extensions`, `Lodge`), so the old parent-name heuristic
	// would have mislabelled the absolute user rows as built-in.
	let ConfiguredRoot = Base.join("configured-profile").join("extensions");

	let OtherRoot = Base.join("default-profile").join("extensions");

	let ConfiguredExtension = ConfiguredRoot.join("acme.configured-1.0.0");

	let OtherExtension = OtherRoot.join("acme.other-1.0.0");

	std::fs::create_dir_all(&ConfiguredExtension)
		.expect("create configured extension directory");

	std::fs::create_dir_all(&OtherExtension)
		.expect("create other extension directory");

	let SlashNormalise =
		|Path:&std::path::Path| Path.to_string_lossy().replace('\\', "/");

	let Cache = serde_json::json!({
		"count": 3,
		"extensions": [
			{
				"builtin": true,
				"id": "vscode.git",
				"manifest": {
					"name": "git",
					"publisher": "vscode",
					"version": "10.0.0"
				},
				"path": "extensions/git"
			},
			{
				"builtin": false,
				"id": "acme.configured",
				"manifest": {
					"name": "configured",
					"publisher": "acme",
					"version": "1.0.0"
				},
				"path": SlashNormalise(&ConfiguredExtension)
			},
			{
				"builtin": false,
				"id": "acme.other",
				"manifest": {
					"name": "other",
					"publisher": "acme",
					"version": "1.0.0"
				},
				"path": SlashNormalise(&OtherExtension)
			}
		],
		"version": 1
	});

	std::fs::write(
		Base.join("extensions.manifest.json"),
		serde_json::to_string(&Cache).expect("serialise cache"),
	)
	.expect("write cache");

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	let Loaded = Runtime
		.block_on(super::Fn(&Base, &[ConfiguredRoot.clone()]))
		.expect("cache load succeeds")
		.expect("cache hit");

	let Git = Loaded.get("vscode.git").expect("builtin git hydrated");

	assert!(Git.IsBuiltin);

	let Configured = Loaded
		.get("acme.configured")
		.expect("configured user extension hydrated");

	// Absolute user-root paths sit under a directory named `extensions` too;
	// the legacy parent-name heuristic must not tag them as built-in.
	assert!(!Configured.IsBuiltin);

	assert!(!Loaded.contains_key("acme.other"));

	assert_eq!(Loaded.len(), 2);

	// The filter is driven by the configured roots, not by which root happens
	// to be the default: admitting the other root flips the user entry.
	let LoadedOther = Runtime
		.block_on(super::Fn(&Base, &[OtherRoot.clone()]))
		.expect("cache load succeeds")
		.expect("cache hit");

	assert!(LoadedOther.contains_key("vscode.git"));

	let Other =
		LoadedOther.get("acme.other").expect("other user extension hydrated");

	assert!(!Other.IsBuiltin);

	assert!(!LoadedOther.contains_key("acme.configured"));

	assert_eq!(LoadedOther.len(), 2);

	let _ = std::fs::remove_dir_all(&Base);
}
