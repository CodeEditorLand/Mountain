//! # LibraryMountain::Test::RouteGenerated::Table::Route_Table_Pins_Are_23_39_13: Route_Table_Pins_Are_23_39_13

#[test]
fn Fn() {

	assert_eq!(Common::Domain::Route::Presets::Const.len(), 23, "23 presets");

	assert_eq!(Common::Domain::Route::Profiles::Const.len(), 39, "39 profiles");

	assert_eq!(Common::Domain::Route::Overlays::Const.len(), 13, "13 overlays");
}

use LibraryMountain::{
	Generated::Index::Route::{COUNT, INVARIANTS, ROUTES, Row},
	Route::{
		self,
		Dimension::{ExtensionHost, Shell, Transport, Workbench},
		Lookup::{self, Overlay_Route, Preset, Profile_Route},
		Record::{self, Struct},
		Resolution::{self, Validate},
	},
};

use crate::Support::{
	Compile_For::Fn as Compile_For,
	Derived_Overlays::Fn as Derived_Overlays,
	Derived_Profiles::Fn as Derived_Profiles,
	Same_Dims::Fn as Same_Dims,
	Struct_Of::Fn as Struct_Of,
};
