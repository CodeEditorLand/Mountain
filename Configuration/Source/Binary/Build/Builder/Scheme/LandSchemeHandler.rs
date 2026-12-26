//! # LibraryMountain::Binary::Build::Builder::Scheme::LandSchemeHandler: land:// request router
//!
//! ## Contract
//!
//! - `Fn(<Request>) -> Response`: parses the `land://` domain/path, answers
//!   `OPTIONS` with CORS preflight, serves cached static assets, forwards other
//!   requests to `127.0.0.1:<Port>`, copies important upstream headers, adds
//!   CORS headers, rewrites non-2xx HTML responses on known asset paths to an
//!   empty `text/plain` 404, and caches `200` static assets.
//! - Refuses a malformed URI with `400`, an uninitialised registry or forward
//!   failure with `503`, an unregistered domain with `404`, and response-build
//!   failure with `500` (mechanism: `Response::BuildErrorResponse::Fn` status
//!   responses).
//!
//! ## Limits
//!
//! - The cache is keyed only by path and has no TTL, eviction or size limit.
//! - Only the listed important response headers are copied from upstream.

/// Routes one `land://` request to its registered local service.
///
/// Handles CORS preflight, cached static assets, asset-404 rewriting and
/// response headers; returns an error status response for malformed URIs,
/// missing registry/service entries and forwarding failures.
pub(crate) fn Fn(request:&Request<Vec<u8>>) -> Response<Vec<u8>> {

	// Initialize cache on first request
	InitCache::Fn();

	// Get URI
	let uri = request.uri().to_string();

	dev_log!("lifecycle", "[Scheme] Handling land:// request: {}", uri);

	// Parse URI to extract domain and path
	let (domain, path) = M!(Take_Ok(ParseLandURI::Fn(&uri), result, e, {
		dev_log!("lifecycle", "error: [Scheme] Failed to parse URI: {}", e);

		return BuildErrorResponse::Fn(400, &format!("Bad Request: {}", e));
	}));

	// Handle CORS preflight requests
	if request.method() == Method::OPTIONS {
		dev_log!("lifecycle", "[Scheme] Handling CORS preflight request");

		return BuildCORSPreflightResponse::Fn();
	}

	// Check cache for static assets
	if ShouldCache::Fn(&path) {
		match GetCached::Fn(&path) {
			Some(cached) => {
				dev_log!("lifecycle", "[Scheme] Cache hit for: {}", path);

				return BuildCachedResponse::Fn(cached);
			},

			None => {},
		}
	}

	// Look up service in registry
	let registry = M!(Take_Some_Or(GetServiceRegistry::Fn(), r, {
		dev_log!(
			"lifecycle",

			"error: [Scheme] Service registry not initialized"
		);

		return BuildErrorResponse::Fn(
			503,

			"Service Unavailable: Registry not initialized",
		);
	}));

	// Build local service URL
	let local_url = format!(
		"http://127.0.0.1:{}{}",

		M!(Take_Some_Or(registry.lookup(&domain), s, {
			dev_log!(
				"lifecycle",

				"warn: [Scheme] Service not found: {}",

				domain
			);

			return BuildErrorResponse::Fn(
				404,

				&format!("Not Found: Service {} not registered", domain),
			);
		}))
		.port,

		path
	);

	dev_log!(
		"lifecycle",

		"[Scheme] Routing {} {} to local service at {}",

		request.method(),

		uri,

		local_url
	);

	// Forward request to local service

	match ForwardHTTPRequest::Fn(&local_url, request, request.method().clone())

	{
		Ok((status, body, headers)) => {
			// Clone body before using it
			let body_bytes = body.clone();

			// MIME honesty on 404: a localhost dev server (Astro/Vite)
			// returns an HTML body for missing paths. The webview asks for
			// `.js`/`.json`/`.css` files; parsing HTML as JS crashes with
			// `SyntaxError: Unexpected token '<'`. Rewrite the response to
			// text/plain with an empty body when the request is for a known
			// asset extension and upstream returned non-2xx.
			let LowerPath = path.to_ascii_lowercase();

			if (LowerPath.ends_with(".js")
				|| LowerPath.ends_with(".mjs")
				|| LowerPath.ends_with(".cjs")
				|| LowerPath.ends_with(".json")
				|| LowerPath.ends_with(".map")
				|| LowerPath.ends_with(".css")
				|| LowerPath.ends_with(".wasm")
				|| LowerPath.ends_with(".svg")
				|| LowerPath.ends_with(".png")
				|| LowerPath.ends_with(".woff")
				|| LowerPath.ends_with(".woff2")
				|| LowerPath.ends_with(".ttf")
				|| LowerPath.ends_with(".otf"))

				&& (status == 404
					|| (status >= 400
						&& headers
							.get("content-type")
							.map(|V| {
								V.to_ascii_lowercase().contains("text/html")
							})
							.unwrap_or(false)))

			{
				dev_log!(
					"scheme-assets",

					"[LandFix:Mime] swap HTML 404 → text/plain empty for \
					 asset path={} status={}",
					path,

					status
				);

				return Builder::new()
					.status(404)
					.header("Content-Type", "text/plain; charset=utf-8")
					.header(
						"Access-Control-Allow-Origin",

						"land://code.editor.land",
					)
					.body(Vec::<u8>::new())
					.unwrap_or_else(|_| {
						BuildErrorResponse::Fn(
							500,

							"Failed to build 404 response",
						)
					});
			}

			// Build response with CORS headers
			let mut response_builder = Builder::new()
				.status(status)
				.header(
					"Access-Control-Allow-Origin",

					"land://code.editor.land",
				)
				.header(
					"Access-Control-Allow-Methods",

					"GET, POST, PUT, DELETE, PATCH, OPTIONS",
				)
				.header(
					"Access-Control-Allow-Headers",

					"Content-Type, Authorization, X-Requested-With",
				);

			// Add important headers from local service
			let important_headers = [
				"content-type",

				"content-length",

				"etag",

				"last-modified",

				"cache-control",

				"expires",

				"content-encoding",

				"content-disposition",

				"location",
			];

			for header_name in &important_headers {
				match headers.get(*header_name) {
					Some(value) => {
						response_builder =
							response_builder.header(*header_name, value);
					},

					None => {},
				}
			}

			let response = response_builder.body(body_bytes);

			// Cache static assets
			if status == 200 && ShouldCache::Fn(&path) {
				SetCached::Fn(
					&path,

					CacheEntry {
						body,

						cached_at:std::time::Instant::now(),

						cache_control:headers
							.get("cache-control")
							.unwrap_or(&"public, max-age=3600".to_string())
							.clone(),

						content_type:headers
							.get("content-type")
							.unwrap_or(&"application/octet-stream".to_string())
							.clone(),

						etag:headers.get("etag").cloned(),

						last_modified:headers.get("last-modified").cloned(),
					},
				);

				dev_log!("lifecycle", "[Scheme] Cached response for: {}", path);
			}

			response.unwrap_or_else(|_| {
				BuildErrorResponse::Fn(500, "Internal Server Error")
			})
		},

		Err(e) => {
			dev_log!(
				"lifecycle",

				"error: [Scheme] Failed to forward request: {}",

				e
			);

			BuildErrorResponse::Fn(503, &format!("Service Unavailable: {}", e))
		},
	}
}

use tauri::http::{
	Method,
	request::Request,
	response::{Builder, Response},
};

use super::{
	super::State::{
		Cache::{
			CacheEntry::Struct as CacheEntry,
			GetCached,
			InitCache,
			SetCached,
			ShouldCache,
		},
		Registry::GetServiceRegistry,
		Response::{
			BuildCORSPreflightResponse,
			BuildCachedResponse,
			BuildErrorResponse,
		},
	},
	Entry::ParseLandURI,
	ForwardHTTPRequest,
};

use crate::dev_log;
