//! # LibraryMountain::Test::RouteSmoke::Window::Worker_Smoke_R10: Worker_Smoke_R10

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

#[test]
fn Fn() {
	let R10 = Resolution::From_Pairs::Fn(&[("LandRoute", "Worker")]).expect("worker route");

	assert_eq!(Resolution::Validate::Fn(&R10), Ok(()));

	assert_eq!(R10.Shell, Shell::Enum::Enum::Tauri);

	assert_eq!(R10.Workbench, Workbench::Enum::Enum::Static);

	assert_eq!(R10.ExtensionHost, ExtensionHost::Enum::Enum::WebWorker);

	assert_eq!(R10.Transport, Transport::Enum::Enum::TauriIPC);

	assert_eq!(
		R10.Compile,
		vec!["Static".to_string(), "ExtensionHostWorker".to_string()]
	);

	assert!(
		!Route::Branch::Predicate::Spawns_Cocoon::Fn(&R10),
		"R10 has no Node sidecar; the WebWorker extension host runs in \
		 extensionHostWorker.js"
	);

	assert!(Route::Branch::Predicate::Uses_Shims::Fn(&R10));

	assert!(Route::Branch::Predicate::Uses_Localhost::Fn(&R10));

	assert!(Route::Branch::Predicate::Opens_Window::Fn(&R10));

	assert!(Route::Branch::Predicate::Uses_Channel_Server::Fn(&R10));

	assert_eq!(
		Route::Url::Initial_URL::Fn(&R10, "http://localhost:4000", "", ""),
		"http://localhost:4000/index.html"
	);

	// The WebWorker extension-host entry the route loads must exist in the
	// Rest tree.
	assert!(
		Rest_File("out/vs/workbench/api/worker/extensionHostWorker.js")
			.is_some(),
		"Rest compiled tree is missing \
		 out/vs/workbench/api/worker/extensionHostWorker.js (R10 WebWorker host)"
	);
}
