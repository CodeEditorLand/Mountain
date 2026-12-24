//! # LibraryMountain::Test::RouteGenerated::Support::Derived_Overlays: shared test helper

/// Derives the overlay -> implied preset table from the generated
/// `Kind: "Overlay"` rows (the same source `Route::Lookup::Overlay_Route::Fn` consumes).
pub fn Fn() -> Vec<(&'static str, Option<&'static str>)> {
	ROUTES
		.iter()
		.filter(|Row| Row.Kind == "Overlay")
		.map(|Row| {
			(
				Row.ID.strip_prefix("Overlay/").unwrap_or(Row.ID),
				if Row.Route == "Unchanged" { None } else { Some(Row.Route) },
			)
		})
		.collect()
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
use crate::Support::Derived_Profiles::Fn as Derived_Profiles;
use crate::Support::Same_Dims::Fn as Same_Dims;
use crate::Support::Struct_Of::Fn as Struct_Of;
