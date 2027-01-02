//! # LibraryMountain::Test::Route::Presets::Every_Overlay_Is_Preserved: Every_Overlay_Is_Preserved

#[test]
fn Fn() {
	for Row in Common::Domain::Route::Overlays::Const {
		match Row.Preset {
			Some(PresetName) => {
				let Route = Lookup::Overlay_Route::Fn(Row.Name)
					.unwrap_or_else(|| panic!("overlay {} must map", Row.Name));

				assert_eq!(Route.Route, PresetName);

				assert_eq!(Resolution::Validate::Fn(&Route), Ok(()));
			},

			None => {
				assert!(
					Lookup::Overlay_Route::Fn(Row.Name).is_none(),
					"tier-only overlay {} must leave the route unchanged",
					Row.Name
				);
			},
		}
	}

	for Existing in [
		"Bundled",
		"Diagnostics",
		"Extensions",
		"Full",
		"Node",
		"NodeFirst",
		"PostHog",
		"Production",
 		"Production.Bundled",
 		"Production.Diagnostics",
 		"Production.Extensions",
		"Production.Node",
		"Production.Shim",
 		"Production.Telemetry",
 		"Reactor",
		"RustOnly",
		"Shim",
		"Telemetry",
	] {
		assert!(
			Common::Domain::Route::Overlays::Const
				.iter()
				.any(|Row| Row.Name == Existing),
			"overlay {Existing} must be preserved"
		);
	}

	assert!(Lookup::Overlay_Route::Fn("NoSuchOverlay").is_none());
}

use LibraryMountain::Route::{
	self,
	Dimension::{ExtensionHost, Shell, Transport, Workbench},
	Lookup::{self, Overlay_Route, Preset, Profile_Route},
	Resolution::{self, From_Pairs, Validate},
	URL::{self, Initial_URL, Initial_URL_With_Dev},
};

use crate::Support::Find::Fn as Find;
