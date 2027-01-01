//! # LibraryMountain::Test::Route::Transport::VinegRPCWeb_Transport_Is_Routable: VinegRPCWeb_Transport_Is_Routable

#[test]
fn Fn() {

	assert_eq!(
		Transport::As_Str::Fn(Transport::Enum::DimensionTransportEnum::VinegRPCWeb),

		"VinegRPCWeb"
	);

	assert_eq!(
		Transport::From_Str::Fn("VinegRPCWeb"),

		Some(Transport::Enum::DimensionTransportEnum::VinegRPCWeb)
	);

	for (Preset_Name, Workbench_Value, Runtime_Path) in [
		("Sidecar", Workbench::Enum::DimensionWorkbench::Static, "window"),

		("Bundled", Workbench::Enum::DimensionWorkbench::Bundled, "window"),

		("Sky", Workbench::Enum::DimensionWorkbench::Sky, "window"),

		("Embedded", Workbench::Enum::DimensionWorkbench::Embedded, "embedded-window"),
	] {
		let Route = Resolution::From_Pairs::Fn(&[
			("LandRoute", Preset_Name),

			("LandTransport", "VinegRPCWeb"),
		])
		.expect("VinegRPCWeb override parses");

		assert_eq!(
			Route.Transport,

			Transport::Enum::DimensionTransportEnum::VinegRPCWeb,

			"{Preset_Name}"
		);

		assert_eq!(Route.Workbench, Workbench_Value, "{Preset_Name}");

		assert_eq!(
			Resolution::Validate::Fn(&Route),

			Ok(()),

			"{Preset_Name}: VinegRPCWeb must validate"
		);

		assert!(
			!Route::Branch::Predicate::Uses_Channel_Server::Fn(&Route),

			"{Preset_Name}: VinegRPCWeb must not serve the R5 channel server"
		);

		assert!(
			!Route::Branch::Feature::Required_Features::Fn(&Route)
				.contains(&"RouteIPC"),

			"{Preset_Name}: VinegRPCWeb must not require RouteIPC"
		);

		assert_eq!(
			Route::Branch::Path::Runtime_Path::Fn(&Route),

			Runtime_Path,

			"{Preset_Name}: VinegRPCWeb window path"
		);
	}

	for (Preset_Name, Workbench_Value) in [
		("Sidecar", Workbench::Enum::DimensionWorkbench::Static),

		("Bundled", Workbench::Enum::DimensionWorkbench::Bundled),

		("Sky", Workbench::Enum::DimensionWorkbench::Sky),

		("Embedded", Workbench::Enum::DimensionWorkbench::Embedded),
	] {
		let Route = Resolution::From_Pairs::Fn(&[
			("LandRoute", Preset_Name),

			("LandShell", "Browser"),

			("LandTransport", "VinegRPCWeb"),
		])
		.expect("Browser VinegRPCWeb override parses");

		assert_eq!(Route.Shell, Shell::Enum::DimensionShell::Browser, "{Preset_Name}");

		assert_eq!(Route.Workbench, Workbench_Value, "{Preset_Name}");

		assert_eq!(
			Resolution::Validate::Fn(&Route),

			Ok(()),

			"{Preset_Name}: Browser VinegRPCWeb must validate"
		);
	}

	for (Label, Pairs) in [
		(
			"Node shell",

			&[
				("LandRoute", "Static"),

				("LandShell", "Node"),

				("LandTransport", "VinegRPCWeb"),
			][..],
		),

		(
			"Electron shell",

			&[("LandRoute", "Electron"), ("LandTransport", "VinegRPCWeb")][..],
		),

		(
			"Server workbench",

			&[("LandRoute", "Server"), ("LandTransport", "VinegRPCWeb")][..],
		),

		(
			"Desktop workbench",

			&[("LandRoute", "Electron"), ("LandTransport", "VinegRPCWeb")][..],
		),

		(
			"RemoteWeb workbench",

			&[("LandRoute", "Remote"), ("LandTransport", "VinegRPCWeb")][..],
		),

		(
			"Headless workbench",

			&[("LandRoute", "Headless"), ("LandTransport", "VinegRPCWeb")][..],
		),

		(
			"Browser VinegRPC",

			&[
				("LandRoute", "Static"),

				("LandShell", "Browser"),

				("LandTransport", "VinegRPC"),
			][..],
		),
	] {
		let Route = Resolution::From_Pairs::Fn(Pairs).expect("pairs parse");

		let Refusal = Resolution::Validate::Fn(&Route)
			.expect_err(&format!("{Label}: VinegRPCWeb must be refused"));

		assert!(
			Refusal.starts_with("Invalid_Route: "),

			"{Label}: unexpected refusal {Refusal}"
		);
	}

	let Web = Lookup::Preset::Fn("VinegRPCWeb").expect("VinegRPCWeb preset");

	assert_eq!(Web.Shell, Shell::Enum::DimensionShell::Tauri);

	assert_eq!(Web.Workbench, Workbench::Enum::DimensionWorkbench::Static);

	assert_eq!(Web.Transport, Transport::Enum::DimensionTransportEnum::VinegRPCWeb);

	assert_eq!(
		Route::Branch::Feature::Required_Features::Fn(&Web),

		vec!["RouteWindow", "RouteCocoon"]
	);

	assert_eq!(
		Lookup::Profile_Route::Fn("debug-vine-grpc-web")
			.expect("debug-vine-grpc-web profile")
			.Transport,

		Transport::Enum::DimensionTransportEnum::VinegRPCWeb
	);

	assert_eq!(
		Lookup::Profile_Route::Fn("debug-vine-grpc")
			.expect("debug-vine-grpc profile")
			.Transport,

		Transport::Enum::DimensionTransportEnum::VinegRPC
	);
}

use LibraryMountain::Route::{
	self,
	Dimension::{ExtensionHost, Shell, Transport, Workbench},
	Lookup::{self, Overlay_Route, Preset, Profile_Route},
	Resolution::{self, From_Pairs, Validate},
	URL::{self, Initial_URL, Initial_URL_With_Dev},
};

use crate::Support::Find::Fn as Find;
