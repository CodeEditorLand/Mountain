//! # LibraryMountain::Test::Route::Presets::Every_Existing_Profile_Maps_To_A_Valid_Preset: Every_Existing_Profile_Maps_To_A_Valid_Preset

#[test]
fn Fn() {

	for (Profile, PresetName) in Common::Domain::Route::Profiles::Const {
		let Route = Lookup::Profile_Route::Fn(Profile)
			.unwrap_or_else(|| panic!("profile {Profile} must map to a route"));

		assert_eq!(Route.Route, PresetName, "profile {Profile}");

		assert_eq!(
			Resolution::Validate::Fn(&Route),

			Ok(()),

			"profile {Profile} -> {} must validate",

			Route.Route
		);
	}

	for Existing in [
		"bundler-preparation",

		"debug",

		"debug-electron",

		"debug-mountain",

		"production",

		"release",

		"web-browser",

		"debug-electron-bundled",

		"debug-browser-bundled",

		"debug-sessions-bundled",

		"debug-workbench-bundled",

		"debug-bundled-all",

		"oxc-bundle",

		"swc-bundle",
	] {
		assert!(
			Lookup::Profile_Route::Fn(Existing).is_some(),

			"existing profile {Existing} must be preserved as a mapping"
		);
	}

	assert!(Lookup::Profile_Route::Fn("no-such-profile").is_none());
}

use LibraryMountain::Route::{
	self,
	Dimension::{ExtensionHost, Shell, Transport, Workbench},
	Lookup::{self, Overlay_Route, Preset, Profile_Route},
	Resolution::{self, From_Pairs, Validate},
	URL::{self, Initial_URL, Initial_URL_With_Dev},
};

use crate::Support::Find::Fn as Find;
