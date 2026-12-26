//! # LibraryMountain::Test::Route::Transport::VineGRPCWeb_Transport_Is_Routable: VineGRPCWeb_Transport_Is_Routable

#[test]
fn Fn() {

	assert_eq!(
		Transport::As_Str::Fn(Transport::Enum::Enum::VineGRPCWeb),

		"VineGRPCWeb"
	);

	assert_eq!(
		Transport::From_Str::Fn("VineGRPCWeb"),

		Some(Transport::Enum::Enum::VineGRPCWeb)
	);

	for (Preset_Name, Workbench_Value, Runtime_Path) in [
		("Sidecar", Workbench::Enum::Enum::Static, "window"),

		("Bundled", Workbench::Enum::Enum::Bundled, "window"),

		("Sky", Workbench::Enum::Enum::Sky, "window"),

		("Embedded", Workbench::Enum::Enum::Embedded, "embedded-window"),
	] {
		let Route = Resolution::From_Pairs::Fn(&[
			("LandRoute", Preset_Name),

			("LandTransport", "VineGRPCWeb"),
		])
		.expect("VineGRPCWeb override parses");

		assert_eq!(
			Route.Transport,

			Transport::Enum::Enum::VineGRPCWeb,

			"{Preset_Name}"
		);

		assert_eq!(Route.Workbench, Workbench_Value, "{Preset_Name}");

		assert_eq!(
			Resolution::Validate::Fn(&Route),

			Ok(()),

			"{Preset_Name}: VineGRPCWeb must validate"
		);

		assert!(
			!Route::Branch::Predicate::Uses_Channel_Server::Fn(&Route),

			"{Preset_Name}: VineGRPCWeb must not serve the R5 channel server"
		);

		assert!(
			!Route::Branch::Feature::Required_Features::Fn(&Route)
				.contains(&"RouteIPC"),

			"{Preset_Name}: VineGRPCWeb must not require RouteIPC"
		);

		assert_eq!(
			Route::Branch::Path::Runtime_Path::Fn(&Route),

			Runtime_Path,

			"{Preset_Name}: VineGRPCWeb window path"
		);
	}

	for (Preset_Name, Workbench_Value) in [
		("Sidecar", Workbench::Enum::Enum::Static),

		("Bundled", Workbench::Enum::Enum::Bundled),

		("Sky", Workbench::Enum::Enum::Sky),

		("Embedded", Workbench::Enum::Enum::Embedded),
	] {
		let Route = Resolution::From_Pairs::Fn(&[
			("LandRoute", Preset_Name),

			("LandShell", "Browser"),

			("LandTransport", "VineGRPCWeb"),
		])
		.expect("Browser VineGRPCWeb override parses");

		assert_eq!(Route.Shell, Shell::Enum::Enum::Browser, "{Preset_Name}");

		assert_eq!(Route.Workbench, Workbench_Value, "{Preset_Name}");

		assert_eq!(
			Resolution::Validate::Fn(&Route),

			Ok(()),

			"{Preset_Name}: Browser VineGRPCWeb must validate"
		);
	}

	for (Label, Pairs) in [
		(
			"Node shell",

			&[
				("LandRoute", "Static"),

				("LandShell", "Node"),

				("LandTransport", "VineGRPCWeb"),
			][..],
		),

		(
			"Electron shell",

			&[("LandRoute", "Electron"), ("LandTransport", "VineGRPCWeb")][..],
		),

		(
			"Server workbench",

			&[("LandRoute", "Server"), ("LandTransport", "VineGRPCWeb")][..],
		),

		(
			"Desktop workbench",

			&[("LandRoute", "Electron"), ("LandTransport", "VineGRPCWeb")][..],
		),

		(
			"RemoteWeb workbench",

			&[("LandRoute", "Remote"), ("LandTransport", "VineGRPCWeb")][..],
		),

		(
			"Headless workbench",

			&[("LandRoute", "Headless"), ("LandTransport", "VineGRPCWeb")][..],
		),

		(
			"Browser VineGRPC",

			&[
				("LandRoute", "Static"),

				("LandShell", "Browser"),

				("LandTransport", "VineGRPC"),
			][..],
		),
	] {
		let Route = Resolution::From_Pairs::Fn(Pairs).expect("pairs parse");

		let Refusal = Resolution::Validate::Fn(&Route)
			.expect_err(&format!("{Label}: VineGRPCWeb must be refused"));

		assert!(
			Refusal.starts_with("Invalid_Route: "),

			"{Label}: unexpected refusal {Refusal}"
		);
	}

	let Web = Lookup::Preset::Fn("VineGRPCWeb").expect("VineGRPCWeb preset");

	assert_eq!(Web.Shell, Shell::Enum::Enum::Tauri);

	assert_eq!(Web.Workbench, Workbench::Enum::Enum::Static);

	assert_eq!(Web.Transport, Transport::Enum::Enum::VineGRPCWeb);

	assert_eq!(
		Route::Branch::Feature::Required_Features::Fn(&Web),

		vec!["RouteWindow", "RouteCocoon"]
	);

	assert_eq!(
		Lookup::Profile_Route::Fn("debug-vine-grpc-web")
			.expect("debug-vine-grpc-web profile")
			.Transport,

		Transport::Enum::Enum::VineGRPCWeb
	);

	assert_eq!(
		Lookup::Profile_Route::Fn("debug-vine-grpc")
			.expect("debug-vine-grpc profile")
			.Transport,

		Transport::Enum::Enum::VineGRPC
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
