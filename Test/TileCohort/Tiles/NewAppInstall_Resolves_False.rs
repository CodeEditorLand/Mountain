//! # LibraryMountain::Test::TileCohort::Tiles::NewAppInstall_Resolves_False: NewAppInstall_Resolves_False

#[test]
fn Fn() {

	assert_eq!(
		NewInstall_Tile::Effect::Resolve::Fn("[]").expect("empty args"),

		"false"
	);

	assert_eq!(
		NewInstall_Tile::Effect::Resolve::Fn("{}").expect("object args"),

		"false"
	);

	assert!(
		NewInstall_Tile::Effect::Resolve::Fn("not json")
			.expect_err("invalid")
			.starts_with("Invalid_Args:")
	);

	assert_eq!(
		NewInstall_Tile::Contract::TILE::Const,

		"Mountain/VSCodeAPI/env/isNewAppInstall"
	);

	assert_eq!(
		NewInstall_Tile::Contract::SURFACE::Const,

		"VSCodeAPI/env/isNewAppInstall"
	);

	assert_eq!(
		NewInstall_Tile::Struct::SURFACE,

		"VSCodeAPI/env/isNewAppInstall"
	);

	// The tile mirrors the extension API value derived from the fixed
	// `telemetryInfo.firstSessionDate` seed, not the separate dynamic
	// `environment.isNewAppInstall` init-data field.
	assert_eq!(
		LibraryMountain::ProcessManagement::InitializationData::Identity::FirstSessionDate::Const,

		"2024-01-01T00:00:00.000Z"
	);

	let Root = std::env::temp_dir()
		.join(format!("mountain-new-install-cohort-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(&Root).expect("temp root");

	assert!(
		LibraryMountain::ProcessManagement::InitializationData::Identity::IsNewAppInstallAt::Fn(
			&Root
		),

		"environment.isNewAppInstall is true for a fresh profile"
	);

	let Marker =
		LibraryMountain::ProcessManagement::InitializationData::Identity::NewInstallMarker::Fn(
			&Root,
		);

	std::fs::create_dir_all(Marker.parent().expect("marker parent"))
		.expect("marker dir");

	std::fs::write(&Marker, "{}").expect("marker write");

	assert!(
		!LibraryMountain::ProcessManagement::InitializationData::Identity::IsNewAppInstallAt::Fn(
			&Root
		),

		"environment.isNewAppInstall turns false once storage.json exists"
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use serde_json::{Value, json};

use LibraryMountain::{
	ExtHostRPC::MainThreadCommandsShape::executeCommand as RPC_Tile,
	Generated::Index::Contract::Surface,
	VSCodeAPI::{
		commands::{
			executeCommand as Command_Tile,
			getCommands as GetCommands_Tile,
		},
		env::isNewAppInstall as NewInstall_Tile,
		window::{
			showErrorMessage as Error_Tile,
			showInformationMessage as Info_Tile,
			showWarningMessage as Warning_Tile,
		},
		workspace::{
			applyEdit as ApplyEdit_Tile,
			getConfiguration as Config_Tile,
			saveAll as SaveAll_Tile,
		},
	},
};

use crate::{OverrideSurfaces, Support::Parsed::Fn as Parsed};
