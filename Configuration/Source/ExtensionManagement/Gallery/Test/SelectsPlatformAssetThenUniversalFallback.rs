//! # LibraryMountain::ExtensionManagement::Gallery::Test::SelectsPlatformAssetThenUniversalFallback: SelectsPlatformAssetThenUniversalFallback

/// The platform asset wins; `files.download` is used only when it is universal
/// or belongs to the requested platform; another platform's asset is refused.
#[test]
fn selects_platform_asset_then_universal_fallback() {

	let Generic = serde_json::json!({
		"downloads": {
			"win32-x64": "https://open-vsx.org/api/rust-lang/rust-analyzer/win32-x64/0.4.3053/file/rust-lang.rust-analyzer-0.4.3053@win32-x64.vsix"
		},
		"files": {
			"download": "https://open-vsx.org/api/rust-lang/rust-analyzer/0.4.3053/file/rust-lang.rust-analyzer-0.4.3053.vsix"
		},
		"targetPlatform": "universal"
	});

	let (Url, Platform) = Select_Download::Fn(&Generic, "win32-x64").unwrap();

	assert!(Url.ends_with("@win32-x64.vsix"), "{Url}");

	assert_eq!(Platform, "win32-x64");

	// A universal request must use the universal asset even when the body
	// advertises platform builds.
	let (Url, Platform) = Select_Download::Fn(&Generic, "universal").unwrap();

	assert!(Url.ends_with("/rust-lang.rust-analyzer-0.4.3053.vsix"), "{Url}");

	assert_eq!(Platform, "universal");

	// A universal-only body still serves a host-platform request through its
	// universal `files.download`.
	let Universal_Only = serde_json::json!({
		"files": {
			"download": "https://open-vsx.org/api/esbenp/prettier-vscode/12.4.0/file/esbenp.prettier-vscode-12.4.0.vsix"
		},
		"targetPlatform": "universal"
	});

	let (_, Platform) =
		Select_Download::Fn(&Universal_Only, "win32-x64").unwrap();

	assert_eq!(Platform, "universal");

	// A platform-qualified body for another platform must never be returned
	// for the host request: that would install an alpine binary on Windows.
	let Other_Platform = serde_json::json!({
		"files": {
			"download": "https://example.invalid/alpine.vsix"
		},
		"targetPlatform": "alpine-x64"
	});

	assert!(Select_Download::Fn(&Other_Platform, "win32-x64").is_err());
}

use crate::ExtensionManagement::Gallery::Version::Shape::Select_Download;
