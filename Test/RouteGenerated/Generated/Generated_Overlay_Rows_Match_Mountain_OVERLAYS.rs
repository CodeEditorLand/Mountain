//! # LibraryMountain::Test::RouteGenerated::Generated::Generated_Overlay_Rows_Match_Mountain_OVERLAYS: Generated_Overlay_Rows_Match_Mountain_OVERLAYS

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
	for Row in ROUTES.iter().filter(|Row| Row.Kind == "Overlay") {
		let Overlay = Row.ID.strip_prefix("Overlay/").unwrap_or(Row.ID);

		assert!(
			Common::Domain::Route::Overlays::Const.iter().any(|Known| Known.0 == Overlay),
			"overlay {} must be preserved in Mountain OVERLAYS",
			Overlay
		);

		if Row.Route == "Unchanged" {
			assert!(
				Lookup::Overlay_Route::Fn(Overlay).is_none(),
				"tier-only overlay {} must leave the route unchanged",
				Overlay
			);

			continue;
		}

		let Mountain = Lookup::Overlay_Route::Fn(Overlay).unwrap_or_else(|| {
			panic!("overlay {} must map to a preset", Overlay)
		});

		assert_eq!(
			Mountain.Route, Row.Route,
			"overlay {} must map to preset {}",
			Overlay, Row.Route
		);

		let Generated = Struct_Of(Row, &Row.Route)
			.unwrap_or_else(|Error| panic!("{Error}"));

		assert!(
			Same_Dims(&Mountain, &Generated),
			"overlay {} dims drifted: Mountain={:?} generated={:?}",
			Overlay,
			Mountain,
			Generated
		);
	}
}
