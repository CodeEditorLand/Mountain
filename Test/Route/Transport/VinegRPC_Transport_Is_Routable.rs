//! # LibraryMountain::Test::Route::Transport::VinegRPC_Transport_Is_Routable: VinegRPC_Transport_Is_Routable

#[test]
fn Fn() {

	assert_eq!(
		Transport::As_Str::Fn(Transport::Enum::DimensionTransportEnum::VinegRPC),

		"VinegRPC"
	);

	assert_eq!(
		Transport::From_Str::Fn("VinegRPC"),

		Some(Transport::Enum::DimensionTransportEnum::VinegRPC)
	);

	for (Preset_Name, Workbench_Value) in [
		("Sidecar", Workbench::Enum::DimensionWorkbench::Static),

		("Bundled", Workbench::Enum::DimensionWorkbench::Bundled),

		("Sky", Workbench::Enum::DimensionWorkbench::Sky),

		("Embedded", Workbench::Enum::DimensionWorkbench::Embedded),
	] {
		let Route = Resolution::From_Pairs::Fn(&[
			("LandRoute", Preset_Name),

			("LandTransport", "VinegRPC"),
		])
		.expect("VinegRPC override parses");

		assert_eq!(
			Route.Transport,

			Transport::Enum::DimensionTransportEnum::VinegRPC,

			"{Preset_Name}"
		);

		assert_eq!(Route.Workbench, Workbench_Value, "{Preset_Name}");

		assert_eq!(
			Resolution::Validate::Fn(&Route),

			Ok(()),

			"{Preset_Name}: VinegRPC must validate"
		);
	}

	for (Label, Pairs) in [
		(
			"Browser shell",

			&[
				("LandRoute", "Static"),

				("LandShell", "Browser"),

				("LandTransport", "VinegRPC"),
			][..],
		),

		(
			"Server workbench",

			&[("LandRoute", "Server"), ("LandTransport", "VinegRPC")][..],
		),

		(
			"Desktop workbench",

			&[("LandRoute", "Electron"), ("LandTransport", "VinegRPC")][..],
		),

		(
			"Headless workbench",

			&[("LandRoute", "Headless"), ("LandTransport", "VinegRPC")][..],
		),
	] {
		let Route = Resolution::From_Pairs::Fn(Pairs).expect("pairs parse");

		let Refusal = Resolution::Validate::Fn(&Route)
			.expect_err(&format!("{Label}: VinegRPC must be refused"));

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
