//! # LibraryMountain::Test::Route::Presets::Presets_All_Validate: Presets_All_Validate

#[test]
fn Fn() {
	for Row in Common::Domain::Route::Presets::Const::Const {
		let Route = Lookup::Preset::Fn(Row.Name).expect("preset exists");

		assert_eq!(Route.Route, Row.Name);

		assert_eq!(
			Resolution::Validate::Fn(&Route),
			Ok(()),
			"preset {} must validate: {}",
			Row.Name,
			Route::Describe::Fn(&Route)
		);
	}
}

use LibraryMountain::Route::{
	self,
	Dimension::{ExtensionHost, Shell, Transport, Workbench},
	Lookup::{self, Overlay_Route, Preset, Profile_Route},
	Resolution::{self, From_Pairs, Validate},
	URL::{self, Initial_URL, Initial_URL_With_Dev},
};

use crate::Support::Find::Fn as Find;
