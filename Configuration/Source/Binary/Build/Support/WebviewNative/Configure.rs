//! # LibraryMountain::Binary::Build::Support::WebviewNative::Configure: builder-level native shell settings
//!
//! ## Contract
//!
//! - `Fn(<WebviewWindowBuilder>) -> <WebviewWindowBuilder>`: disables browser
//!   accelerator keys (Windows WebView2 `AreBrowserAcceleratorKeysEnabled`) and
//!   native zoom hotkeys (`IsZoomControlEnabled` / `IsPinchZoomEnabled`),
//!   disables WebView2's browser form-fill (`general_autofill_enabled(false)`
//!   -> `ICoreWebView2Settings4::SetIsGeneralAutofillEnabled(false)`; password
//!   autosave is disabled separately by the vendored Wry) and sets DevTools to
//!   `DevTools_Allowed::Fn()`. Pure builder chaining; no I/O.
//!
//! ## Limits
//!
//! - `browser_accelerator_keys` and `general_autofill_enabled` are honoured
//!   only by Wry on Windows; macOS and Linux ignore them.

use tauri::{Manager, Runtime, WebviewWindowBuilder};

use super::DevTools_Allowed;

/// Returns the builder with native browser accelerators and zoom hotkeys off.
pub fn Fn<'a, R: Runtime, M: Manager<R>>(
	Builder: WebviewWindowBuilder<'a, R, M>,
) -> WebviewWindowBuilder<'a, R, M> {
	Builder
		.browser_accelerator_keys(false)
		.zoom_hotkeys_enabled(false)
		.general_autofill_enabled(false)
		.devtools(DevTools_Allowed::Fn())
}
