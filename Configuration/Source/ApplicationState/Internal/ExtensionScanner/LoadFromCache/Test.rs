//! # LibraryMountain::ApplicationState::Internal::ExtensionScanner::LoadFromCache::Test: cache hydration regression tests
//!
//! ## Contract
//!
//! - `hydrates_enabled_api_proposals_from_cached_manifest`: a legacy pre-baked
//!   `extensions.manifest.json` that still carries each raw package.json under
//!   `manifest` is migrated through the shared parser; hydration must copy
//!   `enabledApiProposals` onto the DTO (including an explicit empty array) so
//!   Cocoon's init data keeps the proposal declarations the extension host's
//!   gate checks.
//! - `hydrates_normalized_rows_without_raw_manifest`: a current cache row
//!   carries only the `Land.ExtensionManifest/1` normalized row and hydrates
//!   identity, entries, contribution rows and every passthrough metadata field
//!   without any raw `manifest`.
//! - `skips_rows_without_valid_normalized_boundary`: a foreign normalized
//!   schema or a row with neither normalized nor legacy manifest is skipped,
//!   while a legacy raw-manifest row still migrates.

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

	std::fs::write(
		Directory.join("extensions.manifest.json"),
		serde_json::to_string(&serde_json::json!({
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
		}))
		.expect("serialise cache"),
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
		|Path: &std::path::Path| Spatial::Path::Slash::Fn(&Path.to_string_lossy());

	std::fs::write(
		Base.join("extensions.manifest.json"),
		serde_json::to_string(&serde_json::json!({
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
		}))
		.expect("serialise cache"),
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

	assert!(Loaded.get("vscode.git").expect("builtin git hydrated").IsBuiltin);

	// Absolute user-root paths sit under a directory named `extensions` too;
	// the legacy parent-name heuristic must not tag them as built-in.
	assert!(
		!Loaded
			.get("acme.configured")
			.expect("configured user extension hydrated")
			.IsBuiltin
	);

	assert!(!Loaded.contains_key("acme.other"));

	assert_eq!(Loaded.len(), 2);

	// The filter is driven by the configured roots, not by which root happens
	// to be the default: admitting the other root flips the user entry.
	let LoadedOther = Runtime
		.block_on(super::Fn(&Base, &[OtherRoot.clone()]))
		.expect("cache load succeeds")
		.expect("cache hit");

	assert!(LoadedOther.contains_key("vscode.git"));

	assert!(
		!LoadedOther
			.get("acme.other")
			.expect("other user extension hydrated")
			.IsBuiltin
	);

	assert!(!LoadedOther.contains_key("acme.configured"));

	assert_eq!(LoadedOther.len(), 2);

	let _ = std::fs::remove_dir_all(&Base);
}

/// A current cache row carries only the normalized typed row; hydration must
/// reconstruct every manifest-derived DTO field from it without reading a raw
/// `manifest` value.
#[test]
fn hydrates_normalized_rows_without_raw_manifest() {
	let Unique = format!(
		"land-extension-cache-normalized-test-{}-{}",
		std::process::id(),
		std::time::SystemTime::now()
			.duration_since(std::time::UNIX_EPOCH)
			.expect("clock")
			.as_nanos()
	);

	let Directory = std::env::temp_dir().join(Unique);

	std::fs::create_dir_all(&Directory).expect("create temp directory");

	let Raw = serde_json::json!({
		"activationEvents": ["onCommand:acme.run"],
		"aiKey": "ai-key",
		"api": "1",
		"browser": "./out/browser.js",
		"bugs": {"url": "https://example.invalid/issues"},
		"capabilities": {"untrustedWorkspaces": {"supported": "limited"}},
		"categories": ["SCM Providers", "Other"],
		"contributes": {"commands": [{"command": "acme.run"}]},
		"description": "Normalized extension",
		"displayName": "Normalized Extension",
		"enabledApiProposals": ["workspaceFolderLocations"],
		"engines": {"vscode": "^1.90.0"},
		"extensionDependencies": ["vscode.other"],
		"extensionKind": ["workspace"],
		"extensionPack": [],
		"homepage": "https://example.invalid",
		"icon": "resources/icon.png",
		"keywords": ["normalized"],
		"license": "MIT",
		"main": "./out/main.js",
		"name": "normalized",
		"preview": true,
		"publisher": "acme",
		"repository": {"url": "https://example.invalid/repository"},
		"type": "commonjs",
		"version": "2.0.0"
	});

	let Parsed = Hosted::ExtensionManifest::Parse::Fn("acme.normalized", &Raw);

	let Normalized =
		Hosted::ExtensionManifest::Projection::Normalized::Fn(&Parsed);

	assert!(
		Normalized.get("manifest").is_none(),
		"the normalized boundary never carries the raw manifest"
	);

	std::fs::write(
		Directory.join("extensions.manifest.json"),
		serde_json::to_string(&serde_json::json!({
			"count": 1,
			"extensions": [
				{
					"builtin": true,
					"id": "acme.normalized",
					"normalized": Normalized,
					"path": "extensions/acme.normalized"
				}
			],
			"version": 1
		}))
		.expect("serialise cache"),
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

	let DTO = Loaded.get("acme.normalized").expect("normalized row hydrated");

	assert_eq!(DTO.Name, "normalized");

	assert_eq!(DTO.Publisher, "acme");

	assert_eq!(DTO.Version, "2.0.0");

	assert_eq!(DTO.DisplayName.as_deref(), Some("Normalized Extension"));

	assert_eq!(DTO.Description.as_deref(), Some("Normalized extension"));

	assert_eq!(DTO.Main.as_deref(), Some("./out/main.js"));

	assert_eq!(DTO.Browser.as_deref(), Some("./out/browser.js"));

	assert_eq!(DTO.ModuleType.as_deref(), Some("commonjs"));

	assert_eq!(
		DTO.Categories,
		Some(vec!["SCM Providers".to_string(), "Other".to_string()])
	);

	assert_eq!(DTO.Keywords, Some(vec!["normalized".to_string()]));

	assert_eq!(
		DTO.Repository,
		Some(serde_json::json!({"url": "https://example.invalid/repository"}))
	);

	assert_eq!(
		DTO.Bugs,
		Some(serde_json::json!({"url": "https://example.invalid/issues"}))
	);

	assert_eq!(DTO.Homepage.as_deref(), Some("https://example.invalid"));

	assert_eq!(DTO.License.as_deref(), Some("MIT"));

	assert_eq!(DTO.Icon.as_deref(), Some("resources/icon.png"));

	assert_eq!(DTO.AIKey.as_deref(), Some("ai-key"));

	assert_eq!(DTO.API.as_deref(), Some("1"));

	assert_eq!(DTO.Preview, Some(true));

	assert_eq!(DTO.ExtensionKind, Some(serde_json::json!(["workspace"])));

	assert_eq!(
		DTO.Capabilities,
		Some(serde_json::json!({
			"untrustedWorkspaces": {"supported": "limited"}
		}))
	);

	assert_eq!(
		DTO.ExtensionDependencies,
		Some(vec!["vscode.other".to_string()])
	);

	assert_eq!(DTO.ExtensionPack, Some(Vec::<String>::new()));

	assert_eq!(DTO.EnabledAPIProposals, vec!["workspaceFolderLocations"]);

	assert_eq!(
		DTO.ActivationEvents,
		Some(vec!["onCommand:acme.run".to_string()])
	);

	assert!(DTO.Contributes.is_some());

	assert_eq!(
		DTO.ContributionRows.as_ref().expect("normalized rows")["commands"],
		serde_json::json!(["acme.run"])
	);

	assert!(DTO.IsBuiltin);

	let _ = std::fs::remove_dir_all(&Directory);
}

/// A foreign normalized schema or a row with neither boundary value is
/// skipped; a legacy raw-manifest row still migrates through the shared parser.
#[test]
fn skips_rows_without_valid_normalized_boundary() {
	let Unique = format!(
		"land-extension-cache-schema-test-{}-{}",
		std::process::id(),
		std::time::SystemTime::now()
			.duration_since(std::time::UNIX_EPOCH)
			.expect("clock")
			.as_nanos()
	);

	let Directory = std::env::temp_dir().join(Unique);

	std::fs::create_dir_all(&Directory).expect("create temp directory");

	let Valid = Hosted::ExtensionManifest::Parse::Fn(
		"acme.valid",
		&serde_json::json!({
			"name": "valid",
			"publisher": "acme",
			"version": "1.0.0"
		}),
	);

	let Valid = Hosted::ExtensionManifest::Projection::Normalized::Fn(&Valid);

	std::fs::write(
		Directory.join("extensions.manifest.json"),
		serde_json::to_string(&serde_json::json!({
			"count": 4,
			"extensions": [
				{
					"builtin": true,
					"id": "acme.foreign",
					"normalized": {
						"name": "foreign",
						"publisher": "acme",
						"schema": "Other.Manifest/1",
						"version": "1.0.0"
					},
					"path": "extensions/acme.foreign"
				},
				{
					"builtin": true,
					"id": "acme.missing",
					"path": "extensions/acme.missing"
				},
				{
					"builtin": true,
					"id": "acme.legacy",
					"manifest": {
						"name": "legacy",
						"publisher": "acme",
						"version": "1.0.0"
					},
					"path": "extensions/acme.legacy"
				},
				{
					"builtin": true,
					"id": "acme.valid",
					"normalized": Valid,
					"path": "extensions/acme.valid"
				}
			],
			"version": 1
		}))
		.expect("serialise cache"),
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

	assert!(!Loaded.contains_key("acme.foreign"));

	assert!(!Loaded.contains_key("acme.missing"));

	assert_eq!(
		Loaded.get("acme.legacy").expect("legacy raw manifest migrates").Name,
		"legacy"
	);

	assert_eq!(
		Loaded.get("acme.valid").expect("normalized row hydrates").Name,
		"valid"
	);

	assert_eq!(Loaded.len(), 2);

	let _ = std::fs::remove_dir_all(&Directory);
}
