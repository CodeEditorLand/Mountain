//! # LibraryMountain::Test::RouteSmoke::Window::WorkerBrowser_Smoke_R23_R40: WorkerBrowser_Smoke_R23_R40

#[test]
fn Fn() {
	let R23 = Resolution::From_Pairs::Fn(&[("LandRoute", "WorkerBrowser")])
		.expect("worker browser route");

	assert_eq!(Resolution::Validate::Fn(&R23), Ok(()));

	assert_eq!(R23.Shell, Shell::Enum::Enum::Browser);

	assert_eq!(R23.Workbench, Workbench::Enum::Enum::Bundled);

	assert_eq!(R23.ExtensionHost, ExtensionHost::Enum::Enum::WebWorker);

	assert_eq!(R23.Transport, Transport::Enum::Enum::WebSocketDirect);

	assert_eq!(
		R23.Compile,
		vec!["Static".to_string(), "ExtensionHostWorker".to_string()]
	);

	assert!(
		!Route::Branch::Predicate::Spawns_Cocoon::Fn(&R23),
		"R23/R40 has no Node sidecar (offline/PWA browser workbench)"
	);

	assert!(!Route::Branch::Predicate::Uses_Localhost::Fn(&R23));

	assert!(
		!Route::Branch::Predicate::Opens_Window::Fn(&R23),
		"Browser shell never builds a Tauri window"
	);

	assert!(!Route::Branch::Predicate::Uses_Channel_Server::Fn(&R23));

	assert_eq!(
		Route::Url::Initial_URL::Fn(&R23, "http://localhost:4000", "", ""),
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
		Url::{self, Initial_URL, Initial_URL_With},
	},
};
use crate::Support::ChildGuard::Struct::Struct as Child_Guard;
use crate::Support::Cocoon_Bootstrap_Paths::Fn as Cocoon_Bootstrap_Paths;
use crate::Support::Rest_File::Fn as Rest_File;
