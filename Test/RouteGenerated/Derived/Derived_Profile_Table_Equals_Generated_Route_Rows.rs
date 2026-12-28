//! # LibraryMountain::Test::RouteGenerated::Derived::Derived_Profile_Table_Equals_Generated_Route_Rows: Derived_Profile_Table_Equals_Generated_Route_Rows

#[test]
fn Fn() {

	let mut Derived = Derived_Profiles();

	let mut Declared = Common::Domain::Route::Profiles::Const.to_vec();

	assert_eq!(Derived.len(), 39, "39 generated profile rows");

	Derived.sort();

	Declared.sort();

	assert_eq!(
		Derived, Declared,

		"Common::Domain::Route::Profiles::Const must equal the generated Kind: \"Profile\" rows"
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

use crate::Support::{
	Compile_For::Fn as Compile_For,
	Derived_Overlays::Fn as Derived_Overlays,
	Derived_Profiles::Fn as Derived_Profiles,
	Same_Dims::Fn as Same_Dims,
	Struct_Of::Fn as Struct_Of,
};
