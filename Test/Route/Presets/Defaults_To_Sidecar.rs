//! # LibraryMountain::Test::Route::Presets::Defaults_To_Sidecar: Defaults_To_Sidecar

#[test]
fn Fn() {
	let Route = Resolution::From_Pairs::Fn(&[]).expect("default route");

	assert_eq!(Route.Route, "Sidecar");

	assert_eq!(Route.Shell, Shell::Enum::DimensionShell::Tauri);

	assert_eq!(Route.Workbench, Workbench::Enum::DimensionWorkbench::Static);

	assert_eq!(
		Route.ExtensionHost,
		ExtensionHost::Enum::DimensionExtensionHost::CocoonNode
	);

	assert_eq!(
		Route.Transport,
		Transport::Enum::DimensionTransportEnum::TauriIPC
	);

	assert_eq!(
		Route.Compile,
		vec!["Static".to_string(), "ExtensionHost".to_string()]
	);

	assert_eq!(Resolution::Validate::Fn(&Route), Ok(()));
}

use LibraryMountain::Route::{
	self,
	Dimension::{ExtensionHost, Shell, Transport, Workbench},
	Lookup::{self, Overlay_Route, Preset, Profile_Route},
	Resolution::{self, From_Pairs, Validate},
	URL::{self, Initial_URL, Initial_URL_With_Dev},
};

use crate::Support::Find::Fn as Find;
