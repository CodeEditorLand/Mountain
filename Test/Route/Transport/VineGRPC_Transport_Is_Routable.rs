//! # LibraryMountain::Test::Route::Transport::VineGRPC_Transport_Is_Routable: VineGRPC_Transport_Is_Routable

#[test]
fn Fn() {

	assert_eq!(
		Transport::As_Str::Fn(Transport::Enum::Enum::VineGRPC),

		"VineGRPC"
	);

	assert_eq!(
		Transport::From_Str::Fn("VineGRPC"),

		Some(Transport::Enum::Enum::VineGRPC)
	);

	for (Preset_Name, Workbench_Value) in [
		("Sidecar", Workbench::Enum::Enum::Static),

		("Bundled", Workbench::Enum::Enum::Bundled),

		("Sky", Workbench::Enum::Enum::Sky),

		("Embedded", Workbench::Enum::Enum::Embedded),
	] {
		let Route = Resolution::From_Pairs::Fn(&[
			("LandRoute", Preset_Name),

			("LandTransport", "VineGRPC"),
		])
		.expect("VineGRPC override parses");

		assert_eq!(
			Route.Transport,

			Transport::Enum::Enum::VineGRPC,

			"{Preset_Name}"
		);

		assert_eq!(Route.Workbench, Workbench_Value, "{Preset_Name}");

		assert_eq!(
			Resolution::Validate::Fn(&Route),

			Ok(()),

			"{Preset_Name}: VineGRPC must validate"
		);
	}

	for (Label, Pairs) in [
		(
			"Browser shell",

			&[
				("LandRoute", "Static"),

				("LandShell", "Browser"),

				("LandTransport", "VineGRPC"),
			][..],
		),

		(
			"Server workbench",

			&[("LandRoute", "Server"), ("LandTransport", "VineGRPC")][..],
		),

		(
			"Desktop workbench",

			&[("LandRoute", "Electron"), ("LandTransport", "VineGRPC")][..],
		),

		(
			"Headless workbench",

			&[("LandRoute", "Headless"), ("LandTransport", "VineGRPC")][..],
		),
	] {
		let Route = Resolution::From_Pairs::Fn(Pairs).expect("pairs parse");

		let Refusal = Resolution::Validate::Fn(&Route)
			.expect_err(&format!("{Label}: VineGRPC must be refused"));

		assert!(
			Refusal.starts_with("Invalid_Route: "),

			"{Label}: unexpected refusal {Refusal}"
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
