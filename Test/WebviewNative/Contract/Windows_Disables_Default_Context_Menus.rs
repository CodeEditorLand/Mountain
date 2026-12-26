//! # LibraryMountain::Test::WebviewNative::Contract::Windows_Disables_Default_Context_Menus: post-build WebView2 settings gate
//!
//! ## Contract
//!
//! - Reads `WebviewNative/Harden.rs` and `WindowBuild.rs` and asserts the
//!   Windows branch reaches the live WebView2 controller through
//!   `with_webview`, reads `CoreWebView2()?.Settings()?`, calls
//!   `SetAreDefaultContextMenusEnabled(false)`, `SetIsStatusBarEnabled(false)`,
//!   `SetIsZoomControlEnabled(false)` and `SetAreDevToolsEnabled(DevTools)`,
//!   has a non-Windows no-op branch, and the main window calls
//!   `WebviewNative::Harden::Fn(&Window)` after build.
//! - `MUST` fail when any of those native surfaces is left at WebView2's
//!   browser default or the main window skips the post-build step (mechanism:
//!   `assert!`).

#[test]
fn Fn() {

	let Root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

	let Source = Root.join("Configuration/Source");

	let Harden = std::fs::read_to_string(
		Source.join("Binary/Build/Support/WebviewNative/Harden.rs"),
	)
	.expect("read Harden.rs");

	let Harden = Code_Only(&Harden);

	assert!(
		Harden.contains("#[cfg(target_os = \"windows\")]"),

		"Harden must gate the WebView2 COM settings to Windows"
	);

	assert!(
		Harden.contains("#[cfg(not(target_os = \"windows\"))]"),

		"Harden must keep a non-Windows no-op branch"
	);

	assert!(
		Harden.contains("Webview.controller().CoreWebView2()?.Settings()?"),

		"Harden must read ICoreWebView2Settings from the live controller"
	);

	for Call in [
		"SetAreDefaultContextMenusEnabled(false)",

		"SetIsStatusBarEnabled(false)",

		"SetIsZoomControlEnabled(false)",

		"SetAreDevToolsEnabled(DevTools)",
	] {
		assert!(
			Harden.contains(Call),

			"Harden must call ICoreWebView2Settings::{Call}"
		);
	}

	let WindowBuild = std::fs::read_to_string(
		Source.join("Binary/Build/Builder/WindowBuild/WindowBuild.rs"),
	)
	.expect("read WindowBuild.rs");

	let WindowBuild = Code_Only(&WindowBuild);

	assert!(
		WindowBuild.contains("WebviewNative::Harden::Fn(&Window)"),

		"main window must call WebviewNative::Harden::Fn after build"
	);
}

use crate::Support::Code_Only;
