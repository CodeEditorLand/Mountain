//! # LibraryMountain::Test::Route::Presets::Presets_All_Validate: Presets_All_Validate

use LibraryMountain::Route::{
	self,
	Dimension::{ExtensionHost, Shell, Transport, Workbench},
	Lookup::{self, Overlay_Route, Preset, Profile_Route},
	Resolution::{self, From_Pairs, Validate},
	Url::{self, Initial_URL, Initial_URL_With_Dev},
};

use crate::Support::Find::Fn as Find;

#[test]
fn Fn() {
	for Row in Route::Table::Presets::Const {
		let Route = Lookup::Preset::Fn(Row.0).expect("preset exists");

		assert_eq!(Route.Route, Row.0);

		assert_eq!(
			Resolution::Validate::Fn(&Route),
			Ok(()),
			"preset {} must validate: {}",
			Row.0,
			Route::Describe::Fn(&Route)
		);
	}
}
