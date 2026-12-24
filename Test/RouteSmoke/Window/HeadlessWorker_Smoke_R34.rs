//! # LibraryMountain::Test::RouteSmoke::Window::HeadlessWorker_Smoke_R34: HeadlessWorker_Smoke_R34

#[test]
fn Fn() {
	let R34 = Resolution::From_Pairs::Fn(&[("LandRoute", "HeadlessWorker")])
		.expect("headless worker route");

	assert_eq!(Resolution::Validate::Fn(&R34), Ok(()));

	assert_eq!(R34.Shell, Shell::Enum::Enum::Node);

	assert_eq!(R34.Workbench, Workbench::Enum::Enum::None);

	assert_eq!(R34.ExtensionHost, ExtensionHost::Enum::Enum::WebWorker);

	assert_eq!(R34.Transport, Transport::Enum::Enum::WebSocketDirect);

	assert_eq!(
		R34.Compile,
		vec!["Static".to_string(), "ExtensionHostWorker".to_string()]
	);

	assert!(
		!Route::Branch::Predicate::Spawns_Cocoon::Fn(&R34),
		"R34 runs the WebWorker extension host, not Cocoon"
	);

	assert!(!Route::Branch::Predicate::Uses_Shims::Fn(&R34));

	assert!(!Route::Branch::Predicate::Uses_Localhost::Fn(&R34));

	assert!(!Route::Branch::Predicate::Opens_Window::Fn(&R34));

	assert!(!Route::Branch::Predicate::Uses_Channel_Server::Fn(&R34));

	assert!(!Route::Branch::Predicate::Server_Branch::Fn(&R34));

	assert!(!Route::Branch::Predicate::Embedded_Branch::Fn(&R34));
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
