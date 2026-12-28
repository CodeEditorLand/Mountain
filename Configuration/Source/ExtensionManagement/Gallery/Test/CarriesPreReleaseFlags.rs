//! # LibraryMountain::ExtensionManagement::Gallery::Test::CarriesPreReleaseFlags: CarriesPreReleaseFlags

/// Open VSX's `preRelease` flag is independent of the version string; the
/// gallery shape and version row must carry it for rust-analyzer's 0.4.x
/// versions (which have no semver `-pre` suffix).
#[test]
fn carries_pre_release_flags() {

	let Entry = serde_json::json!({
		"averageRating": 4.5,
		"downloadCount": 1,
		"engines": { "vscode": "^1.144.0" },
		"preRelease": true
	});

	let Versions = vec![Version_Row::Fn(
		"0.4.3168",

		"win32-x64",

		true,

		"https://example.invalid/rust-analyzer.vsix",

		"^1.144.0",

		"",

		&[],
	)];

	let Shape =
		Extension_Shape::Fn("rust-lang", "rust-analyzer", &Entry, Versions);

	assert_eq!(Shape["preRelease"], serde_json::json!(true));

	assert_eq!(Shape["hasPreReleaseVersion"], serde_json::json!(true));

	assert_eq!(Shape["hasReleaseVersion"], serde_json::json!(true));

	assert_eq!(
		Shape["versions"][0]["isPreReleaseVersion"],

		serde_json::json!(true)
	);

	assert_eq!(
		Shape["versions"][0]["targetPlatform"],

		serde_json::json!("win32-x64")
	);

	let Stable = serde_json::json!({
		"engines": { "vscode": "^1.93.0" },
		"preRelease": false
	});

	let Stable_Versions = vec![Version_Row::Fn(
		"0.3.3162",

		"win32-x64",

		false,

		"https://example.invalid/rust-analyzer-stable.vsix",

		"^1.93.0",

		"",

		&[],
	)];

	let Stable_Shape = Extension_Shape::Fn(
		"rust-lang",

		"rust-analyzer",

		&Stable,

		Stable_Versions,
	);

	assert_eq!(Stable_Shape["preRelease"], serde_json::json!(false));

	assert_eq!(Stable_Shape["hasPreReleaseVersion"], serde_json::json!(false));

	assert_eq!(Stable_Shape["hasReleaseVersion"], serde_json::json!(true));
}

use crate::ExtensionManagement::Gallery::Version::{
	Row::Version_Row,
	Shape::Extension_Shape,
};
