//! # LibraryMountain::Test::RouteGenerated::Support::Derived_Profiles: shared test helper

/// Derives the profile -> preset table from the generated `Kind: "Profile"`
/// rows (the same source `Route::Lookup::Profile_Route::Fn` consumes).
pub fn Fn() -> Vec<(&'static str, &'static str)> {
	ROUTES
		.iter()
		.filter(|Row| Row.Kind == "Profile")
		.map(|Row| {
			(Row.ID.strip_prefix("Profile/").unwrap_or(Row.ID), Row.Route)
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
use crate::Support::Derived_Overlays::Fn as Derived_Overlays;
use crate::Support::Same_Dims::Fn as Same_Dims;
use crate::Support::Struct_Of::Fn as Struct_Of;
