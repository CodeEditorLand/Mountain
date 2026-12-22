//! # LibraryMountain::Binary::Build::LocalhostPlugin: localhost asset plugin
//!
//! ## Contract
//!
//! - `LocalhostPlugin(<ServerPort>) -> TauriPlugin<R>`: builds the localhost
//!   plugin on `ServerPort` and registers an `on_request` hook that adds CORS
//!   headers and a `Content-Type` override for known asset extensions. The
//!   upstream plugin serves only Tauri's embedded asset map
//!   (`asset_resolver().get()`), so the active `Store::Host` row MUST embed
//!   `../Sky/Target` (`frontendDist` directory) for this plugin to resolve
//!   `index.html` and `Static/Application/*`; a URL `frontendDist` leaves the
//!   map empty (`asset not found: index.html`).
//! - `MUST` add `Access-Control-Allow-Origin: *`,
//!   `Access-Control-Allow-Methods: GET, POST, OPTIONS, HEAD` and
//!   `Access-Control-Allow-Headers: Content-Type, Authorization, Origin,
//!   Accept` to every request.
//! - Refuses unknown extensions by returning `None` from `MimeFromURL`, so the
//!   plugin's own MIME fallback applies (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not proxy OTLP (`/v1/traces` is not forwarded); the upstream
//!   `tauri-plugin-localhost` response/request types expose no status override
//!   or body access.
//! - Does not install extension-root or static-root allowlists: the upstream
//!   plugin exposes no setters.
//! - Does not authenticate requests; CORS allows all origins.

use tauri::plugin::TauriPlugin;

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
fn MimeFromURL(URL:&str) -> Option<&'static str> {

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

/// Creates and configures the localhost plugin with CORS headers and a
/// `Content-Type` override on every request.
///
/// # CORS Configuration
///
/// - Access-Control-Allow-Origin: * (allows all origins)
/// - Access-Control-Allow-Methods: GET, POST, OPTIONS, HEAD
/// - Access-Control-Allow-Headers: Content-Type, Authorization, Origin, Accept
pub fn LocalhostPlugin<R:tauri::Runtime>(ServerPort:u16) -> TauriPlugin<R> {

	let Builder = tauri_plugin_localhost::Builder::new(ServerPort);

	Builder
		.on_request(|Request, Response| {
			// CORS headers for Service Workers and frontend integration.
			Response.add_header("Access-Control-Allow-Origin", "*");

			Response.add_header(
				"Access-Control-Allow-Methods",

				"GET, POST, OPTIONS, HEAD",
			);

			Response.add_header(
				"Access-Control-Allow-Headers",

				"Content-Type, Authorization, Origin, Accept",
			);

			// The upstream tauri-plugin-localhost `Response` only exposes
			// `add_header` - no `set_handled` or `set_status` - and
			// `Request` exposes only `url()`, no `body()`. The OTLP proxy
			// and status override therefore stay disabled; to restore them,
			// patch the vendored plugin
			// (`Dependency/Tauri/Dependency/PluginsWorkSpace/plugins/localhost/
			// src/lib.rs`) with `Response::set_handled(bool)`,
			// `Response::set_status(u16)` and `Request::body() -> &[u8]`.

			// Pre-set the correct `Content-Type` for known asset extensions.
			// The upstream plugin sets `Content-Type` from `asset.mime_type`
			// before invoking the on_request callback, but the user-set
			// value via `add_header` overrides it (HashMap insert).
			match MimeFromURL(Request.url()) {
				Some(Mime) => {
					Response.add_header("Content-Type", Mime);
				},

				None => {},
			}
		})
		.build()
}
