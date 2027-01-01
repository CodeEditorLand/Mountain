//! # LibraryMountain::Test::RouteSmoke::Window::Grove_Smoke_R6_R18: Grove_Smoke_R6_R18

#[test]
fn Fn() {
	let R6 = Resolution::From_Pairs::Fn(&[("LandRoute", "Grove")])
		.expect("grove route");

	assert_eq!(Resolution::Validate::Fn(&R6), Ok(()));

	assert_eq!(R6.Shell, Shell::Enum::DimensionShell::Tauri);

	assert_eq!(R6.Workbench, Workbench::Enum::DimensionWorkbench::Static);

	assert_eq!(
		R6.ExtensionHost,
		ExtensionHost::Enum::DimensionExtensionHost::GroveWASM
	);

	assert_eq!(R6.Transport, Transport::Enum::DimensionTransportEnum::TauriIPC);

	assert_eq!(
		R6.Compile,
		vec!["Static".to_string(), "ExtensionHost".to_string()]
	);

	assert!(
		!Route::Branch::Predicate::Spawns_Cocoon::Fn(&R6),
		"R6 uses the Grove WASM host, not the Cocoon node sidecar"
	);

	assert!(Route::Branch::Predicate::Uses_Shims::Fn(&R6));

	assert!(Route::Branch::Predicate::Uses_Localhost::Fn(&R6));

	assert!(Route::Branch::Predicate::Opens_Window::Fn(&R6));

	assert!(Route::Branch::Predicate::Uses_Channel_Server::Fn(&R6));

	assert_eq!(
		Route::URL::Initial_URL::Fn(&R6, "http://localhost:4000", "", ""),
		"http://localhost:4000/index.html"
	);

	let R18 = Resolution::From_Pairs::Fn(&[("LandRoute", "GroveWeb")])
		.expect("grove web route");

	assert_eq!(Resolution::Validate::Fn(&R18), Ok(()));

	assert_eq!(R18.Shell, Shell::Enum::DimensionShell::Browser);

	assert_eq!(R18.Workbench, Workbench::Enum::DimensionWorkbench::Bundled);

	assert_eq!(
		R18.ExtensionHost,
		ExtensionHost::Enum::DimensionExtensionHost::GroveWASM
	);

	assert_eq!(
		R18.Transport,
		Transport::Enum::DimensionTransportEnum::WebSocketDirect
	);

	assert_eq!(
		R18.Compile,
		vec!["Static".to_string(), "ExtensionHost".to_string()]
	);

	assert!(
		!Route::Branch::Predicate::Spawns_Cocoon::Fn(&R18),
		"R18 has no Node sidecar"
	);

	assert!(!Route::Branch::Predicate::Uses_Localhost::Fn(&R18));

	assert!(
		!Route::Branch::Predicate::Opens_Window::Fn(&R18),
		"Browser shell never builds a Tauri window"
	);

	assert!(!Route::Branch::Predicate::Uses_Channel_Server::Fn(&R18));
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
