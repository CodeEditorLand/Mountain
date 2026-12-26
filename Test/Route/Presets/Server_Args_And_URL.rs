//! # LibraryMountain::Test::Route::Presets::Server_Args_And_URL: Server_Args_And_URL

#[test]
fn Fn() {

	assert_eq!(
		LibraryMountain::ProcessManagement::ServerManagement::Endpoint::Args::Fn(
			8129,

			std::path::Path::new("/tmp/land-server"),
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
}

use LibraryMountain::Route::{
	self,
	Dimension::{ExtensionHost, Shell, Transport, Workbench},
	Lookup::{self, Overlay_Route, Preset, Profile_Route},
	Resolution::{self, From_Pairs, Validate},
	URL::{self, Initial_URL, Initial_URL_With_Dev},
};

use crate::Support::Find::Fn as Find;
