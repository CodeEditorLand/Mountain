//! # LibraryMountain::Test::Route::Branches::Dev_URL_Overrides_The_Localhost_Window: Dev_URL_Overrides_The_Localhost_Window

#[test]
fn Fn() {

	let Static = Lookup::Preset::Fn("Static").unwrap();

	assert_eq!(
		URL::Initial_URL_With_Dev::Fn(
			&Static,

			"http://localhost:4000",

			"",

			"",

			"http://127.0.0.1:8129",

			""
		),

		"http://127.0.0.1:8129/index.html"
	);

	assert_eq!(
		URL::Initial_URL_With_Dev::Fn(
			&Static,

			"http://localhost:4000",

			"",

			"",

			"http://127.0.0.1:8129/",

			"folder=%2Ftmp"
		),

		"http://127.0.0.1:8129/?folder=%2Ftmp"
	);

	assert_eq!(
		URL::Initial_URL_With_Dev::Fn(
			&Static,

			"http://localhost:4000",

			"",

			"",

			"",

			""
		),

		"http://localhost:4000/index.html"
	);

	assert_eq!(
		URL::Initial_URL_With_Dev::Fn(
			&Lookup::Preset::Fn("Server").unwrap(),

			"http://localhost:4000",

			"http://127.0.0.1:8129/",

			"",

			"http://127.0.0.1:8129",

			""
		),

		"http://127.0.0.1:8129/"
	);

	assert_eq!(
		URL::Initial_URL_With_Dev::Fn(
			&Lookup::Preset::Fn("Embedded").unwrap(),

			"http://localhost:4000",

			"",

			"",

			"http://127.0.0.1:8129",

			""
		),

		""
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
