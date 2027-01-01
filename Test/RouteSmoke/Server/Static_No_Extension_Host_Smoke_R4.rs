//! # LibraryMountain::Test::RouteSmoke::Server::Static_No_Extension_Host_Smoke_R4: Static_No_Extension_Host_Smoke_R4

#[test]
fn Fn() {
	let Route = Resolution::From_Pairs::Fn(&[("LandRoute", "Static")])
		.expect("static route");

	assert_eq!(Resolution::Validate::Fn(&Route), Ok(()));

	assert_eq!(Route.Shell, Shell::Enum::DimensionShell::Tauri);

	assert_eq!(Route.Workbench, Workbench::Enum::DimensionWorkbench::Static);

	assert_eq!(
		Route.ExtensionHost,
		ExtensionHost::Enum::DimensionExtensionHost::None
	);

	assert_eq!(
		Route.Transport,
		Transport::Enum::DimensionTransportEnum::TauriIPC
	);

	assert_eq!(Route.Compile, vec!["Static".to_string()]);

	assert!(
		!Route::Branch::Predicate::Spawns_Cocoon::Fn(&Route),
		"R4 must not spawn Cocoon"
	);

	assert!(Route::Branch::Predicate::Uses_Shims::Fn(&Route));

	assert!(Route::Branch::Predicate::Uses_Localhost::Fn(&Route));

	assert!(Route::Branch::Predicate::Opens_Window::Fn(&Route));

	assert!(Route::Branch::Predicate::Uses_Channel_Server::Fn(&Route));

	assert!(!Route::Branch::Predicate::Server_Branch::Fn(&Route));

	assert!(!Route::Branch::Predicate::Embedded_Branch::Fn(&Route));

	assert_eq!(
		Route::URL::Initial_URL::Fn(&Route, "http://localhost:4000", "", ""),
		"http://localhost:4000/index.html"
	);

	assert_eq!(
		Route::URL::Initial_URL::Fn(
			&Route,
			"http://localhost:4000",
			"",
			"folder=%2Ftmp"
		),
		"http://localhost:4000/?folder=%2Ftmp"
	);

	// R4 is also reachable as Sidecar with ExtensionHost=None.
	let Variant = Resolution::From_Pairs::Fn(&[
		("LandRoute", "Sidecar"),
		("LandExtensionHost", "None"),
		("LandCompile", "Static"),
	])
	.expect("sidecar no-ext-host variant");

	assert_eq!(Resolution::Validate::Fn(&Variant), Ok(()));

	assert!(!Route::Branch::Predicate::Spawns_Cocoon::Fn(&Variant));

	assert!(Route::Branch::Predicate::Uses_Localhost::Fn(&Variant));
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
