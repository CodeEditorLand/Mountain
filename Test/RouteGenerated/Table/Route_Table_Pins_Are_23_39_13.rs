//! # LibraryMountain::Test::RouteGenerated::Table::Route_Table_Pins_Are_23_39_13: Route_Table_Pins_Are_23_39_13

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
use crate::Support::Compile_For::Fn as Compile_For;
use crate::Support::Derived_Overlays::Fn as Derived_Overlays;
use crate::Support::Derived_Profiles::Fn as Derived_Profiles;
use crate::Support::Same_Dims::Fn as Same_Dims;
use crate::Support::Struct_Of::Fn as Struct_Of;

#[test]
fn Fn() {
	assert_eq!(Route::Table::Presets::Const.len(), 23, "23 presets");

	assert_eq!(Route::Table::Profiles::Const.len(), 39, "39 profiles");

	assert_eq!(Route::Table::Overlays::Const.len(), 13, "13 overlays");
}
