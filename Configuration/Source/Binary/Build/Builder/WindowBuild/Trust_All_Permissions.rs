//! # LibraryMountain::Binary::Build::Builder::WindowBuild::Trust_All_Permissions: debug permission policy

/// Whether the main window should trust every WebView2 permission request.
///
/// Debug builds allow every permission by default so a local run never blocks
/// on a WebView2 prompt. `LandTrustAllPermissions=0` (or false/no/off) restores
/// the narrow policy, and a truthy value opts a release build into allowing
/// everything. The narrow policy still allows local fonts: the workbench
/// queries them at startup, and a random localhost port gives every run a new
/// origin.
pub(super) fn Fn() -> bool {

	match Hosted::Environment::Read::String("LandTrustAllPermissions") {
		Some(Value) => {
			!matches!(
				Value.trim().to_ascii_lowercase().as_str(),

				"0" | "false" | "no" | "off"
			)
		},

		None => cfg!(debug_assertions),
	}
}
