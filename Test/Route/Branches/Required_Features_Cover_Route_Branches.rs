//! # LibraryMountain::Test::Route::Branches::Required_Features_Cover_Route_Branches: Required_Features_Cover_Route_Branches

#[test]
fn Fn() {

	let Route_Features = [
		"RouteCocoon",

		"RouteEmbedded",

		"RouteIPC",

		"RouteServer",

		"RouteWindow",
	];

	for Row in Common::Domain::Route::Presets::Const {
		let Preset_Route = Lookup::Preset::Fn(Row.0).expect("preset exists");

		let Required =
			Route::Branch::Feature::Required_Features::Fn(&Preset_Route);

		assert_eq!(
			Route::Branch::Predicate::Server_Branch::Fn(&Preset_Route),

			Required.contains(&"RouteServer"),

			"{}: RouteServer gate mismatch",

			Row.0
		);

		assert_eq!(
			Route::Branch::Predicate::Opens_Window::Fn(&Preset_Route),

			Required.contains(&"RouteWindow"),

			"{}: RouteWindow gate mismatch",

			Row.0
		);

		assert_eq!(
			Route::Branch::Predicate::Embedded_Branch::Fn(&Preset_Route),

			Required.contains(&"RouteEmbedded"),

			"{}: RouteEmbedded gate mismatch",

			Row.0
		);

		assert_eq!(
			Route::Branch::Predicate::Uses_Channel_Server::Fn(&Preset_Route),

			Required.contains(&"RouteIPC"),

			"{}: RouteIPC gate mismatch",

			Row.0
		);

		assert_eq!(
			Route::Branch::Predicate::Spawns_Cocoon::Fn(&Preset_Route)
				|| Route::Branch::Predicate::Uses_gRPC_Renderer::Fn(
					&Preset_Route
				),

			Required.contains(&"RouteCocoon"),

			"{}: RouteCocoon gate mismatch",

			Row.0
		);

		for Feature in &Required {
			assert!(
				Route_Features.contains(Feature),

				"{}: required feature {} is not a Route* feature",

				Row.0,

				Feature
			);
		}
	}

	// Lean feature sets per route family (build-matrix profiles pass these).
	assert_eq!(
		Route::Branch::Feature::Required_Features::Fn(
			&Lookup::Preset::Fn("Server").unwrap()
		),

		vec!["RouteServer", "RouteWindow"]
	);

	assert_eq!(
		Route::Branch::Feature::Required_Features::Fn(
			&Lookup::Preset::Fn("IPC").unwrap()
		),

		vec!["RouteWindow", "RouteIPC", "RouteCocoon"]
	);

	assert_eq!(
		Route::Branch::Feature::Required_Features::Fn(
			&Lookup::Preset::Fn("Minimal").unwrap()
		),

		vec!["RouteWindow", "RouteEmbedded", "RouteIPC"]
	);

	assert_eq!(
		Route::Branch::Feature::Required_Features::Fn(
			&Lookup::Preset::Fn("HeadlessWorker").unwrap()
		),

		Vec::<&str>::new()
	);

	assert_eq!(
		Route::Branch::Feature::Required_Features::Fn(
			&Lookup::Preset::Fn("Headless").unwrap()
		),

		vec!["RouteCocoon"]
	);

	assert_eq!(
		Route::Branch::Feature::Required_Features::Fn(
			&Lookup::Preset::Fn("WorkerVinegRPCWeb").unwrap()
		),

		vec!["RouteWindow", "RouteCocoon"]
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
