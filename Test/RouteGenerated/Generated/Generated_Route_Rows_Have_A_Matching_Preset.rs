//! # LibraryMountain::Test::RouteGenerated::Generated::Generated_Route_Rows_Have_A_Matching_Preset: Generated_Route_Rows_Have_A_Matching_Preset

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

	for Row in ROUTES.iter().filter(|Row| Row.Kind == "Route") {
		Seen += 1;

		let Generated =
			Struct_Of(Row, Row.Route).unwrap_or_else(|Error| panic!("{Error}"));

		assert_eq!(
			Resolution::Validate::Fn(&Generated),
			Ok(()),
			"generated route {} must validate",
			Row.ID
		);

		assert!(
			Common::Domain::Route::Presets::Const.iter().any(|Preset_Row| {
				Lookup::Preset::Fn(Preset_Row.0)
					.is_some_and(|Mountain| Same_Dims(&Mountain, &Generated))
			}),
			"generated route {} ({:?}/{:?}/{:?}/{:?}/{:?}) must match a Mountain preset",
			Row.ID,
			Generated.Shell,
			Generated.Workbench,
			Generated.ExtensionHost,
			Generated.Transport,
			Generated.Compile
		);
	}

	assert!(Seen > 0, "generated table must contain Route rows");
}
