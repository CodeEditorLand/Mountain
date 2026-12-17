//! # Mountain::RPC::CocoonService::FileSystem::WatchFile
//!
//! ## What this is
//!
//! gRPC endpoint `watch_file`: registers a recursive watcher for the URI's path
//! (handle `grpc-watch-<seq>`, no pattern filter — Cocoon applies its own glob
//! matching) via `FileWatcherProvider::RegisterWatcher`; `WatchSequence` lives here
//! because `Fn` alone reads it.
//!
//! ## What it refuses
//!
//! - An empty URI: `Empty`; registration failures: `Status::internal` with
//!   `"watch_file: …"`.

use std::{
	path::PathBuf,
	sync::atomic::{AtomicU64, Ordering},
};

use CommonLibrary::FileSystem::Watcher::Trait;
use tonic::{Response, Status};
use ::Vine::Generated::{Empty, WatchFileRequest};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

static WatchSequence:AtomicU64 = AtomicU64::new(1);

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

	let Root = match url::Url::parse(&URI) {
		Ok(Url) => Url.to_file_path().unwrap_or_else(|_| PathBuf::from(&URI)),

		Err(_) => PathBuf::from(&URI),
	};

	// Register recursive with no pattern filter - Cocoon's FileSystemWatcher
	// subscribers apply their own glob matching on the extension side.
	Service
		.environment
		.RegisterWatcher(Handle, Root, true, None)
		.await
		.map_err(|E| Status::internal(format!("watch_file: {E}")))?;

	Ok(Response::new(Empty {}))
}
