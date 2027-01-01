//! # LibraryMountain::Test::RouteSmoke::Server::IPC_Smoke_R5: IPC_Smoke_R5

#[test]
fn Fn() {
	let Route =
		Resolution::From_Pairs::Fn(&[("LandRoute", "IPC")]).expect("ipc route");

	assert_eq!(Resolution::Validate::Fn(&Route), Ok(()));

	assert_eq!(Route.Shell, Shell::Enum::DimensionShell::Tauri);

	assert_eq!(Route.Workbench, Workbench::Enum::DimensionWorkbench::Bundled);

	assert_eq!(
		Route.ExtensionHost,
		ExtensionHost::Enum::DimensionExtensionHost::CocoonNode
	);

	assert_eq!(
		Route.Transport,
		Transport::Enum::DimensionTransportEnum::TauriChannel
	);

	assert_eq!(Route.Compile, vec!["IPC".to_string()]);

	assert!(Route::Branch::Predicate::Spawns_Cocoon::Fn(&Route));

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
