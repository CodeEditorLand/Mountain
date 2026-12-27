//! # LibraryMountain::Binary::Build::Support::WebviewNative: native WebView shell policy
//!
//! ## Contract
//!
//! - `Configure::Fn(<WebviewWindowBuilder>) -> <WebviewWindowBuilder>`: turns
//!   every Tauri-created window into an application shell instead of a browser:
//!   disables browser accelerator keys (`browser_accelerator_keys(false)` ->
//!   WebView2 `ICoreWebView2Settings3::AreBrowserAcceleratorKeysEnabled`),
//!   native zoom hotkeys (`zoom_hotkeys_enabled(false)` ->
//!   `IsZoomControlEnabled`/`IsPinchZoomEnabled`), disables WebView2's browser
//!   form-fill (`general_autofill_enabled(false)` ->
//!   `SetIsGeneralAutofillEnabled(false)`; the vendored Wry also turns password
//!   autosave off), and gates DevTools (`devtools(<DevTools_Allowed>)` ->
//!   `AreDevToolsEnabled`).
//! - `Harden::Fn(<WebviewWindow>)`: on Windows reaches the live WebView2
//!   controller through `with_webview` and applies the settings Tauri's builder
//!   does not expose: `SetAreDefaultContextMenusEnabled(false)`,
//!   `SetIsStatusBarEnabled(false)`, `SetIsZoomControlEnabled(false)` and
//!   `SetAreDevToolsEnabled(<DevTools_Allowed>)`; on other platforms it is a
//!   no-op. Failures are logged, never fatal.
//! - `DevTools_Allowed::Fn() -> bool`: `true` in debug builds (preserves CDP
//!   and the `Inspect=1` auto-open path) or when `Inspect` is truthy; release
//!   builds without `Inspect` disable `AreDevToolsEnabled`. Land does not
//!   enable Tauri's `devtools` Cargo feature: debug builds get Tauri's
//!   `open_devtools()` through `debug_assertions`, and release builds open the
//!   WebView2 inspector directly on the native controller through `Open::Fn`
//!   (see `WebviewNative/Open.rs`).
//! - `MUST` be applied to every `WebviewWindowBuilder::new` site so native
//!   Print/Reload/Find/View Source/Inspect commands never intercept VS Code
//!   workbench shortcuts or replace its DOM context menus.
//!
//! ## Limits
//!
//! - Windows/WebView2 owns the accelerator, context-menu, status-bar, zoom and
//!   DevTools settings; on macOS/Linux only the builder-level knobs
//!   (`browser_accelerator_keys` is Windows-only in Wry, `zoom_hotkeys_enabled`
//!   and `devtools` are cross-platform) apply. Linux WebKitGTK default context
//!   menus are not disabled here.
//! - `Harden` runs asynchronously on the main thread (`with_webview` queues the
//!   closure); failures to reach the controller are logged and leave Wry's
//!   creation-time settings in place.
//! - VS Code owns zoom through `window:setZoom` -> `SetZoomFactor`, which is
//!   independent of `IsZoomControlEnabled`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Applies the builder-level native-shell settings to a Tauri window builder.
pub mod Configure;

/// Disables the remaining WebView2 native browser surfaces after build.
pub mod Harden;

/// Whether DevTools may be enabled for the webview.
pub mod DevTools_Allowed;

/// Opens the webview inspector (Tauri in debug builds, native WebView2 on
/// release Windows) without requiring Tauri's `devtools` Cargo feature.
pub mod Open;
