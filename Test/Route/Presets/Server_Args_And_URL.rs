//! # LibraryMountain::Test::Route::Presets::Server_Args_And_URL: Server_Args_And_URL

#[test]
fn Fn() {

	assert_eq!(
		LibraryMountain::ProcessManagement::ServerManagement::Endpoint::Args::With_Smoke_Test_Driver(
			8129,

			std::path::Path::new("/tmp/land-server"),

			false,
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
		LibraryMountain::ProcessManagement::ServerManagement::Endpoint::URL::Fn(
			8129
		),

		"http://127.0.0.1:8129/"
	);

	// Opt-in smoke-test driver: truthy values append the upstream flag after
	// the fixed server arguments; falsy values leave the default list alone.
	for Truthy in ["1", "true", "TRUE", "on", "yes", " Yes ", "enabled"] {
		assert!(
			LibraryMountain::ProcessManagement::ServerManagement::Endpoint::Args::Is_Enabled(
				Truthy
			),

			"{Truthy} opts into the smoke-test driver"
		);
	}

	for Falsy in ["", "0", "false", "off", "no", "smoke"] {
		assert!(
			!LibraryMountain::ProcessManagement::ServerManagement::Endpoint::Args::Is_Enabled(
				Falsy
			),

			"{Falsy} must not opt into the smoke-test driver"
		);
	}

	let mut Smoke = LibraryMountain::ProcessManagement::ServerManagement::Endpoint::Args::Fn(
		8129,

		std::path::Path::new("/tmp/land-server"),
	);

	// Ambient environment must not be assumed clean: strip any flag the test
	// process environment added, then compare the explicit choice.
	Smoke.retain(|Each| Each != "--enable-smoke-test-driver");

	let mut Explicit =
		LibraryMountain::ProcessManagement::ServerManagement::Endpoint::Args::With_Smoke_Test_Driver(
			8129,

			std::path::Path::new("/tmp/land-server"),

			true,
		);

	assert_eq!(
		Explicit.pop(),

		Some(String::from("--enable-smoke-test-driver"))
	);

	assert_eq!(Explicit, Smoke);
}

use LibraryMountain::Route::{
	self,
	Dimension::{ExtensionHost, Shell, Transport, Workbench},
	Lookup::{self, Overlay_Route, Preset, Profile_Route},
	Resolution::{self, From_Pairs, Validate},
	URL::{self, Initial_URL, Initial_URL_With_Dev},
};

use crate::Support::Find::Fn as Find;
