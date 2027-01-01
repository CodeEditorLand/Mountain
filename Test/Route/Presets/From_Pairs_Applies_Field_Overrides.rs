//! # LibraryMountain::Test::Route::Presets::From_Pairs_Applies_Field_Overrides: From_Pairs_Applies_Field_Overrides

#[test]
fn Fn() {
	let Route = Resolution::From_Pairs::Fn(&[
		("LandRoute", "Sidecar"),
		("LandWorkbench", "Embedded"),
		("LandExtensionHost", "None"),
		("LandCompile", "Static"),
	])
	.expect("overrides");

	assert_eq!(Route.Route, "Sidecar");

	assert_eq!(Route.Workbench, Workbench::Enum::DimensionWorkbench::Embedded);

	assert_eq!(
		Route.ExtensionHost,
		ExtensionHost::Enum::DimensionExtensionHost::None
	);

	assert_eq!(Route.Compile, vec!["Static".to_string()]);

	assert_eq!(Resolution::Validate::Fn(&Route), Ok(()));

	let By_Profile =
		Resolution::From_Pairs::Fn(&[("LandProfile", "debug-server")])
			.expect("profile");

	assert_eq!(By_Profile.Route, "Server");

	assert_eq!(
		By_Profile.Workbench,
		Workbench::Enum::DimensionWorkbench::Server
	);

	assert_eq!(Resolution::Validate::Fn(&By_Profile), Ok(()));

	let By_Preset =
		Resolution::From_Pairs::Fn(&[("LandRoute", "IPC")]).expect("preset");

	assert_eq!(By_Preset.Route, "IPC");

	assert_eq!(
		By_Preset.Transport,
		Transport::Enum::DimensionTransportEnum::TauriChannel
	);

	assert_eq!(By_Preset.Compile, vec!["IPC".to_string()]);

	assert_eq!(Resolution::Validate::Fn(&By_Preset), Ok(()));
}

use LibraryMountain::Route::{
	self,
	Dimension::{ExtensionHost, Shell, Transport, Workbench},
	Lookup::{self, Overlay_Route, Preset, Profile_Route},
	Resolution::{self, From_Pairs, Validate},
	URL::{self, Initial_URL, Initial_URL_With_Dev},
};

use crate::Support::Find::Fn as Find;
