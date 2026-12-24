//! # LibraryMountain::Test::RouteGenerated::Generated::Generated_Profile_Rows_Match_Mountain_PROFILES: Generated_Profile_Rows_Match_Mountain_PROFILES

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

	for Row in ROUTES.iter().filter(|Row| Row.Kind == "Profile") {
		Seen += 1;

		let Profile = Row.ID.strip_prefix("Profile/").unwrap_or(Row.ID);

		let Generated = Struct_Of(Row, &Row.Route)
			.unwrap_or_else(|Error| panic!("{Error}"));

		assert_eq!(
			Resolution::Validate::Fn(&Generated),
			Ok(()),
			"generated profile {} must validate",
			Row.ID
		);

		let Mountain = Lookup::Profile_Route::Fn(Profile).unwrap_or_else(|| {
			panic!("profile {} must be preserved in Mountain PROFILES", Profile)
		});

		assert_eq!(
			Mountain.Route, Row.Route,
			"profile {} must map to preset {}",
			Profile, Row.Route
		);

		assert!(
			Same_Dims(&Mountain, &Generated),
			"profile {} dims drifted: Mountain={:?} generated={:?}",
			Profile,
			Mountain,
			Generated
		);
	}

	assert_eq!(
		Seen,
		ROUTES.iter().filter(|Row| Row.Kind == "Profile").count(),
		"profile count"
	);

	assert_eq!(Seen, 39, "generated table must contain the 39 profile rows");
}
