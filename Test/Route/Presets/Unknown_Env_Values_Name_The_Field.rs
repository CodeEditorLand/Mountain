//! # LibraryMountain::Test::Route::Presets::Unknown_Env_Values_Name_The_Field: Unknown_Env_Values_Name_The_Field

#[test]
fn Fn() {

	let Cases:[(&str, &[(&str, &str)], &str); 5] = [
		(
			"unknown route",

			&[("LandRoute", "Moon")],

			"Invalid_Route: LandRoute=Moon:",
		),

		(
			"unknown profile",

			&[("LandProfile", "nope")],

			"Invalid_Route: LandProfile=nope:",
		),

		(
			"unknown shell",

			&[("LandShell", "Qt")],

			"Invalid_Route: LandShell=Qt:",
		),

		(
			"unknown workbench",

			&[("LandWorkbench", "Magma")],

			"Invalid_Route: LandWorkbench=Magma:",
		),

		(
			"unknown transport",

			&[("LandTransport", "Carrier_Pigeon")],

			"Invalid_Route: LandTransport=Carrier_Pigeon:",
		),
	];

	for (Label, Pairs, Expected) in Cases {
		let Refusal = Resolution::From_Pairs::Fn(Pairs).expect_err(Label);

		assert!(
			Refusal.starts_with(Expected),

			"{Label}: expected `{Expected}`, got `{Refusal}`"
		);
	}
}

use LibraryMountain::Route::{
	self,
	Dimension::{ExtensionHost, Shell, Transport, Workbench},
	Lookup::{self, Overlay_Route, Preset, Profile_Route},
	Resolution::{self, From_Pairs, Validate},
	URL::{self, Initial_URL, Initial_URL_With_Dev},
};

use crate::Support::Find::Fn as Find;
