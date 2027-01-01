//! # LibraryMountain::Binary::Build::Builder::LocalhostPlugin::LocalhostPlugin: localhost asset plugin builder
//!
//! ## Contract
//!
//! - `Fn(<ServerPort>) -> TauriPlugin<R>`: builds the localhost plugin on
//!   `ServerPort` and registers an `on_request` hook that adds CORS headers and
//!   a `Content-Type` override for known asset extensions.
//! - `MUST` add `Access-Control-Allow-Origin: *`,
//!   `Access-Control-Allow-Methods: GET, POST, OPTIONS, HEAD` and
//!   `Access-Control-Allow-Headers: Content-Type, Authorization, Origin,
//!   Accept` to every request.
//! - Refuses unknown extensions by returning `None` from `MIMEFromURL::Fn`, so
//!   the plugin's own MIME fallback applies (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not proxy OTLP (`/v1/traces` is not forwarded); the upstream
//!   `tauri-plugin-localhost` response/request types expose no status override
//!   or body access.
//! - Does not install extension-root or static-root allowlists: the upstream
//!   plugin exposes no setters.
//! - Does not authenticate requests; CORS allows all origins.

/// Creates and configures the localhost plugin with CORS headers and a
/// `Content-Type` override on every request.
///
/// # CORS Configuration
///
/// - Access-Control-Allow-Origin: * (allows all origins)
/// - Access-Control-Allow-Methods: GET, POST, OPTIONS, HEAD
/// - Access-Control-Allow-Headers: Content-Type, Authorization, Origin, Accept
pub fn Fn<R:tauri::Runtime>(ServerPort:u16) -> TauriPlugin<R> {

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
			// value via `add_header` overrides it (BBTreeMap insert).
			match MIMEFromURL::Fn(Request.url()) {
				Some(MIME) => {
					Response.add_header("Content-Type", MIME);
				},

				None => {},
			}
		})
		.build()
}

use tauri::plugin::TauriPlugin;

use super::MIMEFromURL;
