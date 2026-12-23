//! # LibraryMountain::RPC::CocoonService::FileSystem::WatchFile: register a watcher
//!
//! ## Legacy
//!
//! - Unreachable typed gRPC handler: `CocoonService` in `Vine.proto` exposes
//!   only the four generic RPCs (`ProcessMountainRequest`,
//!   `SendMountainNotification`, `CancelOperation` and
//!   `OpenChannelFromMountain`) and `CocoonService.rs` implements only those,
//!   so no live path calls this module. Retained as legacy reference until
//!   removal; any `sky://` emit in it remains listed in `SkyChannels.ts`
//!   `EmittedFrom` because that provenance is a syntactic scan.
//!
//! ## Contract
//!
//! - `Fn(Service, Request) -> Result<Response<Empty>, Status>`: registers a
//!   recursive watcher with handle `grpc-watch-<n>` for the request URI path
//!   via `FileWatcherProvider::RegisterWatcher`, with no pattern filter.
//! - `MUST` bridge a non-`file` URI scheme through
//!   `Environment::FileSystemProvider::Registry` and `Bridge::Watch`: the
//!   provider is looked up by scheme, a fresh numeric session is allocated from
//!   `WatchSequence`, and `fs.watch` is sent to the registration's sidecar
//!   (which the extension host maps to `ExtHostFileSystem.$watch`) with a
//!   recursive option.
//! - Refuses an unregistered provider scheme with `Status::invalid_argument`
//!   naming the scheme (mechanism: `Registry::SchemeOf` + `Registry::Lookup`),
//!   and a failed reverse call with `Status::internal("watch_file: ...")`.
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
//! - The legacy `watch_file` RPC has no unwatch counterpart, so a provider
//!   session is not closed from this handler; `Bridge::Unwatch` (`fs.unwatch`)
//!   exists for a caller that learns the session and can cancel it. A provider
//!   watch therefore lives until the extension host restarts.
//!
//! Implementation detail: `WatchSequence` is read by `Fn` alone, so it lives
//! here rather than at its own address.

use std::{
	path::PathBuf,
	sync::atomic::{AtomicU64, Ordering},
};

use Common::FileSystem::Watcher::Trait;
use serde_json::json;
use tonic::{Response, Status};
use Vine::Generated::{Empty, WatchFileRequest};

use crate::{
	Environment::FileSystemProvider::{Bridge, Registry},
	RPC::CocoonService::CocoonServiceImpl,
	dev_log,
};

/// Monotonic counter for `grpc-watch-<n>` watcher handles and provider watch
/// sessions.
static WatchSequence:AtomicU64 = AtomicU64::new(1);

/// Registers a recursive watcher for a URI path and returns `Empty`.
///
/// # Errors
///
/// Returns `Status::invalid_argument` for a provider scheme with no
/// registration, and `Status::internal` when watcher registration or the
/// provider watch reverse call fails.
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

	if let Some(Scheme) = Registry::SchemeOf(&URI) {
		let Registration = Registry::Lookup(&Scheme).ok_or_else(|| {
			Status::invalid_argument(format!(
				"watch_file: {}",
				Registry::UnsupportedSchemeMessage(&Scheme)
			))
		})?;

		let Session = WatchSequence.fetch_add(1, Ordering::Relaxed);

		dev_log!(
			"filewatcher",
			"[CocoonService] watch_file provider scheme='{}' handle={} \
			 session={} uri={}",
			Registration.Scheme,
			Registration.Handle,
			Session,
			URI
		);

		Bridge::Watch(
			&Registration,
			Registry::Components(&URI),
			Session,
			json!({ "recursive": true }),
		)
		.await
		.map_err(|Message| {
			Status::internal(format!("watch_file: {}", Message))
		})?;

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
