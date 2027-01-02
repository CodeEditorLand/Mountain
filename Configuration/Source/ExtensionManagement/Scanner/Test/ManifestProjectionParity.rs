//! # LibraryMountain::ExtensionManagement::Scanner::Test::ManifestProjectionParity: manifest_projection_matches_raw_deserialization

/// The single-snapshot `Describe` projection returns the same description as
/// the legacy raw `serde_json::from_value` deserialisation for built-in, user,
/// test-only, denied and platform-specific fixtures, including NLS resolution,
/// platform stamping and the persisted metadata overlay.
#[test]
fn manifest_projection_matches_raw_deserialization() {
	let Cases = Cases();

	assert!(Cases.len() >= 6);

	for Case in Cases {
		let mut Resolved = Case.Manifest.clone();

		let NLS =
			Hosted::ExtensionManifest::Localization::Messages::Fn(&json!({
				"command.title": "Demo Command",
				"description": "Resolved built-in description",
				"displayName": "Demo Built-in",
			}));

		Hosted::ExtensionManifest::Localization::Resolve::Fn(
			&mut Resolved,
			&NLS,
		);

		let mut Projected = Describe(
			&Case.EntryName,
			Case.ExtensionPath.as_path(),
			&Resolved,
			Case.IsUserPath,
		);

		let mut Legacy = LegacyDescribe(
			&Case.EntryName,
			Case.ExtensionPath.as_path(),
			&Resolved,
			Case.IsUserPath,
		)
		.expect("legacy fixture deserialises into the DTO");

		Apply_With::Fn(&mut Projected, &Case.Persisted);

		Apply_With::Fn(&mut Legacy, &Case.Persisted);

		assert_eq!(
			serde_json::to_value(&Projected).expect("projected serialises"),
			serde_json::to_value(&Legacy).expect("legacy serialises"),
			"{}: projected description differs from raw deserialisation",
			Case.Label
		);

		assert_eq!(
			serde_json::to_string(&Projected).expect("projected serialises"),
			serde_json::to_string(&Legacy).expect("legacy serialises"),
			"{}: serialised description differs from raw deserialisation",
			Case.Label
		);

		assert_eq!(
			IsDeniedDirectory::Fn(&Case.EntryName),
			Case.ExpectedDenied,
			"{}: deny-list classification",
			Case.Label
		);

		assert_eq!(
			IsTestOnlyExtension::Fn(&Case.EntryName),
			Case.ExpectedTestOnly,
			"{}: test-only classification",
			Case.Label
		);

		assert_eq!(
			Projected.TargetPlatform.as_deref(),
			Case.ExpectedPlatform,
			"{}: target platform",
			Case.Label
		);

		assert_eq!(
			Projected.IsBuiltin, !Case.IsUserPath,
			"{}: built-in classification",
			Case.Label
		);

		// The fixtures must actually exercise the shared projection: NLS
		// resolution across metadata and contributes, the normalized
		// contribution rows and the persisted metadata overlay.
		if Case.Label == "built-in" {
			assert_eq!(Projected.DisplayName.as_deref(), Some("Demo Built-in"));

			assert_eq!(
				Projected.Description.as_deref(),
				Some("Resolved built-in description")
			);

			assert_eq!(
				Projected
					.Contributes
					.as_ref()
					.and_then(|Manifest| {
						Manifest.pointer("/commands/0/title")
					})
					.and_then(Value::as_str),
				Some("Demo Command")
			);

			assert_eq!(
				Projected
					.ContributionRows
					.as_ref()
					.and_then(|Rows| Rows.pointer("/commands/0"))
					.and_then(Value::as_str),
				Some("demo.run")
			);

			assert!(
				Projected
					.ActivationEvents
					.as_ref()
					.map(|Events| {
						Events.iter().any(|Event| Event == "onCommand:demo.run")
					})
					.unwrap_or(false)
			);
		}

		if Case.Label == "user" {
			assert!(Projected.Pinned);

			assert!(Projected.PreRelease);

			assert!(Projected.IsApplicationScoped);

			assert!(Projected.IsWorkspaceScoped);

			assert!(Projected.HasPreReleaseVersion);

			assert_eq!(
				Projected.PublisherID.as_deref(),
				Some("7c1c19cd-78eb-4dfb-8999-99caf7679002")
			);

			assert_eq!(
				Projected.UUID.as_deref(),
				Some("0a1b2c3d-4e5f-6071-8293-a4b5c6d7e8f9")
			);

			assert_eq!(Projected.InstalledTimestamp, Some(1_700_000_000_000));

			assert_eq!(Projected.Source.as_deref(), Some("vsix"));

			assert!(Projected.Validations.is_some());
		}
	}
}

/// Negative control for the removed raw `package.json` -> DTO bypass: a
/// manifest whose field shapes the raw `serde_json::from_value` rejects is
/// still accepted by the shared scanner projection through
/// `Hosted::ExtensionManifest::Parse::Fn`, which falls back to directory
/// identity and neutral defaults instead of dropping the extension.
#[test]
fn shared_projection_keeps_manifest_that_raw_deserialization_rejects() {
	let EntryName = "acme.widget";

	let ExtensionPath =
		std::env::temp_dir().join("land-scan-fixtures").join(EntryName);

	let Malformed = json!({
		"activationEvents": "onStartupFinished",
		"browser": 7,
		"categories": "not-an-array",
		"displayName": 3,
		"enabledApiProposals": 12,
		"isUnderDevelopment": "yes",
		"main": 7,
		"name": 42,
		"publisher": ["acme"],
		"type": 5,
		"version": true,
	});

	// The removed bypass deserialised the raw value straight into the DTO and
	// dropped the extension on a type mismatch.
	assert!(
		serde_json::from_value::<ExtensionDescriptionStateDTO>(
			Malformed.clone()
		)
		.is_err(),
		"fixture must be rejected by the raw DTO deserialisation"
	);

	let Projected =
		Describe(EntryName, ExtensionPath.as_path(), &Malformed, true);

	assert_eq!(
		Projected.Identifier,
		json!({ "value": "acme.widget" }),
		"directory identity fallback"
	);

	assert_eq!(Projected.Name, "widget");

	assert_eq!(Projected.Publisher, "acme");

	assert_eq!(Projected.Version, "0.0.0");

	assert_eq!(
		Projected.ExtensionLocation,
		json!(crate::VSCode::base::common::uri::URI::file::URL::Fn(
			ExtensionPath.as_path()
		))
	);

	assert_eq!(Projected.Engines, json!({ "vscode": "*" }));

	assert_eq!(Projected.Contributes, Some(json!({})));

	assert!(
		Projected.ActivationEvents.as_ref().map(Vec::is_empty).unwrap_or(false),
		"declared events with a non-array shape normalize to an empty list"
	);

	assert_eq!(Projected.TargetPlatform, None);

	assert!(!Projected.IsBuiltin, "user-scope path");
}

struct Case {
	Label: &'static str,

	EntryName: String,

	ExtensionPath: PathBuf,

	Manifest: Value,

	IsUserPath: bool,

	Persisted: Map<String, Value>,

	ExpectedPlatform: Option<&'static str>,

	ExpectedDenied: bool,

	ExpectedTestOnly: bool,
}

fn Cases() -> Vec<Case> {
	let Root = std::env::temp_dir().join("land-scan-fixtures");

	let UserPersisted = json!({
		"acme.tools": {
			"hasPreReleaseVersion": true,
			"installedTimestamp": 1_700_000_000_000u64,
			"isApplicationScoped": true,
			"isMachineScoped": false,
			"isWorkspaceScoped": true,
			"pinned": true,
			"preRelease": true,
			"publisherId": "7c1c19cd-78eb-4dfb-8999-99caf7679002",
			"source": "vsix",
			"uuid": "0a1b2c3d-4e5f-6071-8293-a4b5c6d7e8f9",
			"validations": [["warning", "demo validation"]],
		}
	})
	.as_object()
	.expect("persisted fixture is an object")
	.clone();

	vec![
		Case {
			Label: "built-in",

			EntryName: String::from("vscode.demo"),

			ExtensionPath: Root.join("vscode.demo"),

			Manifest: json!({
				"activationEvents": ["onStartupFinished", "onUri", "onCommand:demo.run"],
				"categories": ["Other"],
				"contributes": {
					"commands": [{"command": "demo.run", "title": "%command.title%"}],
					"configuration": {
						"properties": {
							"demo.enabled": {
								"default": true,
								"description": "Enable demo",
								"type": "boolean",
							},
						},
					},
					"languages": [{"extensions": [".demo"], "id": "demo"}],
					"views": {"explorer": [{"id": "demo.view", "name": "Demo"}]},
				},
				"description": "%description%",
				"displayName": "%displayName%",
				"enabledApiProposals": ["proposedApi"],
				"engines": {"vscode": "^1.90.0"},
				"main": "./out/extension.js",
				"name": "demo",
				"publisher": "vscode",
				"version": "1.2.3",
			}),

			IsUserPath: false,

			Persisted: Map::new(),

			ExpectedPlatform: None,

			ExpectedDenied: false,

			ExpectedTestOnly: false,
		},
		Case {
			Label: "user",

			EntryName: String::from("acme.tools"),

			ExtensionPath: Root.join("acme.tools"),

			Manifest: json!({
				"activationEvents": ["onView:tools.view"],
				"aiKey": "sample-ai-key",
				"api": "1",
				"browser": "./out/browser.js",
				"bugs": {"url": "https://example.invalid/issues"},
				"capabilities": {"untrustedWorkspaces": {"supported": "limited"}},
				"categories": ["SCM Providers"],
				"contributes": {
					"views": {"tools": [{"id": "tools.view", "name": "Tools"}]},
				},
				"description": "User tools",
				"displayName": "Acme Tools",
				"engines": {"vscode": "^1.90.0"},
				"extensionDependencies": ["vscode.demo"],
				"extensionKind": ["workspace"],
				"extensionPack": ["acme.extra"],
				"homepage": "https://example.invalid/home",
				"icon": "media/icon.png",
				"isUnderDevelopment": true,
				"keywords": ["tools", "acme"],
				"license": "MIT",
				"main": "./out/extension.js",
				"name": "tools",
				"preview": true,
				"publisher": "acme",
				"repository": {
					"type": "git",
					"url": "https://example.invalid/repo.git",
				},
				"type": "module",
				"version": "2.0.0",
			}),

			IsUserPath: true,

			Persisted: UserPersisted,

			ExpectedPlatform: None,

			ExpectedDenied: false,

			ExpectedTestOnly: false,
		},
		Case {
			Label: "test-only",

			EntryName: String::from("vscode-api-tests"),

			ExtensionPath: Root.join("vscode-api-tests"),

			Manifest: json!({
				"name": "api-tests",
				"publisher": "vscode",
				"version": "1.0.0",
			}),

			IsUserPath: false,

			Persisted: Map::new(),

			ExpectedPlatform: None,

			ExpectedDenied: false,

			ExpectedTestOnly: true,
		},
		Case {
			Label: "denied",

			EntryName: String::from("node_modules"),

			ExtensionPath: Root.join("node_modules"),

			Manifest: json!({
				"name": "denied",
				"publisher": "vscode",
				"version": "1.0.0",
			}),

			IsUserPath: false,

			Persisted: Map::new(),

			ExpectedPlatform: None,

			ExpectedDenied: true,

			ExpectedTestOnly: false,
		},
		Case {
			Label: "platform-metadata",

			EntryName: String::from("acme.platform"),

			ExtensionPath: Root.join("acme.platform"),

			Manifest: json!({
				"__metadata": {"targetPlatform": "win32-x64"},
				"name": "platform",
				"publisher": "acme",
				"version": "1.0.0",
			}),

			IsUserPath: false,

			Persisted: Map::new(),

			ExpectedPlatform: Some("win32-x64"),

			ExpectedDenied: false,

			ExpectedTestOnly: false,
		},
		Case {
			Label: "platform-folder",

			EntryName: String::from("acme.platform-1.0.0-darwin-arm64"),

			ExtensionPath: Root.join("acme.platform-1.0.0-darwin-arm64"),

			Manifest: json!({
				"name": "platform",
				"publisher": "acme",
				"version": "1.0.0",
			}),

			IsUserPath: false,

			Persisted: Map::new(),

			ExpectedPlatform: Some("darwin-arm64"),

			ExpectedDenied: false,

			ExpectedTestOnly: false,
		},
	]
}

/// The legacy conversion the scanner used before the single-snapshot
/// projection: deserialise the raw manifest value straight into the DTO, then
/// overwrite the manifest-derived fields from the shared parse.
fn LegacyDescribe(
	EntryName: &str,

	ExtensionPath: &Path,

	ManifestValue: &Value,

	IsUserPath: bool,
) -> Option<ExtensionDescriptionStateDTO> {
	let Embedded_Platform = Platform_From_Manifest::Fn(ManifestValue);

	let Parsed = Hosted::ExtensionManifest::Parse::Fn(EntryName, ManifestValue);

	let mut Description =
		serde_json::from_value::<ExtensionDescriptionStateDTO>(
			ManifestValue.clone(),
		)
		.ok()?;

	Description.ApplyManifest(&Parsed);

	Description.ExtensionLocation = Value::String(
		crate::VSCode::base::common::uri::URI::file::URL::Fn(ExtensionPath),
	);

	Description.IsBuiltin = !IsUserPath;

	let Folder_Platform = Platform_From_Folder::Fn(EntryName, &Description);

	Description.TargetPlatform = Embedded_Platform.or(Folder_Platform);

	Some(Description)
}

use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

use crate::{
	ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO as ExtensionDescriptionStateDTO,
	ExtensionManagement::{
		Enablement::Metadata::Overlay::Apply_With,
		Scanner::Scan::{
			Directory::ScanDirectoryForExtensions::Describe,
			Platform::{Platform_From_Folder, Platform_From_Manifest},
			Policy::{IsDeniedDirectory, IsTestOnlyExtension},
		},
	},
};
