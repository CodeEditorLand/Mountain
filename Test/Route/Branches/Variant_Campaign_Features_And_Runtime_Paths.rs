//! # LibraryMountain::Test::Route::Branches::Variant_Campaign_Features_And_Runtime_Paths: Variant_Campaign_Features_And_Runtime_Paths

#[test]
fn Fn() {

	// (preset, runtime path, required features, opens window, spawns cocoon,
	// channel server, localhost plugin, shims, server branch, embedded branch)
	type Case = (
		&'static str,

		&'static str,

		&'static [&'static str],

		bool,

		bool,

		bool,

		bool,

		bool,

		bool,

		bool,
	);

	let Cases:[Case; 9] = [
		(
			"Server",

			"server-window",

			&["RouteServer", "RouteWindow"],

			true,

			false,

			false,

			false,

			false,

			true,

			false,
		),

		(
			"IPC",

			"ipc-window",

			&["RouteWindow", "RouteIPC", "RouteCocoon"],

			true,

			true,

			true,

			true,

			true,

			false,

			false,
		),

		(
			"Embedded",

			"embedded-window",

			&["RouteWindow", "RouteEmbedded", "RouteIPC", "RouteCocoon"],

			true,

			true,

			true,

			false,

			true,

			false,

			true,
		),

		(
			"Minimal",

			"embedded-window",

			&["RouteWindow", "RouteEmbedded", "RouteIPC"],

			true,

			false,

			true,

			false,

			true,

			false,

			true,
		),

		(
			"Headless",

			"headless-service",

			&["RouteCocoon"],

			false,

			true,

			false,

			false,

			false,

			false,

			false,
		),

		(
			"Worker",

			"worker-window",

			&["RouteWindow", "RouteIPC"],

			true,

			false,

			true,

			true,

			true,

			false,

			false,
		),

		(
			"Remote",

			"remote-window",

			&["RouteWindow"],

			true,

			false,

			false,

			false,

			false,

			false,

			false,
		),

		(
			"Electron",

			"electron-service",

			&[],

			false,

			false,

			false,

			false,

			false,

			false,

			false,
		),

		(
			"Static",

			"static-window",

			&["RouteWindow", "RouteIPC"],

			true,

			false,

			true,

			true,

			true,

			false,

			false,
		),
	];

	for (
		Name,

		Path,

		Features,

		Window,

		Cocoon,

		Channel,

		Localhost,

		Shims,

		Server,

		Embedded,
	) in Cases
	{
		let Route = Lookup::Preset::Fn(Name)
			.unwrap_or_else(|| panic!("{Name}: preset missing"));

		assert_eq!(
			Resolution::Validate::Fn(&Route),

			Ok(()),

			"{Name}: route must validate"
		);

		assert_eq!(
			Route::Branch::Path::Runtime_Path::Fn(&Route),

			Path,

			"{Name}: runtime path"
		);

		assert_eq!(
			Route::Branch::Feature::Required_Features::Fn(&Route),

			Features,

			"{Name}: required features"
		);

		assert_eq!(
			Route::Branch::Predicate::Opens_Window::Fn(&Route),

			Window,

			"{Name}: opens window"
		);

		assert_eq!(
			Route::Branch::Predicate::Spawns_Cocoon::Fn(&Route),

			Cocoon,

			"{Name}: spawns cocoon"
		);

		assert_eq!(
			Route::Branch::Predicate::Uses_Channel_Server::Fn(&Route),

			Channel,

			"{Name}: channel server"
		);

		assert_eq!(
			Route::Branch::Predicate::Uses_Localhost::Fn(&Route),

			Localhost,

			"{Name}: localhost plugin"
		);

		assert_eq!(
			Route::Branch::Predicate::Uses_Shims::Fn(&Route),

			Shims,

			"{Name}: shims"
		);

		assert_eq!(
			Route::Branch::Predicate::Server_Branch::Fn(&Route),

			Server,

			"{Name}: server branch"
		);

		assert_eq!(
			Route::Branch::Predicate::Embedded_Branch::Fn(&Route),

			Embedded,

			"{Name}: embedded branch"
		);
	}

	// Embedded/Minimal window target is WebviewURL::App (empty Initial_URL).
	for Name in ["Embedded", "Minimal"] {
		let Route = Lookup::Preset::Fn(Name).unwrap();

		assert_eq!(
			Route::URL::Initial_URL::Fn(
				&Route,

				"http://localhost:4000",

				"",

				""
			),

			"",

			"{Name}: embedded target uses WebviewUrl::App"
		);
	}

	// Server loads the vanilla server URL; Remote prefers LandRemoteURL.
	let Server = Lookup::Preset::Fn("Server").unwrap();

	assert_eq!(
		Route::URL::Initial_URL::Fn(
			&Server,

			"http://localhost:4000",

			"http://127.0.0.1:9000/",

			""
		),

		"http://127.0.0.1:9000/"
	);

	assert_eq!(
		Route::URL::Initial_URL_With::Fn(
			&Lookup::Preset::Fn("Remote").unwrap(),

			"http://localhost:4000",

			"",

			"https://remote.example/",

			""
		),

		"https://remote.example/"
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
