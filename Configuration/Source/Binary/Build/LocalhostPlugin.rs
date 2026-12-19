//! # Mountain::Binary::Build::LocalhostPlugin: localhost asset plugin
//!
//! ## Contract
//!
//! - `LocalhostPlugin(<ServerPort>) -> TauriPlugin<R>`: builds the localhost
//!   plugin on `ServerPort` and registers an `on_request` hook that adds CORS
//!   headers and a `Content-Type` override for known asset extensions.
//! - `MUST` add `Access-Control-Allow-Origin: *`,
//!   `Access-Control-Allow-Methods: GET, POST, OPTIONS, HEAD` and
//!   `Access-Control-Allow-Headers: Content-Type, Authorization, Origin,
//!   Accept` to every request.
//! - Refuses unknown extensions by returning `None` from `MimeFromURL`, so the
//!   plugin's own MIME fallback applies (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not proxy OTLP: `ProxyToOTLP` and `OTLPHost` are unused, and
//!   `/v1/traces` is not forwarded.
//! - Does not install extension-root or static-root allowlists: the upstream
//!   plugin exposes no setters, so the computed root paths are unused.
//! - Does not authenticate requests; CORS allows all origins.

use std::{
	io::{Read, Write},
	net::TcpStream,
	time::Duration,
};

use tauri::plugin::TauriPlugin;

/// OTLP collector host:port that `ProxyToOTLP` would target.
///
/// Currently unused: the OTLP proxy path requires `Response::set_handled`,
/// `Response::set_status` and `Request::body()` from a patched fork of
/// `tauri-plugin-localhost`. After resetting the vendored copy to upstream
/// (`Dependency/Tauri/Dependency/PluginsWorkSpace/plugins/localhost`), those
/// methods are gone.
const OTLPHost:&str = "127.0.0.1:4318";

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

/// Forward a JSON body to the OTLP collector via raw HTTP/1.1 POST.
/// Returns true if the collector accepted (2xx), false otherwise.
///
/// See `OTLPHost` for why this is currently unused.
fn ProxyToOTLP(Body:&[u8]) -> bool {
	let Ok(Addr) = OTLPHost.parse::<std::net::SocketAddr>() else {
		return false;
	};

	let Ok(mut Stream) =
		TcpStream::connect_timeout(&Addr, Duration::from_millis(500))
	else {
		return false;
	};

	let _ = Stream.set_write_timeout(Some(Duration::from_millis(500)));

	let _ = Stream.set_read_timeout(Some(Duration::from_millis(500)));

	let Request = format!(
		"POST /v1/traces HTTP/1.1\r\nHost: {}\r\nContent-Type: \
		 application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
		OTLPHost,
		Body.len(),
	);

	if Stream.write_all(Request.as_bytes()).is_err() {
		return false;
	}

	if Stream.write_all(Body).is_err() {
		return false;
	}

	let mut ResponseBuffer = [0u8; 32];

	let _ = Stream.read(&mut ResponseBuffer);

	// Check for "HTTP/1.1 2" - any 2xx status
	ResponseBuffer.starts_with(b"HTTP/1.1 2")
		|| ResponseBuffer.starts_with(b"HTTP/1.0 2")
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
	// Resolve the user's home directory once at startup for the extension
	// roots below. These paths are currently unused: the upstream
	// `tauri-plugin-localhost` exposes no extension-root allowlist setter.
	let HomeDirectory = std::env::var_os("HOME")
		.or_else(|| std::env::var_os("USERPROFILE"))
		.map(std::path::PathBuf::from);

	let LandExtensionsRoot =
		HomeDirectory.as_ref().map(|Home| Home.join(".land/extensions"));

	let VSCodeExtensionsRoot =
		HomeDirectory.as_ref().map(|Home| Home.join(".vscode/extensions"));

	// Bundle-resident built-in extension roots, probed under the bundle's
	// `Contents/Resources` and `Contents/Resources/app` layouts. Computed
	// but unused while the upstream plugin has no allowlist setter.
	let ExeParent = std::env::current_exe()
		.ok()
		.and_then(|Exe| Exe.parent().map(|P| P.to_path_buf()));

	// Extensions live under Static/Application/extensions/ in both the
	// bundle and the monorepo; the legacy flat path remains as a fallback.
	// Computed but unused while the upstream plugin has no allowlist setter.
	let BundleExtensionsRoot = ExeParent.as_ref().and_then(|Parent| {
		// New canonical location under Static/Application/
		let Candidate =
			Parent.join("../Resources/Static/Application/extensions");

		if Candidate.exists() {
			return Candidate.canonicalize().ok().or(Some(Candidate));
		}

		// Legacy flat location - kept for backward compat during transition
		let Legacy = Parent.join("../Resources/extensions");

		Legacy.canonicalize().ok().or(Some(Legacy))
	});

	let BundleExtensionsAppRoot = ExeParent.as_ref().and_then(|Parent| {
		let Candidate = Parent.join("../Resources/app/extensions");

		Candidate.canonicalize().ok().or(Some(Candidate))
	});

	let RepoExtensionsRoot = ExeParent.as_ref().and_then(|Parent| {
		let Candidate =
			Parent.join("../../../Sky/Target/Static/Application/extensions");

		Candidate.canonicalize().ok().or(Some(Candidate))
	});

	// Static root candidate for the production bundle (`../Resources`) and
	// the monorepo (`../../../Sky/Target`). Computed but unused: the
	// upstream builder exposes no `static_root` setter.
	let StaticRoot = ExeParent.as_ref().and_then(|Parent| {
		// Production bundle: MacOS/<bin> → ../Resources/
		let Bundle = Parent.join("../Resources");

		if Bundle.exists() {
			return Bundle.canonicalize().ok().or(Some(Bundle));
		}

		// Monorepo dev: Target/<profile>/<bin> → ../../../Sky/Target/
		let Repository = Parent.join("../../../Sky/Target");

		if Repository.exists() {
			return Repository.canonicalize().ok().or(Some(Repository));
		}

		None
	});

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

			let URL = Request.url();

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
			match MimeFromURL(URL) {
				Some(Mime) => {
					Response.add_header("Content-Type", Mime);
				},

				None => {},
			}
		})
		.build()
}
