//! # LibraryMountain::Test::RouteSmoke::Window::Embedded_Minimal_Smoke_R30_R31: Embedded_Minimal_Smoke_R30_R31

#[test]
fn Fn() {
	let Embedded = Resolution::From_Pairs::Fn(&[("LandRoute", "Embedded")])
		.expect("embedded route");

	assert_eq!(Resolution::Validate::Fn(&Embedded), Ok(()));

	assert_eq!(Embedded.Shell, Shell::Enum::DimensionShell::Tauri);

	assert_eq!(
		Embedded.Workbench,
		Workbench::Enum::DimensionWorkbench::Embedded
	);

	assert_eq!(
		Embedded.ExtensionHost,
		ExtensionHost::Enum::DimensionExtensionHost::CocoonNode
	);

	assert_eq!(
		Embedded.Transport,
		Transport::Enum::DimensionTransportEnum::TauriIPC
	);

	assert_eq!(
		Embedded.Compile,
		vec!["Static".to_string(), "ExtensionHost".to_string()]
	);

	assert!(Route::Branch::Predicate::Embedded_Branch::Fn(&Embedded));

	assert!(Route::Branch::Predicate::Spawns_Cocoon::Fn(&Embedded));

	assert!(Route::Branch::Predicate::Opens_Window::Fn(&Embedded));

	assert!(Route::Branch::Predicate::Uses_Channel_Server::Fn(&Embedded));

	assert!(
		!Route::Branch::Predicate::Uses_Localhost::Fn(&Embedded),
		"R30 loads Tauri assets"
	);

	assert!(!Route::Branch::Predicate::Server_Branch::Fn(&Embedded));

	assert_eq!(
		Route::URL::Initial_URL::Fn(&Embedded, "http://localhost:4000", "", ""),
		"",
		"R30 uses WebviewUrl::App"
	);

	let Minimal = Resolution::From_Pairs::Fn(&[("LandRoute", "Minimal")])
		.expect("minimal route");

	assert_eq!(Resolution::Validate::Fn(&Minimal), Ok(()));

	assert_eq!(Minimal.Shell, Shell::Enum::DimensionShell::Tauri);

	assert_eq!(
		Minimal.Workbench,
		Workbench::Enum::DimensionWorkbench::Embedded
	);

	assert_eq!(
		Minimal.ExtensionHost,
		ExtensionHost::Enum::DimensionExtensionHost::None
	);

	assert_eq!(
		Minimal.Transport,
		Transport::Enum::DimensionTransportEnum::TauriIPC
	);

	assert_eq!(Minimal.Compile, vec!["Static".to_string()]);

	assert!(Route::Branch::Predicate::Embedded_Branch::Fn(&Minimal));

	assert!(
		!Route::Branch::Predicate::Spawns_Cocoon::Fn(&Minimal),
		"R31 has no extension host"
	);

	assert!(Route::Branch::Predicate::Opens_Window::Fn(&Minimal));

	assert!(Route::Branch::Predicate::Uses_Channel_Server::Fn(&Minimal));

	assert!(!Route::Branch::Predicate::Uses_Localhost::Fn(&Minimal));

	assert!(!Route::Branch::Predicate::Server_Branch::Fn(&Minimal));

	assert_eq!(
		Route::URL::Initial_URL::Fn(&Minimal, "http://localhost:4000", "", ""),
		""
	);

	// R30/R31 load the workbench through the Tauri asset protocol; the base
	// `tauri.conf.json` keeps `frontendDist` null because Maintain supplies the
	// per-host value through `TauriConfigOverride` (`../Sky/Target` for the
	// Tauri/Tauri-Embed hosts; a URL for Tauri-Server). Maintain does not
	// select `tauri.conf.prod.json`; it remains a legacy config and must still
	// declare the embedded Sky Target path for any external consumer.
	// Tauri configs are JSON5: strip `//` comment lines before parsing.
	let Parse_Config = |Text: &str| -> serde_json::Value {
		let Stripped: String = Text
			.lines()
			.filter(|Line| !Line.trim_start().starts_with("//"))
			.collect::<Vec<_>>()
			.join("\n");

		serde_json::from_str(&Stripped).expect("tauri config json")
	};

	let Root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

	assert_eq!(
		Parse_Config(
			&std::fs::read_to_string(Root.join("tauri.conf.prod.json"))
				.expect("tauri.conf.prod.json"),
		)["build"]["frontendDist"],
		serde_json::json!("../Sky/Target"),
		"legacy tauri.conf.prod.json must still point frontendDist at \
		 ../Sky/Target (not selected by Maintain)"
	);

	assert_eq!(
		Parse_Config(
			&std::fs::read_to_string(Root.join("tauri.conf.json"))
				.expect("tauri.conf.json"),
		)["build"]["frontendDist"],
		serde_json::Value::Null,
		"base config keeps frontendDist null (Maintain's TauriConfigOverride \
		 supplies the per-host value)"
	);
}

use std::{
	io::{BufRead, BufReader},
	process::{Child, Command, Stdio},
	sync::{Arc, Mutex},
	time::{Duration, Instant},
};

use LibraryMountain::{
	ProcessManagement::ServerManagement,
	Route::{
		self,
		Dimension::{ExtensionHost, Shell, Transport, Workbench},
		Lookup::Preset,
		Resolution::{self, From_Pairs, Validate},
		URL::{self, Initial_URL, Initial_URL_With},
	},
};

use crate::Support::{
	ChildGuard::Struct::SupportChildGuard as Child_Guard,
	Cocoon_Bootstrap_Paths::Fn as Cocoon_Bootstrap_Paths,
	Rest_File::Fn as Rest_File,
};
