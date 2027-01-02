//! # LibraryMountain::Route::Lookup::Preset: named preset lookup

/// Looks up a named preset.
pub fn Fn(Name: &str) -> Option<RouteRecordRow> {
	Presets::Const
		.iter()
 		.find(|Row| Row.Name == Name)
 		.map(|Row| {
 			let Compile = Row.Compile.join(",");

 			super::Build::Fn(
 				Row.Name,
 				Row.Shell,
 				Row.Workbench,
 				Row.ExtensionHost,
 				Row.Transport,
 				&Compile,
 			)
 		})
}

use Common::Domain::Route::Presets;

use crate::Route::Record::RouteRecordRow;
