//! # LibraryMountain::Test::Route::Presets::Invalid_Combinations_Name_The_Field: Invalid_Combinations_Name_The_Field

#[test]
fn Fn() {

	let Cases:[(&str, &[(&str, &str)], &str); 12] = [
		(
			"Server without ServerNode",

			&[("LandRoute", "Server"), ("LandExtensionHost", "None")],

			"Invalid_Route: ExtensionHost=",
		),

		(
			"Server without ServerWS",

			&[("LandRoute", "Server"), ("LandTransport", "TauriIPC")],

			"Invalid_Route: Transport=",
		),

		(
			"Server with Static compile",

			&[("LandRoute", "Server"), ("LandCompile", "Static")],

			"Invalid_Route: Compile=",
		),

		(
			"Server with Electron shell",

			&[("LandRoute", "Server"), ("LandShell", "Electron")],

			"Invalid_Route: Shell=",
		),

		(
			"Static with ServerNode",

			&[("LandRoute", "Static"), ("LandExtensionHost", "ServerNode")],

			"Invalid_Route: ExtensionHost=",
		),

		(
			"Static without static compile",

			&[("LandRoute", "Static"), ("LandCompile", "ExtensionHost")],

			"Invalid_Route: Compile=",
		),

		(
			"Tauri shell without Tauri transport",

			&[("LandRoute", "Static"), ("LandTransport", "WebSocketDirect")],

			"Invalid_Route: Transport=",
		),

		(
			"Tauri transport without Tauri shell",

			&[("LandRoute", "Sidecar"), ("LandShell", "Browser")],

			"Invalid_Route: Transport=",
		),

		(
			"TauriEvents outside Sky",

			&[("LandRoute", "Static"), ("LandTransport", "TauriEvents")],

			"Invalid_Route: Transport=",
		),

		(
			"WebWorker without worker compile",

			&[("LandRoute", "Worker"), ("LandCompile", "Static")],

			"Invalid_Route: Compile=",
		),

		(
			"Desktop with Tauri shell",

			&[("LandRoute", "Electron"), ("LandShell", "Tauri")],

			"Invalid_Route: Shell=",
		),

		(
			"Empty compile",

			&[("LandRoute", "Sidecar"), ("LandCompile", "")],

			"Invalid_Route: Compile=",
		),
	];

	for (Label, Pairs, Expected) in Cases {
		let Route = Resolution::From_Pairs::Fn(Pairs).unwrap_or_else(|Error| {
			panic!("{Label}: parse should succeed, got {Error}")
		});

		let Refusal = Resolution::Validate::Fn(&Route)
			.expect_err(&format!("{Label}: must be refused"));

		assert!(
			Refusal.starts_with(Expected),

			"{Label}: expected refusal starting with `{Expected}`, got `{Refusal}`"
		);
	}
}

use LibraryMountain::Route::{
	self,
	Dimension::{ExtensionHost, Shell, Transport, Workbench},
	Lookup::{self, Overlay_Route, Preset, Profile_Route},
	Resolution::{self, From_Pairs, Validate},
	URL::{self, Initial_URL, Initial_URL_With_Dev},
};

use crate::Support::Find::Fn as Find;
