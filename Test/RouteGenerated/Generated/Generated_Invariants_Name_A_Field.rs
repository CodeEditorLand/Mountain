//! # LibraryMountain::Test::RouteGenerated::Generated::Generated_Invariants_Name_A_Field: Generated_Invariants_Name_A_Field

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
	assert!(INVARIANTS.len() > 0, "generated invariants must not be empty");

	for Invariant in INVARIANTS {
		assert!(
			[
				"Shell=",
				"Workbench=",
				"ExtensionHost=",
				"Transport=",
				"Compile="
			]
			.iter()
			.any(|Field| {
				Invariant
					.strip_prefix("Invalid_Route: ")
					.unwrap_or_else(|| {
						panic!(
							"invariant must start with Invalid_Route: {Invariant}"
						)
					})
					.starts_with(Field)
			}),
			"invariant must name a dimension field: {Invariant}"
		);
	}

	assert_eq!(ROUTES.len(), COUNT, "ROUTES.len() must equal generated COUNT");
}
