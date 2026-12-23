//! # LibraryMountain::Binary::Build::Scheme: custom URI scheme handlers
//!
//! ## Contract
//!
//! - `ParseLandURI(<URI>) -> Result<(String, String), String>`: splits a
//!   `land://` URI into domain and path.
//! - `LandSchemeHandler(<Request>) -> Response`: routes `land://` requests to
//!   the registered local service through `LandSchemeHandler::Fn`.
//! - `VSCodeFileSchemeHandler(<AppHandle>, <Request>) -> Response`: resolves `vscode-file://`
//!   requests via `VSCodeFileSchemeHandlerInner::Fn`, catching panics as 500
//!   responses.
//! - `VSCodeWebviewSchemeHandler(<AppHandle>, <Request>) -> Response`: resolves
//!   `vscode-webview://` requests via `VSCodeWebviewSchemeHandlerInner::Fn`,
//!   catching panics as 500 responses.
//! - `MUST` declare the six handler children (`ForwardHTTPRequest`,
//!   `LandSchemeHandler`, `MIMEFromExtension`, `ParseHTTPResponse`,
//!   `VSCodeFileSchemeHandlerInner`, `VSCodeWebviewSchemeHandlerInner`).
//! - Refuses a `land://` URI without the scheme prefix in `ParseLandURI`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `InitServiceRegistry` and `RegisterLandService` do not report failure;
//!   they log and return when the registry lock is poisoned or unset.
//! - The static-asset cache keeps at most `MaxCacheEntries` responses, expires
//!   entries after `CacheTTL`, and evicts the oldest entry when full; a cache
//!   hit past its TTL is removed and refetched.
//! - `Scheme()` is a no-op placeholder.
//!
//! Cohesive mechanism: the global service `Registry`, static-asset `Cache`,
//! URI parser, response builders and scheme entry points share process-wide
//! state and are called by the handler children.

use std::{
	collections::HashMap,
	panic::{AssertUnwindSafe, catch_unwind},
	sync::RwLock,
	time::{Duration, Instant},
};

use tauri::http::{
	request::Request,
	response::{Builder, Response},
};

use super::ServiceRegistry::ServiceRegistry;
use crate::dev_log;

pub mod ForwardHTTPRequest;

pub mod LandSchemeHandler;

pub mod MIMEFromExtension;

pub mod ParseHTTPResponse;

pub mod VSCodeFileSchemeHandlerInner;

pub mod VSCodeWebviewSchemeHandlerInner;

// Global service registry (initialized in Tauri setup before requests).
static Registry:RwLock<Option<ServiceRegistry>> = RwLock::new(None);

/// Initialize the global service registry
///
/// This must be called once during application setup before any land://
/// requests.
pub fn InitServiceRegistry(registry:ServiceRegistry) {
	let Ok(mut registry_lock) = Registry.write() else {
		dev_log!("lifecycle", "error: [Scheme] service registry lock poisoned");

		return;
	};

	*registry_lock = Some(registry);
}

/// Returns a clone of the global service registry, or `None` when it is unset
/// or the lock is poisoned.
fn GetServiceRegistry() -> Option<ServiceRegistry> {
	Registry.read().ok()?.clone()
}

/// DNS port managed state structure
///
/// This struct holds the DNS server port number and is managed by Tauri
/// as application state, making it accessible to Tauri commands.
#[derive(Clone, Debug)]
pub struct DNSPort(pub u16);

/// Cache entry for static asset caching
#[derive(Clone)]
struct CacheEntry {
	/// Cached response bytes
	body:Vec<u8>,

	/// Content-Type header value
	content_type:String,

	/// Cache-Control header value
	cache_control:String,

	/// ETag for conditional requests
	etag:Option<String>,

	/// Last-Modified timestamp
	last_modified:Option<String>,

	/// When this entry was stored, used for TTL expiry and oldest-entry
	/// eviction.
	cached_at:Instant,
}

/// Simple in-memory cache for static assets
///
/// Uses a HashMap to store cached responses by URL path with a TTL and a
/// maximum entry count; entries older than `CacheTTL` are ignored and removed,
/// and the oldest entry is evicted when the cache is full.
static Cache:RwLock<Option<HashMap<String, CacheEntry>>> = RwLock::new(None);

/// Maximum number of static-asset responses kept in the cache.
const MaxCacheEntries:usize = 256;

/// How long a cached static-asset response stays valid.
const CacheTTL:Duration = Duration::from_secs(300);

/// Initialize the static asset cache
fn InitCache() {
	let Ok(mut cache) = Cache.write() else {
		return;
	};

	if cache.is_none() {
		*cache = Some(HashMap::new());
	}
}

/// Get a cached response if available
fn GetCached(path:&str) -> Option<CacheEntry> {
	let mut cache = Cache.write().ok()?;

	let entries = cache.as_mut()?;

	let expired = entries
		.get(path)
		.is_some_and(|entry| entry.cached_at.elapsed() > CacheTTL);

	if expired {
		entries.remove(path);

		return None;
	}

	entries.get(path).cloned()
}

/// Store a response in the cache
fn SetCached(path:&str, entry:CacheEntry) {
	let Ok(mut cache) = Cache.write() else {
		return;
	};

	match cache.as_mut() {
		Some(cache) => {
			if !cache.contains_key(path) && cache.len() >= MaxCacheEntries {
				cache.retain(|_, entry| entry.cached_at.elapsed() <= CacheTTL);

				if cache.len() >= MaxCacheEntries {
					if let Some(oldest) = cache
						.iter()
						.min_by_key(|(_, entry)| entry.cached_at)
						.map(|(key, _)| key.clone())
					{
						cache.remove(&oldest);
					}
				}
			}

			cache.insert(path.to_string(), entry);
		},

		None => {},
	}
}

/// Check if a path should be cached
///
/// Returns true for CSS, JS, images, fonts, and other static assets.
fn ShouldCache(path:&str) -> bool {
	let path_lower = path.to_lowercase();

	path_lower.ends_with(".css")
		|| path_lower.ends_with(".js")
		|| path_lower.ends_with(".png")
		|| path_lower.ends_with(".jpg")
		|| path_lower.ends_with(".jpeg")
		|| path_lower.ends_with(".gif")
		|| path_lower.ends_with(".svg")
		|| path_lower.ends_with(".woff")
		|| path_lower.ends_with(".woff2")
		|| path_lower.ends_with(".ttf")
		|| path_lower.ends_with(".eot")
		|| path_lower.ends_with(".ico")
}

/// Parse a land:// URI to extract domain and path
///
/// # Parameters
///
/// - `uri`: The land:// URI (e.g., "land://code.editor.land/path/to/resource")
///
/// # Returns
///
/// A tuple of (domain, path) where:
/// - domain: "code.editor.land"
/// - path: "/path/to/resource"
///
/// # Examples
///
/// ```rust
/// # use LibraryMountain::Binary::Build::Scheme::ParseLandURI;
/// let (domain, path) =
/// 	ParseLandURI("land://code.editor.land/api/status").unwrap();
/// assert_eq!(domain, "code.editor.land");
/// assert_eq!(path, "/api/status");
/// ```
///
/// # Errors
///
/// Returns `Err` when the URI lacks the `land://` prefix.
pub fn ParseLandURI(uri:&str) -> Result<(String, String), String> {
	// Remove the land:// prefix
	let without_scheme = uri
		.strip_prefix("land://")
		.ok_or_else(|| format!("Invalid land:// URI: {}", uri))?;

	// Split into domain and path
	let parts:Vec<&str> = without_scheme.splitn(2, '/').collect();

	let domain = parts
		.get(0)
		.ok_or_else(|| format!("No domain in URI: {}", uri))?
		.to_string();

	let path = if parts.len() > 1 {
		format!("/{}", parts[1])
	} else {
		"/".to_string()
	};

	dev_log!(
		"lifecycle",
		"[Scheme] Parsed URI: {} -> domain={}, path={}",
		uri,
		domain,
		path
	);

	Ok((domain, path))
}

/// Handles `land://` custom protocol requests by delegating to
/// `LandSchemeHandler::Fn`.
///
/// Returns the forwarded response with CORS headers, a cached response, a CORS
/// preflight response, or an error response (400, 404, 500 or 503).
pub fn LandSchemeHandler(request:&Request<Vec<u8>>) -> Response<Vec<u8>> {
	LandSchemeHandler::Fn(request)
}

/// Build an error response with CORS headers
fn BuildErrorResponse(status:u16, message:&str) -> Response<Vec<u8>> {
	let body = serde_json::json!({
		"error": message,
		"status": status
	});

	Builder::new()
		.status(status)
		.header("Content-Type", "application/json")
		.header("Access-Control-Allow-Origin", "land://code.editor.land")
		.body(M!(serde_json::to_vec(&body) |> Default))
		.unwrap_or_else(|_| {
			let mut Fallback = Response::new(Vec::new());

			*Fallback.status_mut() =
				tauri::http::StatusCode::INTERNAL_SERVER_ERROR;

			Fallback
		})
}

/// Build a CORS preflight response
fn BuildCORSPreflightResponse() -> Response<Vec<u8>> {
	Builder::new()
		.status(204)
		.header("Access-Control-Allow-Origin", "land://code.editor.land")
		.header(
			"Access-Control-Allow-Methods",
			"GET, POST, PUT, DELETE, PATCH, OPTIONS",
		)
		.header(
			"Access-Control-Allow-Headers",
			"Content-Type, Authorization, X-Requested-With",
		)
		.header("Access-Control-Max-Age", "86400")
		.body(Vec::new())
		.unwrap_or_else(|_| {
			let mut Fallback = Response::new(Vec::new());

			*Fallback.status_mut() = tauri::http::StatusCode::NO_CONTENT;

			Fallback
		})
}

/// Build a response from cached data
fn BuildCachedResponse(entry:CacheEntry) -> Response<Vec<u8>> {
	let mut builder = Builder::new()
		.status(200)
		.header("Content-Type", &entry.content_type)
		.header("Access-Control-Allow-Origin", "land://code.editor.land")
		.header("Cache-Control", &entry.cache_control);

	match &entry.etag {
		Some(etag) => {
			builder = builder.header("ETag", etag);
		},

		None => {},
	}

	match &entry.last_modified {
		Some(last_modified) => {
			builder = builder.header("Last-Modified", last_modified);
		},

		None => {},
	}

	builder
		.body(entry.body)
		.unwrap_or_else(|_| BuildErrorResponse(500, "Internal Server Error"))
}

/// Register a service with the land:// scheme
///
/// This helper function makes it easy to register local services.
///
/// # Parameters
///
/// - `name`: Domain name (e.g., "code.editor.land")
/// - `port`: Local port where the service is listening
pub fn RegisterLandService(name:&str, port:u16) {
	M!(Let_Some(GetServiceRegistry(), registry, {
		dev_log!(
			"lifecycle",
			"error: [Scheme] Service registry not initialized"
		);

		return;
	}))
	.register(name.to_string(), port, Some("/health".to_string()));

	dev_log!("lifecycle", "[Scheme] Registered service: {} -> {}", name, port);
}

/// Get the port for a registered service
///
/// # Parameters
///
/// - `name`: Domain name to look up
///
/// # Returns
///
/// - `Some(port)` if service is registered
/// - `None` if service not found
pub fn GetLandPort(name:&str) -> Option<u16> {
	GetServiceRegistry()?.lookup(name).map(|s| s.port)
}

/// Handles `land://` custom protocol requests asynchronously.
///
/// Spawns a thread that calls `LandSchemeHandler` and sends the response
/// through `responder`.
///
/// # Examples
///
/// ```rust
/// # use LibraryMountain::Binary::Build::Scheme::LandSchemeHandlerAsync;
/// tauri::Builder::default().register_asynchronous_uri_scheme_protocol(
/// 	"fiddee",
/// 	|_ctx, request, responder| {
/// 		LandSchemeHandlerAsync(_ctx, request, responder)
/// 	},
/// );
/// ```
pub fn LandSchemeHandlerAsync<R:tauri::Runtime>(
	_ctx:tauri::UriSchemeContext<'_, R>,

	request:tauri::http::request::Request<Vec<u8>>,

	responder:tauri::UriSchemeResponder,
) {
	// Spawn a new thread to handle the request asynchronously
	std::thread::spawn(move || {
		responder.respond(LandSchemeHandler(&request));
	});
}

/// Returns the combined list of custom-scheme origins for macOS, Linux and
/// Windows.
fn GetCORSOrigins() -> &'static str {
	// Support both macOS/Linux (land://localhost) and Windows (http://land.localhost)
	"land://localhost, http://land.localhost, land://code.editor.land"
}

/// Initializes the scheme handler module
///
/// This is a placeholder function that can be used for any future
/// initialization logic needed by the scheme handler.
#[inline]
pub fn Scheme() {}

// ==========================================================================
// vscode-file:// Protocol Handler
// ==========================================================================

/// Handles `vscode-file://` custom protocol requests.
///
/// VS Code's Electron workbench computes asset URLs as:
///   `vscode-file://vscode-app/{appRoot}/out/vs/workbench/...`
///
/// This handler maps those URLs to the embedded frontend assets
/// served from the `frontendDist` directory (`../Sky/Target`).
///
/// # URL Mapping
///
/// ```text
/// vscode-file://vscode-app/Static/Application/vs/workbench/foo.js
///                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
///                          This path maps to Sky/Target/Static/Application/vs/workbench/foo.js
/// ```
///
/// The `Static/Application/out/` prefix that the workbench appends is stripped
/// when present, since our assets live at `Static/Application/vs/`, not under
/// `Static/Application/out/`.
///
/// # Parameters
///
/// - `AppHandle`: Tauri AppHandle for resolving the frontend dist path
/// - `Request`: The incoming request
///
/// # Returns
///
/// A response with file contents and correct MIME type, a `204` for `.map`
/// probes, a `404` when unresolved, or a `500` when a panic is caught or the
/// response cannot be built.
pub fn VSCodeFileSchemeHandler<R:tauri::Runtime>(
	AppHandle:&tauri::AppHandle<R>,

	Request:&tauri::http::request::Request<Vec<u8>>,
) -> Response<Vec<u8>> {
	// The scheme handler runs inside the wkwebview URL loading code
	// (Objective-C FFI). A panic here crosses an `extern "C"` boundary
	// that cannot unwind - the process aborts immediately. Catch the
	// panic so a bad mmap or MIME bug returns a 500 instead of taking
	// the whole editor down.
	let Result = catch_unwind(AssertUnwindSafe(|| {
		VSCodeFileSchemeHandlerInner::Fn(AppHandle, Request)
	}));

	M!(Take_Ok(Result, Response, Panic, {
		let Info = match Panic.downcast_ref::<&str>() {
			Some(Text) => Text.to_string(),

			_ => {
				match Panic.downcast_ref::<String>() {
					Some(Text) => Text.clone(),

					_ => "unknown panic".to_string(),
				}
			},
		};

		dev_log!(
			"lifecycle",
			"error: [LandFix:VSCodeFile] caught panic in scheme handler: {}",
			Info
		);

		BuildErrorResponse(
			500,
			&format!("Internal Server Error (caught panic: {})", Info),
		)
	}))
}

/// Custom URI scheme handler for `vscode-webview://` requests.
///
/// Delegates to `VSCodeWebviewSchemeHandlerInner::Fn`, catching panics and
/// returning a 500 response. The inner handler strips the per-instance
/// authority, query and fragment, rejects paths containing `..`, and serves
/// files under `vs/workbench/contrib/webview/browser/pre/` from the embedded
/// asset resolver or the dev filesystem root.
///
/// # Returns
///
/// A response with permissive CORS headers: `200` with file bytes and MIME
/// when found, `400` for a missing prefix or path, `404` for an empty or
/// traversal path or an unresolved asset, or `500` on a caught panic or
/// response-build failure.
pub fn VSCodeWebviewSchemeHandler<R:tauri::Runtime>(
	AppHandle:&tauri::AppHandle<R>,

	Request:&tauri::http::request::Request<Vec<u8>>,
) -> Response<Vec<u8>> {
	let Result = catch_unwind(AssertUnwindSafe(|| {
		VSCodeWebviewSchemeHandlerInner::Fn(AppHandle, Request)
	}));

	M!(Take_Ok(Result, Response, Panic, {
		let Info = match Panic.downcast_ref::<&str>() {
			Some(Text) => Text.to_string(),

			_ => {
				match Panic.downcast_ref::<String>() {
					Some(Text) => Text.clone(),

					_ => "unknown panic".to_string(),
				}
			},
		};

		dev_log!(
			"lifecycle",
			"error: [LandFix:VSCodeWebview] caught panic in scheme handler: {}",
			Info
		);

		BuildErrorResponse(
			500,
			&format!("Internal Server Error (caught panic: {})", Info),
		)
	}))
}
