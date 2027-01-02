//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Test::BuildDescriptionProjectsManifest: installed manifest projection

/// A valid installed VSIX manifest is projected through the shared
/// `Hosted::ExtensionManifest::Parse::Fn` snapshot and
/// `ExtensionDescriptionStateDTO::ProjectManifest`, then stamped with the
/// installer-owned location, built-in classification and `__metadata` install
/// fields. The raw `serde_json::from_value::<ExtensionDescriptionStateDTO>`
/// bypass is gone, so normalized activation events and contribution rows come
/// from the single manifest owner.
#[test]
fn build_description_projects_installed_manifest_through_shared_owner() {
	let Root = Scratch("valid");

	let InstalledAt = Root.join("acme.tools-1.2.3-win32-x64");

	let Manifest = json!({
		"__metadata": {
			"installedTimestamp": 1_700_000_000_000u64,
			"targetPlatform": "Win32-X64",
		},
		"activationEvents": ["onUri", "onCommand:acme.run"],
		"api": "1",
		"categories": ["Other"],
		"contributes": {
			"commands": [{"command": "acme.run", "title": "Run"}],
			"views": {"explorer": [{"id": "acme.view", "name": "Acme"}]},
		},
		"description": "Installed tools",
		"displayName": "Acme Tools",
		"engines": {"vscode": "^1.90.0"},
		"extensionDependencies": ["vscode.demo"],
		"extensionPack": ["acme.extra"],
		"main": "./out/extension.js",
		"name": "tools",
		"preview": true,
		"publisher": "acme",
		"version": "1.2.3",
	});

	WriteManifest(&InstalledAt, &Manifest);

	let Description = BuildDescription::Fn(&InstalledAt)
		.expect("installed manifest projects");

	assert_eq!(Description.Identifier, json!({"value": "acme.tools"}));

	assert_eq!(Description.Publisher, "acme");

	assert_eq!(Description.Name, "tools");

	assert_eq!(Description.Version, "1.2.3");

	assert_eq!(Description.DisplayName.as_deref(), Some("Acme Tools"));

	assert_eq!(Description.Description.as_deref(), Some("Installed tools"));

	assert_eq!(Description.Main.as_deref(), Some("./out/extension.js"));

	assert_eq!(Description.Engines, json!({"vscode": "^1.90.0"}));

	assert_eq!(Description.Categories, Some(vec![String::from("Other")]));

	assert_eq!(
		Description.ExtensionDependencies,
		Some(vec![String::from("vscode.demo")])
	);

	assert_eq!(
		Description.ExtensionPack,
		Some(vec![String::from("acme.extra")])
	);

	assert_eq!(Description.Preview, Some(true));

	assert_eq!(Description.API.as_deref(), Some("1"));

	assert_eq!(
		Description.ActivationEvents,
		Some(vec![
			String::from("onCommand:acme.run"),
			String::from("onUri:acme.tools"),
			String::from("onView:acme.view"),
		])
	);

	assert_eq!(Description.Contributes, Some(Manifest["contributes"].clone()));

	assert_eq!(
		Description
			.ContributionRows
			.as_ref()
			.and_then(|Rows| Rows.pointer("/commands/0"))
			.and_then(Value::as_str),
		Some("acme.run")
	);

	assert_eq!(
		Description
			.ContributionRows
			.as_ref()
			.and_then(|Rows| Rows.pointer("/views/0/ID"))
			.and_then(Value::as_str),
		Some("acme.view")
	);

	assert_eq!(
		Description.ExtensionLocation,
		json!(crate::VSCode::base::common::uri::URI::file::URL::Fn(
			InstalledAt.as_path()
		))
	);

	assert!(!Description.IsBuiltin);

	assert_eq!(Description.TargetPlatform.as_deref(), Some("win32-x64"));

	assert_eq!(Description.InstalledTimestamp, Some(1_700_000_000_000));

	let Expected = SharedProjection(&InstalledAt, &Manifest);

	assert_eq!(
		serde_json::to_value(&Description).expect("description serialises"),
		serde_json::to_value(&Expected).expect("expected serialises"),
		"installed description must match the shared manifest projection"
	);

	let _ = std::fs::remove_dir_all(&Root);
}

/// Unreadable and unparseable installed manifests keep the installer's
/// `ManifestMissing` error mapping; the raw DTO bypass used to add a third
/// field-shape failure here, which now belongs to the shared owner's lenient
/// fallbacks.
#[test]
fn build_description_maps_unreadable_or_unparseable_manifest_to_manifest_missing()
 {
	let Root = Scratch("missing");

	assert!(matches!(
		BuildDescription::Fn(&Root.join("absent")),
		Err(InstallError::ContractInstallError::ManifestMissing(_))
	));

	let Unparseable = Root.join("acme.broken-1.0.0");

	std::fs::create_dir_all(&Unparseable).expect("create install directory");

	std::fs::write(Unparseable.join("package.json"), b"not json")
		.expect("write unparseable manifest");

	assert!(matches!(
		BuildDescription::Fn(&Unparseable),
		Err(InstallError::ContractInstallError::ManifestMissing(_))
	));

	let Empty = Root.join("acme.empty-1.0.0");

	std::fs::create_dir_all(&Empty).expect("create install directory");

	std::fs::write(Empty.join("package.json"), b"")
		.expect("write empty manifest");

	assert!(matches!(
		BuildDescription::Fn(&Empty),
		Err(InstallError::ContractInstallError::ManifestMissing(_))
	));

	let _ = std::fs::remove_dir_all(&Root);
}

/// A manifest whose field shapes the removed raw DTO deserialisation rejected
/// is still accepted by the shared projection with deterministic directory
/// identity and neutral defaults. Partial manifests keep the same fallbacks,
/// and stray top-level install metadata never overrides the installer stamps.
#[test]
fn build_description_keeps_malformed_or_partial_manifest_with_shared_fallbacks()
{
	let Root = Scratch("malformed");

	let MalformedAt = Root.join("acme.widget-1.0.0-win32-x64");

	let Malformed = json!({
		"__metadata": {
			"installedTimestamp": 1_700_000_000_000u64,
			"targetPlatform": "Darwin-Arm64",
		},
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
	// rejected the install on a type mismatch.
	assert!(
		serde_json::from_value::<ExtensionDescriptionStateDTO>(
			Malformed.clone()
		)
		.is_err(),
		"fixture must be rejected by the raw DTO deserialisation"
	);

	WriteManifest(&MalformedAt, &Malformed);

	let Description = BuildDescription::Fn(&MalformedAt)
		.expect("shared projection keeps malformed manifest");

	assert_eq!(
		Description.Identifier,
		json!({"value": "acme.widget-1.0.0-win32-x64"}),
		"directory identity fallback"
	);

	assert_eq!(Description.Publisher, "acme");

	assert_eq!(Description.Name, "widget-1.0.0-win32-x64");

	assert_eq!(Description.Version, "0.0.0");

	assert_eq!(Description.Engines, json!({"vscode": "*"}));

	assert_eq!(Description.Contributes, Some(json!({})));

	assert_eq!(Description.ActivationEvents, Some(Vec::new()));

	assert_eq!(Description.DisplayName, None);

	assert_eq!(Description.Categories, None);

	assert_eq!(Description.TargetPlatform.as_deref(), Some("darwin-arm64"));

	assert_eq!(Description.InstalledTimestamp, Some(1_700_000_000_000));

	assert!(!Description.IsBuiltin);

	assert_eq!(
		Description.ExtensionLocation,
		json!(crate::VSCode::base::common::uri::URI::file::URL::Fn(
			MalformedAt.as_path()
		))
	);

	let PartialAt = Root.join("acme.partial-2.0.0");

	let Partial = json!({
		"installedTimestamp": 12345u64,
		"name": "partial",
		"preRelease": true,
		"publisher": "acme",
		"targetPlatform": "win32-x64",
	});

	WriteManifest(&PartialAt, &Partial);

	let Description = BuildDescription::Fn(&PartialAt)
		.expect("shared projection keeps partial manifest");

	assert_eq!(Description.Identifier, json!({"value": "acme.partial"}));

	assert_eq!(Description.Publisher, "acme");

	assert_eq!(Description.Name, "partial");

	assert_eq!(Description.Version, "0.0.0");

	assert_eq!(Description.Engines, json!({"vscode": "*"}));

	assert_eq!(Description.Contributes, Some(json!({})));

	assert_eq!(Description.ActivationEvents, Some(Vec::new()));

	assert_eq!(Description.TargetPlatform, None);

	assert_eq!(Description.InstalledTimestamp, None);

	assert!(!Description.PreRelease);

	assert!(!Description.IsBuiltin);

	let _ = std::fs::remove_dir_all(&Root);
}

fn Scratch(Label: &str) -> PathBuf {
	let Root = std::env::temp_dir().join(format!(
		"land-vsix-description-{}-{}-{}",
		Label,
		std::process::id(),
		std::time::SystemTime::now()
			.duration_since(std::time::UNIX_EPOCH)
			.map(|Each| Each.as_nanos())
			.unwrap_or(0)
	));

	std::fs::create_dir_all(&Root).expect("create test root");

	Root
}

fn WriteManifest(InstalledAt: &Path, Manifest: &Value) {
	std::fs::create_dir_all(InstalledAt).expect("create install directory");

	std::fs::write(
		InstalledAt.join("package.json"),
		serde_json::to_vec(Manifest).expect("serialise manifest"),
	)
	.expect("write manifest");
}

/// Independent reconstruction of the shared projection the installer stamps:
/// proves parity with `Hosted::ExtensionManifest::Parse::Fn` +
/// `ExtensionDescriptionStateDTO::ProjectManifest` and the `__metadata`
/// install fields.
fn SharedProjection(
	InstalledAt: &Path,

	Manifest: &Value,
) -> ExtensionDescriptionStateDTO {
	let EntryName = InstalledAt
		.file_name()
		.and_then(|Name| Name.to_str())
		.expect("installed directory name");

	let Parsed = Hosted::ExtensionManifest::Parse::Fn(EntryName, Manifest);

	let mut Description =
		ExtensionDescriptionStateDTO::ProjectManifest(&Parsed);

	Description.ExtensionLocation = Value::String(
		crate::VSCode::base::common::uri::URI::file::URL::Fn(InstalledAt),
	);

	Description.IsBuiltin = false;

	Description.TargetPlatform =
		Hosted::ExtensionCompatibility::TargetPlatform::Target_Platform_From_Manifest::Fn(Manifest);

	Description.InstalledTimestamp = Manifest
		.pointer("/__metadata/installedTimestamp")
		.and_then(Value::as_u64);

	Description
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::{
	ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO as ExtensionDescriptionStateDTO,
	ExtensionManagement::VSIXInstaller::{
		Contract::InstallError,
		Install::BuildDescription,
	},
};
