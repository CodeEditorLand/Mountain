//! # LibraryMountain::Route::Lookup::Preset: named preset lookup

/// Looks up a named preset.
pub fn Fn(Name: &str) -> Option<RouteRecordRow> {
	Presets::Const
		.iter()
		.find(|Row| Row.0 == Name)
		.map(|Row| super::Build::Fn(Row.0, Row.1, Row.2, Row.3, Row.4, Row.5))
}

use Common::Domain::Route::Presets;

use crate::Route::Record::RouteRecordRow;
