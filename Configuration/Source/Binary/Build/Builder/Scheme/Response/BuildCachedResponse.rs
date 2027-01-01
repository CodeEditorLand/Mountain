//! # LibraryMountain::Binary::Build::Builder::Scheme::Response::BuildCachedResponse: cached response
//!
//! ## Contract
//!
//! - `Fn(<CacheEntry>) -> Response`: `200` response with the entry's content
//!   type, cache control, optional `ETag` and `Last-Modified`, and CORS
//!   headers; falls back to `BuildErrorResponse::Fn(500, ...)` when the
//!   response cannot be built.
//!
//! ## Limits
//!
//! - Body is moved from the cache entry clone.

/// Build a response from cached data
pub(crate) fn Fn(entry:CacheEntry) -> Response<Vec<u8>> {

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

	builder.body(entry.body).unwrap_or_else(|_| {
		BuildErrorResponse::Fn(500, "Internal Server Error")
	})
}

use tauri::http::response::{Builder, Response};

use super::BuildErrorResponse;

use crate::Binary::Build::Builder::Scheme::Cache::CacheEntry::CacheCacheEntry as CacheEntry;
