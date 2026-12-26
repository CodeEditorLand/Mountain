//! # LibraryMountain::RPC::Cocoon::CocoonService::FileSystem::Stat: inspect path metadata
//!
//! ## Legacy
//!
//! - Unreachable typed gRPC handler: `CocoonService` in `Vine.proto` exposes
//!   only the four generic RPCs (`ProcessMountainRequest`,
//!   `SendMountainNotification`, `CancelOperation` and
//!   `OpenChannelFromMountain`) and `CocoonService.rs` implements only those,
//!   so no live path calls this module. Retained as legacy reference until
//!   removal; its `sky://` emit is excluded from `SkyChannels.ts` `EmittedFrom`
//!   because `Derive::SkyChannel::Extract` skips `//! ## Legacy` modules.
//!
//! ## Contract
//!
//! - `Fn(Service, Request) -> Result<Response<StatResponse>, Status>`: reads
//!   metadata for the request URI path and returns `is_file`, `is_directory`,
//!   `size` and `mtime` in milliseconds since the Unix epoch.
//! - A URI with a non-`file` scheme is forwarded to the extension-host provider
//!   through `Bridge::Stat::Fn` and mapped with `Bridge::StatFromIStat::Fn`; an
//!   unregistered scheme is refused with `Status::invalid_argument` naming the
//!   scheme (mechanism: `Registry::Lookup::SchemeOf::Fn` + `match`).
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

/// Returns file metadata (`is_file`, `is_directory`, `size`, `mtime`) for a
/// URI path.
///
/// # Errors
///
/// Returns `Status::invalid_argument` for a missing or pathless URI and
/// `Status::not_found` when metadata cannot be read.
pub async fn Fn(
	_Service:&Struct,

	Request:StatRequest,
) -> Result<Response<StatResponse>, Status> {

	let RawURI =
		Request.uri.as_ref().map(|URI| URI.value.as_str()).unwrap_or("");

	if let Some(Scheme) = Registry::Lookup::SchemeOf::Fn(RawURI) {
		let Registration =
			Bridge::RegistrationFor::Fn(&Scheme).map_err(|Message| {
				Status::invalid_argument(format!("stat: {}", Message))
			})?;

		let Reply = Bridge::Stat::Fn(
			&Registration,

			Registry::Components::Components::Fn(RawURI),
		)
		.await
		.map_err(|Message| Status::internal(format!("stat: {}", Message)))?;

		let Info = Bridge::StatFromIStat::Fn(&Reply).map_err(|Message| {
			Status::internal(format!("stat: {}", Message))
		})?;

		let Bits = Type::Bits::Struct::New(Info.FileType);

		return Ok(Response::new(StatResponse {
			is_directory:Bits.IsDirectory(),
			is_file:Bits.IsFile(),
			mtime:Info.ModificationTime,
			size:Info.Size,
		}));
	}

	let Path = Struct::URIToPath(Request.uri.as_ref()).ok_or_else(|| {
		Status::invalid_argument("stat: missing or empty URI")
	})?;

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

use std::time::UNIX_EPOCH;

use Common::FileSystem::DTO::Type;

use tonic::{Response, Status};

use Vine::Generated::{StatRequest, StatResponse};

use crate::{
	Environment::FileSystemProvider::{Bridge, Registry},
	RPC::CocoonService::Struct,
	dev_log,
};
