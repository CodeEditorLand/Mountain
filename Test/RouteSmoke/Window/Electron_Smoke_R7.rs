//! # LibraryMountain::Test::RouteSmoke::Window::Electron_Smoke_R7: Electron_Smoke_R7

#[test]
fn Fn() {
	let R7 = Resolution::From_Pairs::Fn(&[("LandRoute", "Electron")])
		.expect("electron route");

	assert_eq!(Resolution::Validate::Fn(&R7), Ok(()));

	assert_eq!(R7.Shell, Shell::Enum::DimensionShell::Electron);

	assert_eq!(R7.Workbench, Workbench::Enum::DimensionWorkbench::Desktop);

	assert_eq!(
		R7.ExtensionHost,
		ExtensionHost::Enum::DimensionExtensionHost::ServerNode
	);

	assert_eq!(
		R7.Transport,
		Transport::Enum::DimensionTransportEnum::ElectronIPC
	);

	assert_eq!(R7.Compile, vec!["Desktop".to_string()]);

	assert!(!Route::Branch::Predicate::Spawns_Cocoon::Fn(&R7));

	assert!(!Route::Branch::Predicate::Uses_Shims::Fn(&R7));

	assert!(!Route::Branch::Predicate::Uses_Localhost::Fn(&R7));

	assert!(
		!Route::Branch::Predicate::Opens_Window::Fn(&R7),
		"legacy Electron shell is not a Tauri window"
	);

	assert!(!Route::Branch::Predicate::Uses_Channel_Server::Fn(&R7));

	assert!(!Route::Branch::Predicate::Server_Branch::Fn(&R7));

	assert!(!Route::Branch::Predicate::Embedded_Branch::Fn(&R7));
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
