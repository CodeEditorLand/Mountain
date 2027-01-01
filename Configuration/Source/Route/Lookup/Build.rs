//! # LibraryMountain::Route::Lookup::Build: route record builder

/// Builds a route record from its parts.
pub(super) fn Fn(
	Name: &str,

	Shell_Text: &str,

	Workbench_Text: &str,

	ExtensionHost_Text: &str,

	Transport_Text: &str,

	Compile_Text: &str,
) -> RouteRecordRow {
	RouteRecordRow {
		Route: Name.to_string(),

		Shell: Shell::From_Str::Fn(Shell_Text).expect("preset shell"),

		Workbench: Workbench::From_Str::Fn(Workbench_Text)
			.expect("preset workbench"),

		ExtensionHost: ExtensionHost::From_Str::Fn(ExtensionHost_Text)
			.expect("preset extension host"),

		Transport: Transport::From_Str::Fn(Transport_Text)
			.expect("preset transport"),

		Compile: Compile_Text
			.split(',')
			.filter(|Item| !Item.is_empty())
			.map(str::to_string)
			.collect(),
	}
}

use crate::Route::{
	Dimension::{ExtensionHost, Shell, Transport, Workbench},
	Record::RouteRecordRow,
};
