//! # LibraryMountain::Test::RouteGenerated::Generated::Generated_Valid_Combinations_Pass_Mountain_Validate: Generated_Valid_Combinations_Pass_Mountain_Validate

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
	let mut Seen = 0usize;

	for Row in ROUTES.iter().filter(|Row| Row.Kind == "Combination") {
		assert_eq!(Row.Status, "Valid", "combination {} status", Row.ID);

		Seen += 1;

		let Generated = Struct_Of(Row, "Combination")
			.unwrap_or_else(|Error| panic!("{Error}"));

		if Row.ExtensionHost == "ExtensionHostWorker" {
			assert!(
				Generated
					.Compile
					.iter()
					.any(|Item| Item == "ExtensionHostWorker"),
				"{}: ExtensionHostWorker requires the ExtensionHostWorker compile flavour",
				Row.ID
			);
		}

		assert_eq!(
			Resolution::Validate::Fn(&Generated),
			Ok(()),
			"valid generated combination {} must be accepted by Mountain::Route::Resolution::Validate::Fn",
			Row.ID
		);
	}

	assert!(Seen > 0, "generated table must contain combination rows");
}
