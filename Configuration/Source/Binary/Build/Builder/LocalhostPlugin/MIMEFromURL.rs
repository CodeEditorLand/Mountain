//! # LibraryMountain::Binary::Build::Builder::LocalhostPlugin::MIMEFromURL: asset MIME lookup
//!
//! ## Contract
//!
//! - `Fn(&str) -> Option<&'static str>`: resolves the correct `Content-Type`
//!   for a request URL by its file extension; `None` for unknown extensions.
//!
//! ## Limits
//!
//! - Static extension table only; unknown extensions fall back to the plugin's
//!   own MIME fallback.

/// Resolve the correct `Content-Type` for a request URL by its file extension.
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
/// fallback still applies (images, WASM, etc.).
pub(super) fn Fn(URL:&str) -> Option<&'static str> {

	// Strip query string / fragment before extension match.
	let Path = URL.split(['?', '#']).next().unwrap_or(URL);

	let Extension = Path.rsplit('.').next()?.to_ascii_lowercase();

	match Extension.as_str() {
		"js" | "mjs" | "cjs" => Some("application/javascript; charset=utf-8"),

		"css" => Some("text/css; charset=utf-8"),

		"json" | "map" => Some("application/json; charset=utf-8"),

		"html" | "htm" => Some("text/html; charset=utf-8"),

		"svg" => Some("image/svg+xml"),

		"wasm" => Some("application/wasm"),

		"txt" => Some("text/plain; charset=utf-8"),

		"ttf" => Some("font/ttf"),

		"otf" => Some("font/otf"),

		"woff" => Some("font/woff"),

		"woff2" => Some("font/woff2"),

		"eot" => Some("application/vnd.ms-fontobject"),

		_ => None,
	}
}
