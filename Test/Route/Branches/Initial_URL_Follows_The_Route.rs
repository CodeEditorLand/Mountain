//! # LibraryMountain::Test::Route::Branches::Initial_URL_Follows_The_Route: Initial_URL_Follows_The_Route

#[test]
fn Fn() {

	let Server = Lookup::Preset::Fn("Server").expect("server");

	assert_eq!(
		URL::Initial_URL::Fn(
			&Server,

			"http://localhost:4000",

			"http://127.0.0.1:8129/",

			""
		),

		"http://127.0.0.1:8129/"
	);

	assert_eq!(
		URL::Initial_URL::Fn(
			&Server,

			"http://localhost:4000",

			"http://127.0.0.1:8129/",

			"folder=%2Ftmp%2Fw"
		),

		"http://127.0.0.1:8129/?folder=%2Ftmp%2Fw"
	);

	let Static = Lookup::Preset::Fn("Static").expect("static");

	assert_eq!(
		URL::Initial_URL::Fn(&Static, "http://localhost:4000", "", ""),

		"http://localhost:4000/index.html"
	);

	assert_eq!(
		URL::Initial_URL::Fn(
			&Static,

			"http://localhost:4000",

			"",

			"folder=%2Ftmp"
		),

		"http://localhost:4000/?folder=%2Ftmp"
	);

	assert_eq!(
		URL::Initial_URL::Fn(
			&Lookup::Preset::Fn("Embedded").expect("embedded"),

			"http://localhost:4000",

			"",

			"folder=%2Ftmp"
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
