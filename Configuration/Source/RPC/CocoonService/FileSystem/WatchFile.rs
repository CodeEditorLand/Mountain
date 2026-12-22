//! # LibraryMountain::RPC::CocoonService::FileSystem::WatchFile: register a watcher
//!
//! ## Contract
//!
//! - `Fn(Service, Request) -> Result<Response<Empty>, Status>`: registers a
//!   recursive watcher with handle `grpc-watch-<n>` for the request URI path
//!   via `FileWatcherProvider::RegisterWatcher`, with no pattern filter.
//! - `MUST` treat a missing or empty URI as a no-op returning `Empty`.
//! - `MUST` allocate a distinct handle per call from `WatchSequence`.
//! - Refuses a registration failure with `Status::internal("watch_file: ...")`
//!   (mechanism: `map_err` on the awaited registration).
//!
//! ## Limits
//!
//! - Does not apply pattern filtering: Cocoon's subscribers match globs on the
//!   extension side.
//! - Does not reject a malformed URI: a parse or `to_file_path` failure falls
//!   back to `PathBuf::from(&URI)`.
//! - Does not return the generated handle or a way to cancel the watcher.
//!
//! Implementation detail: `WatchSequence` is read by `Fn` alone, so it lives
//! here rather than at its own address.

use std::{
	path::PathBuf,
	sync::atomic::{AtomicU64, Ordering},
};

use Common::FileSystem::Watcher::Trait;

use tonic::{Response, Status};

use Vine::Generated::{Empty, WatchFileRequest};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Monotonic counter for `grpc-watch-<n>` watcher handles.
static WatchSequence:AtomicU64 = AtomicU64::new(1);

/// Registers a recursive watcher for a URI path and returns `Empty`.
///
/// # Errors
///
/// Returns `Status::internal` when watcher registration fails.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:WatchFileRequest,
) -> Result<Response<Empty>, Status> {

	let URI = Request
		.uri
		.as_ref()
		.map(|U| U.value.as_str())
		.unwrap_or("")
		.to_string();

	if URI.is_empty() {
		return Ok(Response::new(Empty {}));
	}

	let Handle =
		format!("grpc-watch-{}", WatchSequence.fetch_add(1, Ordering::Relaxed));

	dev_log!(
		"filewatcher",

		"[CocoonService] watch_file handle={} uri={}",

		Handle,

		URI
	);

	// Register recursive with no pattern filter - Cocoon's FileSystemWatcher
	// subscribers apply their own glob matching on the extension side.
	Service
		.Environment
		.RegisterWatcher(
			Handle,

			match url::Url::parse(&URI) {
				Ok(Url) => {
					Url.to_file_path().unwrap_or_else(|_| PathBuf::from(&URI))
				},

				Err(_) => PathBuf::from(&URI),
			},

			true,

			None,
		)
		.await
		.map_err(|E| Status::internal(format!("watch_file: {E}")))?;

	Ok(Response::new(Empty {}))
}
