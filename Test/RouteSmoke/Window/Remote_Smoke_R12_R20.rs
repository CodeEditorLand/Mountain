//! # LibraryMountain::Test::RouteSmoke::Window::Remote_Smoke_R12_R20: Remote_Smoke_R12_R20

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
	let Remote = Resolution::From_Pairs::Fn(&[("LandRoute", "Remote")]).expect("remote route");

	assert_eq!(Resolution::Validate::Fn(&Remote), Ok(()));

	assert_eq!(Remote.Shell, Shell::Enum::Enum::Tauri);

	assert_eq!(Remote.Workbench, Workbench::Enum::Enum::RemoteWeb);

	assert_eq!(Remote.ExtensionHost, ExtensionHost::Enum::Enum::ServerNode);

	assert_eq!(Remote.Transport, Transport::Enum::Enum::ServerWS);

	assert_eq!(Remote.Compile, vec!["Static".to_string()]);

	assert!(
		!Route::Branch::Predicate::Spawns_Cocoon::Fn(&Remote),
		"R12/R20 uses the remote server extension host, not local Cocoon"
	);

	assert!(!Route::Branch::Predicate::Server_Branch::Fn(&Remote));

	assert!(!Route::Branch::Predicate::Uses_Shims::Fn(&Remote));

	assert!(!Route::Branch::Predicate::Uses_Localhost::Fn(&Remote));

	assert!(Route::Branch::Predicate::Opens_Window::Fn(&Remote));

	assert!(!Route::Branch::Predicate::Uses_Channel_Server::Fn(&Remote));

	// Remote workbench URL wiring: LandRemoteURL wins, then the server URL,
	// then the localhost fallback.
	assert_eq!(
		Url::Initial_URL_With::Fn(
			&Remote,
			"http://localhost:4000",
			"",
			"https://remote.example/",
			""
		),
		"https://remote.example/"
	);

	assert_eq!(
		Url::Initial_URL_With::Fn(
			&Remote,
			"http://localhost:4000",
			"",
			"https://remote.example/",
			"folder=%2Fw"
		),
		"https://remote.example/?folder=%2Fw"
	);

	assert_eq!(
		Url::Initial_URL_With::Fn(
			&Remote,
			"http://localhost:4000",
			"http://127.0.0.1:9000/",
			"",
			""
		),
		"http://127.0.0.1:9000/"
	);

	assert_eq!(
		Url::Initial_URL_With::Fn(&Remote, "http://localhost:4000", "", "", ""),
		"http://localhost:4000/index.html"
	);

	// The remote server entry (`serve.js`) must exist in the Rest tree.
	assert!(
		Rest_File("serve.js").is_some(),
		"Rest tree is missing serve.js (R12/R20 remote server)"
	);
}
