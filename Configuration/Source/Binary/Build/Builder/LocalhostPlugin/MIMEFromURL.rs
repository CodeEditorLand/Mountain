//! # LibraryMountain::Binary::Build::Builder::LocalhostPlugin::MIMEFromURL: asset MIME lookup
//!
//! ## Contract
//!
//! - `Fn(&str) -> Option<&'static str>`: resolves the `Content-Type` for a
//!   request URL by the final path segment's extension through
//!   `Hosted::MIME::FromURL`; `None` for unknown extensions.
//! - The extension table is `Hosted::MIME`; this plugin owns only the decision
//!   to leave unknown assets to the upstream plugin's MIME fallback.
//!
//! ## Limits
//!
//! - Static shared table only; query and fragment are ignored before matching.
//! - Unknown extensions return `None` so the plugin's own fallback still
//!   applies.

/// Resolve the `Content-Type` for a request URL by its file extension.
///
/// The localhost plugin's asset resolver sometimes reports `text/html` for
/// disk-served `.js` / `.css` assets, which breaks module loading in the
/// webview (the browser refuses JS with `'text/html' is not a valid JavaScript
/// MIME type'`). By pre-setting `Content-Type` in `on_request`, this guarantees
/// the right MIME for the extensions the workbench loads; the upstream
/// plugin's header map lets this later `add_header` override its
/// `asset.mime_type` fallback.
///
/// Fonts are listed explicitly. WKWebView is strict about font MIME types -
/// when the asset resolver falls back to `application/octet-stream` for a
/// `.ttf` (which `infer` does on some macOS versions because TrueType has
/// no magic header), the browser silently refuses to use the font and the
/// workbench renders icons as blank squares with no console error. The
/// codicon font is the visible symptom; KaTeX and Seti fonts under
/// `/Static/Application/extensions/...` follow the same path.
///
/// Returns `None` for unknown extensions so the plugin's `asset.mime_type`
/// fallback still applies.
pub(super) fn Fn(URL:&str) -> Option<&'static str> {

	Hosted::MIME::FromURL::Fn(URL)
}
