//! # LibraryMountain::Test::Route::Presets::Every_Overlay_Is_Preserved: Every_Overlay_Is_Preserved

#[test]
fn Fn() {

	for (Overlay, Implication) in Common::Domain::Route::Overlays::Const {
		match Implication {
			Some(PresetName) => {
				let Route = Lookup::Overlay_Route::Fn(Overlay)
					.unwrap_or_else(|| panic!("overlay {Overlay} must map"));

				assert_eq!(Route.Route, PresetName);

				assert_eq!(Resolution::Validate::Fn(&Route), Ok(()));
			},

			None => {
				assert!(
					Lookup::Overlay_Route::Fn(Overlay).is_none(),

					"tier-only overlay {Overlay} must leave the route unchanged"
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

		"Production.Node",

		"Production.Shim",

		"RustOnly",

		"Shim",

		"Telemetry",
	] {
		assert!(
			Common::Domain::Route::Overlays::Const.iter().any(|Row| Row.0 == Existing),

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
