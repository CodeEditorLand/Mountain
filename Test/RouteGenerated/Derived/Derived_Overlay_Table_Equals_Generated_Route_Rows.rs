//! # LibraryMountain::Test::RouteGenerated::Derived::Derived_Overlay_Table_Equals_Generated_Route_Rows: Derived_Overlay_Table_Equals_Generated_Route_Rows

#[test]
fn Fn() {
	let mut Derived = Derived_Overlays();

	let mut Declared = Route::Table::Overlays::Const.to_vec();

	assert_eq!(Derived.len(), 13, "13 generated overlay rows");

	Derived.sort();

	Declared.sort();

	assert_eq!(
		Derived, Declared,
		"Route::Table::Overlays::Const must equal the generated Kind: \"Overlay\" rows"
	);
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
use crate::Support::Compile_For::Fn as Compile_For;
use crate::Support::Derived_Overlays::Fn as Derived_Overlays;
use crate::Support::Derived_Profiles::Fn as Derived_Profiles;
use crate::Support::Same_Dims::Fn as Same_Dims;
use crate::Support::Struct_Of::Fn as Struct_Of;
