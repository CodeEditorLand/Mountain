//! # LibraryMountain::Test::WebviewNative: WebView native-command hardening gates
//!
//! ## Contract
//!
//! - `Builder_Disables_Browser_Accelerators`: the shared window-builder policy
//!   disables WebView2 browser accelerator keys and native zoom hotkeys, gates
//!   DevTools through `DevTools_Allowed::Fn()` (debug builds or `Inspect`), and
//!   the main window builder uses that policy.
//! - `Windows_Disables_Default_Context_Menus`: the post-build Windows policy
//!   calls `ICoreWebView2Settings::SetAreDefaultContextMenusEnabled(false)`,
//!   `SetIsStatusBarEnabled(false)`, `SetIsZoomControlEnabled(false)` and
//!   `SetAreDevToolsEnabled(DevTools)` through `WebviewWindow::with_webview`,
//!   and the main window calls it.
//! - `Every_Webview_Window_Uses_Native_Policy`: every
//!   `WebviewWindowBuilder::new` site in Mountain source applies both
//!   `WebviewNative::Configure::Fn` and `WebviewNative::Harden::Fn`.
//! - `Native_Menus_Have_No_Browser_Items`: Tauri's default macOS menu stays
//!   disabled, the custom macOS Edit menu keeps only clipboard roles (no
//!   Undo/Redo/Print/Reload/Find/View Source/Inspect), the tray menu only has
//!   Show/Hide/Quit, and no Tauri config declares a native `menu`.
//! - `MUST` fail when a builder re-enables browser accelerators or zoom
//!   hotkeys, bypasses the DevTools gate, skips the post-build Windows
//!   settings, adds a new window without the policy, or adds a browser-like
//!   native menu item (mechanism: `assert!`).
//!
//! ## Limits
//!
//! - Static source-text scan only: it does not create a webview, call COM, or
//!   inspect live WebView2 settings. Comments and doc strings are excluded from
//!   the assertions by `Support::Code_Only`.
//! - The positive menu assertions only cover Mountain's own menu files; a
//!   third-party plugin menu is out of scope.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut
)]

#[path = "WebviewNative/Support.rs"]
mod Support;

#[path = "WebviewNative/Contract.rs"]
mod Contract;
