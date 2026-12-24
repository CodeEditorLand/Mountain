//! # LibraryMountain::Test::RouteGenerated::Derived::Preset_Dimensions_Match_Generated_Route_Rows_Or_Finer_Workbench: Preset_Dimensions_Match_Generated_Route_Rows_Or_Finer_Workbench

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
	let mut Matched = 0usize;

	let mut Finer = 0usize;

	for Preset_Row in Route::Table::Presets::Const {
		let Mountain = Lookup::Preset::Fn(Preset_Row.0).expect("preset exists");

		let Present = ROUTES.iter().any(|Row| {
			Row.Shell == Shell::As_Str::Fn(Mountain.Shell)
				&& Row.Workbench == Workbench::As_Str::Fn(Mountain.Workbench)
				&& Row.ExtensionHost
					== ExtensionHost::As_Str::Fn(Mountain.ExtensionHost)
				&& Row.Transport == Transport::As_Str::Fn(Mountain.Transport)
				&& Row.Compile == Mountain.Compile.join(",")
		});

		assert!(
			Present,
			"preset {} ({:?}/{:?}/{:?}/{:?}/{:?}) must match a generated ROUTES row",
			Preset_Row.0,
			Mountain.Shell,
			Mountain.Workbench,
			Mountain.ExtensionHost,
			Mountain.Transport,
			Mountain.Compile
		);

		let Combination =
			ROUTES.iter().filter(|Row| Row.Kind == "Combination").any(|Row| {
				Row.Shell == Shell::As_Str::Fn(Mountain.Shell)
					&& Row.Workbench == Workbench::As_Str::Fn(Mountain.Workbench)
					&& Row.ExtensionHost
						== ExtensionHost::As_Str::Fn(Mountain.ExtensionHost)
					&& Row.Transport == Transport::As_Str::Fn(Mountain.Transport)
					&& Row.Compile == Mountain.Compile.join(",")
			});

		if matches!(
			Mountain.Workbench,
			Workbench::Enum::Enum::Embedded | Workbench::Enum::Enum::RemoteWeb
		) {
			// Water's Combination grid covers the core Workbench values only;
			// Embedded and RemoteWeb appear in generated Profile rows instead.
			Finer += 1;

			continue;
		}

		assert!(
			Combination,
			"preset {} ({:?}/{:?}/{:?}/{:?}/{:?}) must match a generated Combination row",
			Preset_Row.0,
			Mountain.Shell,
			Mountain.Workbench,
			Mountain.ExtensionHost,
			Mountain.Transport,
			Mountain.Compile
		);

		Matched += 1;
	}

	assert_eq!(
		Finer, 3,
		"Embedded/Minimal/Remote are the finer-workbench presets"
	);

	assert_eq!(Matched, 20, "20 presets match generated ROUTES rows");
}
