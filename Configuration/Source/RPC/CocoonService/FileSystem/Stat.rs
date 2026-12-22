//! # LibraryMountain::RPC::CocoonService::FileSystem::Stat: inspect path metadata
//!
//! ## Contract
//!
//! - `Fn(Service, Request) -> Result<Response<StatResponse>, Status>`: reads
//!   metadata for the request URI path and returns `is_file`, `is_directory`,
//!   `size` and `mtime` in milliseconds since the Unix epoch.
//! - `MUST` report `mtime: 0` when the modification time is unavailable or
//!   precedes the Unix epoch (mechanism: `.ok()` / `duration_since(...).ok()`
//!   + `unwrap_or(0)`).
//! - Refuses an absent, empty or pathless URI with `Status::invalid_argument`
//!   (mechanism: `URIToPath` + `ok_or_else`).
//! - Refuses a metadata failure with `Status::not_found` carrying the path and
//!   error, after logging a warning (mechanism: `map_err`).
//!
//! ## Limits
//!
//! - Does not use its own symlink policy: `tokio::fs::metadata` follows
//!   symlinks.
//! - Does not report other metadata fields or distinguish missing paths from
//!   permission errors.
use std::time::UNIX_EPOCH;

use tonic::{Response, Status};

use Vine::Generated::{StatRequest, StatResponse};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Returns file metadata (`is_file`, `is_directory`, `size`, `mtime`) for a
/// URI path.
///
/// # Errors
///
/// Returns `Status::invalid_argument` for a missing or pathless URI and
/// `Status::not_found` when metadata cannot be read.
pub async fn Fn(
	_Service:&CocoonServiceImpl,

	Request:StatRequest,
) -> Result<Response<StatResponse>, Status> {

	let Path = CocoonServiceImpl::URIToPath(Request.uri.as_ref()).ok_or_else(
		|| Status::invalid_argument("stat: missing or empty URI"),
	)?;

	dev_log!("cocoon", "[CocoonService] Stat: {:?}", Path);

	let Metadata = tokio::fs::metadata(&Path).await.map_err(|Error| {
		dev_log!(
			"cocoon",

			"warn: [CocoonService] stat failed for {:?}: {}",

			Path,

			Error
		);

		Status::not_found(format!("stat: {}: {}", Path.display(), Error))
	})?;

	let MTime = Metadata
		.modified()
		.ok()
		.and_then(|T| T.duration_since(UNIX_EPOCH).ok())
		.map(|D| D.as_millis() as u64)
		.unwrap_or(0);

	Ok(Response::new(StatResponse {
		is_directory:Metadata.is_dir(),
		is_file:Metadata.is_file(),
		mtime:MTime,
		size:Metadata.len(),
	}))
}
