//! # LibraryMountain::Test::WebviewNative::Contract::Builder_Disables_Browser_Accelerators: builder-level native shell gate
//!
//! ## Contract
//!
//! - Reads `WebviewNative/Configure.rs`, `DevTools_Allowed.rs` and
//!   `WindowBuild.rs` and asserts the window builder disables WebView2 browser
//!   accelerator keys and native zoom hotkeys, gates DevTools through
//!   `DevTools_Allowed::Fn()`, and the main window uses
//!   `WebviewNative::Configure::Fn`.
//! - `MUST` fail when the builder re-enables browser accelerator keys/zoom
//!   hotkeys or bypasses the DevTools gate (mechanism: `assert!`).

#[test]
fn Fn() {

	let Root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

	let Source = Root.join("Configuration/Source");

	let Configure = std::fs::read_to_string(
		Source.join("Binary/Build/Support/WebviewNative/Configure.rs"),
	)
	.expect("read Configure.rs");

	let Configure = Code_Only(&Configure);

	assert!(
		Configure.contains(".browser_accelerator_keys(false)"),

		"Configure must disable WebView2 browser accelerator keys"
	);

	assert!(
		Configure.contains(".zoom_hotkeys_enabled(false)"),

		"Configure must disable native zoom hotkeys"
	);

	assert!(
		Configure.contains(".devtools(DevTools_Allowed::Fn())"),

		"Configure must gate DevTools through DevTools_Allowed::Fn()"
	);

	let Gate = std::fs::read_to_string(
		Source.join("Binary/Build/Support/WebviewNative/DevTools_Allowed.rs"),
	)
	.expect("read DevTools_Allowed.rs");

	let Gate = Code_Only(&Gate);

	assert!(
		Gate.contains("cfg!(debug_assertions)"),

		"DevTools gate must keep debug builds enabled"
	);

	assert!(
		Gate.contains("Variable_Inspect::Const"),

		"DevTools gate must read Inspect"
	);

	assert!(
		Gate.contains("\"0\""),

		"DevTools gate must treat Inspect=0 as disabled"
	);

	let WindowBuild = std::fs::read_to_string(
		Source.join("Binary/Build/Builder/WindowBuild/WindowBuild.rs"),
	)
	.expect("read WindowBuild.rs");

	let WindowBuild = Code_Only(&WindowBuild);

	assert!(
		WindowBuild.contains("WebviewNative::Configure::Fn(WindowBuilder)"),

		"main window builder must apply WebviewNative::Configure::Fn"
	);

	assert!(
		!WindowBuild.contains(".zoom_hotkeys_enabled(true)"),

		"main window must not re-enable native zoom hotkeys"
	);

	assert!(
		!WindowBuild.contains(".devtools(true)"),

		"main window must not bypass the DevTools gate"
	);
}

use crate::Support::Code_Only;
