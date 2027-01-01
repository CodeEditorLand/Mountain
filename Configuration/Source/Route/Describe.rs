//! # LibraryMountain::Route::Describe: one-line route description

/// One-line route description for boot logs.
pub fn Fn(Route:&RouteRecordRow) -> String {

	format!(
		"Route={} Shell={} Workbench={} ExtensionHost={} Transport={} Compile={}",

		Route.Route,

		Shell::As_Str::Fn(Route.Shell),

		Workbench::As_Str::Fn(Route.Workbench),

		ExtensionHost::As_Str::Fn(Route.ExtensionHost),

		Transport::As_Str::Fn(Route.Transport),

		Route.Compile.join(",")
	)
}

use crate::Route::{
	Dimension::{ExtensionHost, Shell, Transport, Workbench},
	Record::RouteRecordRow,
};
