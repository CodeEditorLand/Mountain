//! # LibraryMountain::Test::Route: build-organization route record tests
//!
//! ## Contract
//!
//! - `Presets_All_Validate`: every named preset resolves and passes `Validate`.
//! - `Every_Existing_Profile_Maps_To_A_Valid_Preset`: every profile in
//!   `PROFILES` (existing profiles and the proposed route profiles) maps onto a
//!   preset and validates; no configuration is discarded.
//! - `Every_Overlay_Is_Preserved`: every `.env.Land.*` overlay name is in
//!   `OVERLAYS`; route-relevant overlays map onto a preset and tier-only
//!   overlays return `None` without touching the route.
//! - `Defaults_To_Sidecar`: no env keys resolve to the current product route
//!   (`Tauri`/`Static`/`CocoonNode`/`TauriIPC`/`Static,ExtensionHost`).
//! - `From_Pairs_Applies_Field_Overrides`: `LandRoute` + dimension overrides
//!   compose; `LandProfile` maps by profile name.
//! - `Invalid_Combinations_Name_The_Field`: each invalid Route combination is
//!   refused with `Invalid_Route: <Field>=` naming the offending field.
//! - `VineGRPCWeb_Transport_Is_Routable`: `VineGRPCWeb` parses, validates for
//!   `Shell=Tauri` and `Shell=Browser` with
//!   `Static`/`Bundled`/`Sky`/`Embedded`, is refused for
//!   Node/Electron/Server/Desktop/RemoteWeb/None, and reports the gRPC window
//!   path (no R5 channel server).
//! - `Unknown_Env_Values_Name_The_Field`: unknown preset/profile/dimension
//!   values are refused naming the key.
//! - `Branches_Select_The_Route_Actions`: `Server_Branch`, `Embedded_Branch`,
//!   `Spawns_Cocoon`, `Uses_Shims`, `Uses_Localhost` and `Initial_URL` pick the
//!   right boot action per route (Server launches the server + URL, Static
//!   skips Cocoon, Embedded uses the asset protocol, etc.).
//! - `Dev_URL_Overrides_The_Localhost_Window`: a non-empty `LandDevURL` wins
//!   over `LocalhostURL` for the static/sky/bundled window (with or without
//!   `folder=...`), while Server still loads its server URL and Embedded still
//!   returns the empty `WebviewUrl::App` target.
//! - `Server_Args_And_URL`: the vanilla server flags and URL are exact.
//!
//! ## Limits
//!
//! - Pure: never spawns a process or touches the filesystem.
//! - `From_Env` is exercised through `From_Pairs`; the process env is not
//!   mutated.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut
)]

use LibraryMountain::Route::{
	self,
	ExtensionHost,
	From_Pairs,
	Initial_URL,
	Initial_URL_With_Dev,
	Overlay_Route,
	Preset,
	Profile_Route,
	Shell,
	Transport,
	Validate,
	Workbench,
};

fn Find<'a>(Pairs:&'a [(&str, &str)], Key:&str) -> Option<&'a str> {
	Pairs.iter().find(|Row| Row.0 == Key).map(|Row| Row.1)
}

#[test]
fn Presets_All_Validate() {
	for Row in Route::PRESETS {
		let Route = Preset(Row.0).expect("preset exists");

		assert_eq!(Route.Route, Row.0);

		assert_eq!(
			Validate(&Route),
			Ok(()),
			"preset {} must validate: {}",
			Row.0,
			Route::Describe(&Route)
		);
	}
}

#[test]
fn Every_Existing_Profile_Maps_To_A_Valid_Preset() {
	for (Profile, PresetName) in Route::PROFILES {
		let Route = Profile_Route(Profile)
			.unwrap_or_else(|| panic!("profile {Profile} must map to a route"));

		assert_eq!(Route.Route, PresetName, "profile {Profile}");

		assert_eq!(
			Validate(&Route),
			Ok(()),
			"profile {Profile} -> {} must validate",
			Route.Route
		);
	}

	for Existing in [
		"bundler-preparation",
		"debug",
		"debug-electron",
		"debug-mountain",
		"production",
		"release",
		"web-browser",
		"debug-electron-bundled",
		"debug-browser-bundled",
		"debug-sessions-bundled",
		"debug-workbench-bundled",
		"debug-bundled-all",
		"oxc-bundle",
		"swc-bundle",
	] {
		assert!(
			Profile_Route(Existing).is_some(),
			"existing profile {Existing} must be preserved as a mapping"
		);
	}

	assert!(Profile_Route("no-such-profile").is_none());
}

#[test]
fn Every_Overlay_Is_Preserved() {
	for (Overlay, Implication) in Route::OVERLAYS {
		match Implication {
			Some(PresetName) => {
				let Route = Overlay_Route(Overlay)
					.unwrap_or_else(|| panic!("overlay {Overlay} must map"));

				assert_eq!(Route.Route, PresetName);

				assert_eq!(Validate(&Route), Ok(()));
			},

			None => {
				assert!(
					Overlay_Route(Overlay).is_none(),
					"tier-only overlay {Overlay} must leave the route unchanged"
				);
			},
		}
	}

	for Existing in [
		"Bundled",
		"Diagnostics",
		"Extensions",
		"Full",
		"Node",
		"NodeFirst",
		"PostHog",
		"Production",
		"Production.Node",
		"Production.Shim",
		"RustOnly",
		"Shim",
		"Telemetry",
	] {
		assert!(
			Route::OVERLAYS.iter().any(|Row| Row.0 == Existing),
			"overlay {Existing} must be preserved"
		);
	}

	assert!(Overlay_Route("NoSuchOverlay").is_none());
}

#[test]
fn Defaults_To_Sidecar() {
	let Route = From_Pairs(&[]).expect("default route");

	assert_eq!(Route.Route, "Sidecar");

	assert_eq!(Route.Shell, Shell::Enum::Tauri);

	assert_eq!(Route.Workbench, Workbench::Enum::Static);

	assert_eq!(Route.ExtensionHost, ExtensionHost::Enum::CocoonNode);

	assert_eq!(Route.Transport, Transport::Enum::TauriIPC);

	assert_eq!(
		Route.Compile,
		vec!["Static".to_string(), "ExtensionHost".to_string()]
	);

	assert_eq!(Validate(&Route), Ok(()));
}

#[test]
fn From_Pairs_Applies_Field_Overrides() {
	let Route = From_Pairs(&[
		("LandRoute", "Sidecar"),
		("LandWorkbench", "Embedded"),
		("LandExtensionHost", "None"),
		("LandCompile", "Static"),
	])
	.expect("overrides");

	assert_eq!(Route.Route, "Sidecar");

	assert_eq!(Route.Workbench, Workbench::Enum::Embedded);

	assert_eq!(Route.ExtensionHost, ExtensionHost::Enum::None);

	assert_eq!(Route.Compile, vec!["Static".to_string()]);

	assert_eq!(Validate(&Route), Ok(()));

	let By_Profile =
		From_Pairs(&[("LandProfile", "debug-server")]).expect("profile");

	assert_eq!(By_Profile.Route, "Server");

	assert_eq!(By_Profile.Workbench, Workbench::Enum::Server);

	assert_eq!(Validate(&By_Profile), Ok(()));

	let By_Preset = From_Pairs(&[("LandRoute", "IPC")]).expect("preset");

	assert_eq!(By_Preset.Route, "IPC");

	assert_eq!(By_Preset.Transport, Transport::Enum::TauriChannel);

	assert_eq!(By_Preset.Compile, vec!["IPC".to_string()]);

	assert_eq!(Validate(&By_Preset), Ok(()));
}

#[test]
fn Invalid_Combinations_Name_The_Field() {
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
		let Route = From_Pairs(Pairs).unwrap_or_else(|Error| {
			panic!("{Label}: parse should succeed, got {Error}")
		});

		let Refusal =
			Validate(&Route).expect_err(&format!("{Label}: must be refused"));

		assert!(
			Refusal.starts_with(Expected),
			"{Label}: expected refusal starting with `{Expected}`, got `{Refusal}`"
		);
	}
}

#[test]
fn VineGRPC_Transport_Is_Routable() {
	assert_eq!(Transport::As_Str(Transport::Enum::VineGRPC), "VineGRPC");

	assert_eq!(
		Transport::From_Str("VineGRPC"),
		Some(Transport::Enum::VineGRPC)
	);

	for (Preset_Name, Workbench_Value) in [
		("Sidecar", Workbench::Enum::Static),
		("Bundled", Workbench::Enum::Bundled),
		("Sky", Workbench::Enum::Sky),
		("Embedded", Workbench::Enum::Embedded),
	] {
		let Route = From_Pairs(&[
			("LandRoute", Preset_Name),
			("LandTransport", "VineGRPC"),
		])
		.expect("VineGRPC override parses");

		assert_eq!(Route.Transport, Transport::Enum::VineGRPC, "{Preset_Name}");

		assert_eq!(Route.Workbench, Workbench_Value, "{Preset_Name}");

		assert_eq!(
			Validate(&Route),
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
		let Route = From_Pairs(Pairs).expect("pairs parse");

		let Refusal = Validate(&Route)
			.expect_err(&format!("{Label}: VineGRPC must be refused"));

		assert!(
			Refusal.starts_with("Invalid_Route: "),
			"{Label}: unexpected refusal {Refusal}"
		);
	}
}

#[test]
fn VineGRPCWeb_Transport_Is_Routable() {
	assert_eq!(Transport::As_Str(Transport::Enum::VineGRPCWeb), "VineGRPCWeb");

	assert_eq!(
		Transport::From_Str("VineGRPCWeb"),
		Some(Transport::Enum::VineGRPCWeb)
	);

	for (Preset_Name, Workbench_Value, Runtime_Path) in [
		("Sidecar", Workbench::Enum::Static, "window"),
		("Bundled", Workbench::Enum::Bundled, "window"),
		("Sky", Workbench::Enum::Sky, "window"),
		("Embedded", Workbench::Enum::Embedded, "embedded-window"),
	] {
		let Route = From_Pairs(&[
			("LandRoute", Preset_Name),
			("LandTransport", "VineGRPCWeb"),
		])
		.expect("VineGRPCWeb override parses");

		assert_eq!(
			Route.Transport,
			Transport::Enum::VineGRPCWeb,
			"{Preset_Name}"
		);

		assert_eq!(Route.Workbench, Workbench_Value, "{Preset_Name}");

		assert_eq!(
			Validate(&Route),
			Ok(()),
			"{Preset_Name}: VineGRPCWeb must validate"
		);

		assert!(
			!Route::Uses_Channel_Server(&Route),
			"{Preset_Name}: VineGRPCWeb must not serve the R5 channel server"
		);

		assert!(
			!Route::Required_Features(&Route).contains(&"RouteIPC"),
			"{Preset_Name}: VineGRPCWeb must not require RouteIPC"
		);

		assert_eq!(
			Route::Runtime_Path(&Route),
			Runtime_Path,
			"{Preset_Name}: VineGRPCWeb window path"
		);
	}

	for (Preset_Name, Workbench_Value) in [
		("Sidecar", Workbench::Enum::Static),
		("Bundled", Workbench::Enum::Bundled),
		("Sky", Workbench::Enum::Sky),
		("Embedded", Workbench::Enum::Embedded),
	] {
		let Route = From_Pairs(&[
			("LandRoute", Preset_Name),
			("LandShell", "Browser"),
			("LandTransport", "VineGRPCWeb"),
		])
		.expect("Browser VineGRPCWeb override parses");

		assert_eq!(Route.Shell, Shell::Enum::Browser, "{Preset_Name}");

		assert_eq!(Route.Workbench, Workbench_Value, "{Preset_Name}");

		assert_eq!(
			Validate(&Route),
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
		let Route = From_Pairs(Pairs).expect("pairs parse");

		let Refusal = Validate(&Route)
			.expect_err(&format!("{Label}: VineGRPCWeb must be refused"));

		assert!(
			Refusal.starts_with("Invalid_Route: "),
			"{Label}: unexpected refusal {Refusal}"
		);
	}

	let Web = Preset("VineGRPCWeb").expect("VineGRPCWeb preset");

	assert_eq!(Web.Shell, Shell::Enum::Tauri);

	assert_eq!(Web.Workbench, Workbench::Enum::Static);

	assert_eq!(Web.Transport, Transport::Enum::VineGRPCWeb);

	assert_eq!(
		Route::Required_Features(&Web),
		vec!["RouteWindow", "RouteCocoon"]
	);

	assert_eq!(
		Profile_Route("debug-vine-grpc-web")
			.expect("debug-vine-grpc-web profile")
			.Transport,
		Transport::Enum::VineGRPCWeb
	);

	assert_eq!(
		Profile_Route("debug-vine-grpc")
			.expect("debug-vine-grpc profile")
			.Transport,
		Transport::Enum::VineGRPC
	);
}

#[test]
fn Unknown_Env_Values_Name_The_Field() {
	let Cases:[(&str, &[(&str, &str)], &str); 5] = [
		(
			"unknown route",
			&[("LandRoute", "Moon")],
			"Invalid_Route: LandRoute=Moon:",
		),
		(
			"unknown profile",
			&[("LandProfile", "nope")],
			"Invalid_Route: LandProfile=nope:",
		),
		(
			"unknown shell",
			&[("LandShell", "Qt")],
			"Invalid_Route: LandShell=Qt:",
		),
		(
			"unknown workbench",
			&[("LandWorkbench", "Magma")],
			"Invalid_Route: LandWorkbench=Magma:",
		),
		(
			"unknown transport",
			&[("LandTransport", "Carrier_Pigeon")],
			"Invalid_Route: LandTransport=Carrier_Pigeon:",
		),
	];

	for (Label, Pairs, Expected) in Cases {
		let Refusal = From_Pairs(Pairs).expect_err(Label);

		assert!(
			Refusal.starts_with(Expected),
			"{Label}: expected `{Expected}`, got `{Refusal}`"
		);
	}
}

#[test]
fn Branches_Select_The_Route_Actions() {
	let Server = Preset("Server").expect("server");

	assert!(Route::Server_Branch(&Server));

	assert!(!Route::Uses_Shims(&Server));

	assert!(!Route::Spawns_Cocoon(&Server));

	assert!(!Route::Uses_Localhost(&Server));

	assert!(!Route::Embedded_Branch(&Server));

	let Static = Preset("Static").expect("static");

	assert!(!Route::Server_Branch(&Static));

	assert!(Route::Uses_Shims(&Static));

	assert!(!Route::Spawns_Cocoon(&Static));

	assert!(Route::Uses_Localhost(&Static));

	let Sidecar = Preset("Sidecar").expect("sidecar");

	assert!(Route::Uses_Shims(&Sidecar));

	assert!(Route::Spawns_Cocoon(&Sidecar));

	assert!(Route::Uses_Localhost(&Sidecar));

	let Embedded = Preset("Embedded").expect("embedded");

	assert!(Route::Embedded_Branch(&Embedded));

	assert!(Route::Spawns_Cocoon(&Embedded));

	assert!(!Route::Uses_Localhost(&Embedded));

	let Minimal = Preset("Minimal").expect("minimal");

	assert!(Route::Embedded_Branch(&Minimal));

	assert!(!Route::Spawns_Cocoon(&Minimal));

	assert!(!Route::Uses_Localhost(&Minimal));

	let IPC = Preset("IPC").expect("ipc");

	assert!(Route::Spawns_Cocoon(&IPC));

	assert_eq!(IPC.Transport, Transport::Enum::TauriChannel);

	let Headless = Preset("Headless").expect("headless");

	assert!(!Route::Uses_Shims(&Headless));

	assert!(Route::Spawns_Cocoon(&Headless));

	assert!(!Route::Uses_Localhost(&Headless));

	let Remote = Preset("Remote").expect("remote");

	assert!(!Route::Uses_Shims(&Remote));

	assert!(!Route::Spawns_Cocoon(&Remote));

	assert!(!Route::Uses_Localhost(&Remote));

	let Worker = Preset("Worker").expect("worker");

	assert!(Route::Uses_Shims(&Worker));

	assert!(!Route::Spawns_Cocoon(&Worker));
}

#[test]
fn Initial_URL_Follows_The_Route() {
	let Server = Preset("Server").expect("server");

	assert_eq!(
		Initial_URL(
			&Server,
			"http://localhost:4000",
			"http://127.0.0.1:8129/",
			""
		),
		"http://127.0.0.1:8129/"
	);

	assert_eq!(
		Initial_URL(
			&Server,
			"http://localhost:4000",
			"http://127.0.0.1:8129/",
			"folder=%2Ftmp%2Fw"
		),
		"http://127.0.0.1:8129/?folder=%2Ftmp%2Fw"
	);

	let Static = Preset("Static").expect("static");

	assert_eq!(
		Initial_URL(&Static, "http://localhost:4000", "", ""),
		"http://localhost:4000/index.html"
	);

	assert_eq!(
		Initial_URL(&Static, "http://localhost:4000", "", "folder=%2Ftmp"),
		"http://localhost:4000/?folder=%2Ftmp"
	);

	assert_eq!(
		Initial_URL(
			&Preset("Embedded").expect("embedded"),
			"http://localhost:4000",
			"",
			"folder=%2Ftmp"
		),
		""
	);
}

#[test]
fn Server_Args_And_URL() {
	assert_eq!(
		LibraryMountain::ProcessManagement::ServerManagement::Args(
			8129,
			std::path::Path::new("/tmp/land-server"),
		),
		vec![
			"--start-server".to_string(),
			"--host".to_string(),
			"127.0.0.1".to_string(),
			"--port".to_string(),
			"8129".to_string(),
			"--without-connection-token".to_string(),
			"--accept-server-license-terms".to_string(),
			"--server-data-dir".to_string(),
			"/tmp/land-server".to_string(),
		]
	);

	assert_eq!(
		LibraryMountain::ProcessManagement::ServerManagement::URL(8129),
		"http://127.0.0.1:8129/"
	);
}

#[test]
fn Required_Features_Cover_Route_Branches() {
	let Route_Features = [
		"RouteCocoon",
		"RouteEmbedded",
		"RouteIPC",
		"RouteServer",
		"RouteWindow",
	];

	for Row in Route::PRESETS {
		let Preset_Route = Preset(Row.0).expect("preset exists");

		let Required = Route::Required_Features(&Preset_Route);

		assert_eq!(
			Route::Server_Branch(&Preset_Route),
			Required.contains(&"RouteServer"),
			"{}: RouteServer gate mismatch",
			Row.0
		);

		assert_eq!(
			Route::Opens_Window(&Preset_Route),
			Required.contains(&"RouteWindow"),
			"{}: RouteWindow gate mismatch",
			Row.0
		);

		assert_eq!(
			Route::Embedded_Branch(&Preset_Route),
			Required.contains(&"RouteEmbedded"),
			"{}: RouteEmbedded gate mismatch",
			Row.0
		);

		assert_eq!(
			Route::Uses_Channel_Server(&Preset_Route),
			Required.contains(&"RouteIPC"),
			"{}: RouteIPC gate mismatch",
			Row.0
		);

		assert_eq!(
			Route::Spawns_Cocoon(&Preset_Route)
				|| Route::Uses_Grpc_Renderer(&Preset_Route),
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
		Route::Required_Features(&Preset("Server").unwrap()),
		vec!["RouteServer", "RouteWindow"]
	);

	assert_eq!(
		Route::Required_Features(&Preset("IPC").unwrap()),
		vec!["RouteWindow", "RouteIPC", "RouteCocoon"]
	);

	assert_eq!(
		Route::Required_Features(&Preset("Minimal").unwrap()),
		vec!["RouteWindow", "RouteEmbedded", "RouteIPC"]
	);

	assert_eq!(
		Route::Required_Features(&Preset("HeadlessWorker").unwrap()),
		Vec::<&str>::new()
	);

	assert_eq!(
		Route::Required_Features(&Preset("Headless").unwrap()),
		vec!["RouteCocoon"]
	);

	assert_eq!(
		Route::Required_Features(&Preset("WorkerVineGRPCWeb").unwrap()),
		vec!["RouteWindow", "RouteCocoon"]
	);
}

#[test]
fn Variant_Campaign_Features_And_Runtime_Paths() {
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
		let Route =
			Preset(Name).unwrap_or_else(|| panic!("{Name}: preset missing"));

		assert_eq!(Validate(&Route), Ok(()), "{Name}: route must validate");

		assert_eq!(Route::Runtime_Path(&Route), Path, "{Name}: runtime path");

		assert_eq!(
			Route::Required_Features(&Route),
			Features,
			"{Name}: required features"
		);

		assert_eq!(Route::Opens_Window(&Route), Window, "{Name}: opens window");

		assert_eq!(
			Route::Spawns_Cocoon(&Route),
			Cocoon,
			"{Name}: spawns cocoon"
		);

		assert_eq!(
			Route::Uses_Channel_Server(&Route),
			Channel,
			"{Name}: channel server"
		);

		assert_eq!(
			Route::Uses_Localhost(&Route),
			Localhost,
			"{Name}: localhost plugin"
		);

		assert_eq!(Route::Uses_Shims(&Route), Shims, "{Name}: shims");

		assert_eq!(
			Route::Server_Branch(&Route),
			Server,
			"{Name}: server branch"
		);

		assert_eq!(
			Route::Embedded_Branch(&Route),
			Embedded,
			"{Name}: embedded branch"
		);
	}

	// Embedded/Minimal window target is WebviewUrl::App (empty Initial_URL).
	for Name in ["Embedded", "Minimal"] {
		let Route = Preset(Name).unwrap();

		assert_eq!(
			Route::Initial_URL(&Route, "http://localhost:4000", "", ""),
			"",
			"{Name}: embedded target uses WebviewUrl::App"
		);
	}

	// Server loads the vanilla server URL; Remote prefers LandRemoteURL.
	let Server = Preset("Server").unwrap();

	assert_eq!(
		Route::Initial_URL(
			&Server,
			"http://localhost:4000",
			"http://127.0.0.1:9000/",
			""
		),
		"http://127.0.0.1:9000/"
	);

	assert_eq!(
		Route::Initial_URL_With(
			&Preset("Remote").unwrap(),
			"http://localhost:4000",
			"",
			"https://remote.example/",
			""
		),
		"https://remote.example/"
	);
}

#[test]
fn Dev_URL_Overrides_The_Localhost_Window() {
	let Static = Preset("Static").unwrap();

	assert_eq!(
		Initial_URL_With_Dev(
			&Static,
			"http://localhost:4000",
			"",
			"",
			"http://127.0.0.1:8129",
			""
		),
		"http://127.0.0.1:8129/index.html"
	);

	assert_eq!(
		Initial_URL_With_Dev(
			&Static,
			"http://localhost:4000",
			"",
			"",
			"http://127.0.0.1:8129/",
			"folder=%2Ftmp"
		),
		"http://127.0.0.1:8129/?folder=%2Ftmp"
	);

	assert_eq!(
		Initial_URL_With_Dev(&Static, "http://localhost:4000", "", "", "", ""),
		"http://localhost:4000/index.html"
	);

	let Server = Preset("Server").unwrap();

	assert_eq!(
		Initial_URL_With_Dev(
			&Server,
			"http://localhost:4000",
			"http://127.0.0.1:8129/",
			"",
			"http://127.0.0.1:8129",
			""
		),
		"http://127.0.0.1:8129/"
	);

	assert_eq!(
		Initial_URL_With_Dev(
			&Preset("Embedded").unwrap(),
			"http://localhost:4000",
			"",
			"",
			"http://127.0.0.1:8129",
			""
		),
		""
	);
}
