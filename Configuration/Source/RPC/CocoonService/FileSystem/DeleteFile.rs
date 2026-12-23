//! # LibraryMountain::RPC::CocoonService::FileSystem::DeleteFile: delete a path
//!
//! ## Legacy
//!
//! - Unreachable typed gRPC handler: `CocoonService` in `Vine.proto` exposes
//!   only the four generic RPCs (`ProcessMountainRequest`,
//!   `SendMountainNotification`, `CancelOperation` and
//!   `OpenChannelFromMountain`) and `CocoonService.rs` implements only
//!   those, so no live path calls this module. Retained as legacy reference
//!   until removal; any `sky://` emit in it remains listed in
//!   `SkyChannels.ts` `EmittedFrom` because that provenance is a syntactic
//!   scan.
//!
//! ## Contract
//!
//! - `Fn(Service, Request) -> Result<Response<Empty>, Status>`: removes the
//!   request URI path with `remove_dir_all` when `Path::is_dir()` is true and
//!   `remove_file` otherwise.
//! - A URI with a non-`file` scheme is forwarded to the extension-host
//!   provider through `Bridge::Delete` with `{recursive: true, useTrash:
//!   false}`; an unregistered scheme is refused with
//!   `Status::invalid_argument` naming the scheme (mechanism:
//!   `Registry::SchemeOf` + `match`).
//! - Refuses an absent, empty or pathless URI with
//!   `Status::invalid_argument("delete_file: missing URI")` (mechanism:
//!   `URIToPath` + `ok_or_else`).
//! - Refuses a filesystem failure with `Status::internal` carrying the path and
//!   error (mechanism: `map_err`).
//!
//! ## Limits
//!
//! - Does not distinguish a missing path from a permission or type error: both
//!   become `Status::internal`.
//! - Does not verify the path is inside a workspace; any resolvable path is
//!   removed.
use tonic::{Response, Status};
use Vine::Generated::{DeleteFileRequest, Empty};

use crate::{
	Environment::FileSystemProvider::{Bridge, Registry},
	RPC::CocoonService::CocoonServiceImpl,
	dev_log,
};

/// Deletes the file or directory at the request URI.
///
/// # Errors
///
/// Returns `Status::invalid_argument` for a missing or pathless URI and
/// `Status::internal` for filesystem failures.
pub async fn Fn(
	_Service:&CocoonServiceImpl,

	Request:DeleteFileRequest,
) -> Result<Response<Empty>, Status> {
	let RawUri = Request.uri.as_ref().map(|Uri| Uri.value.as_str()).unwrap_or("");

	if let Some(Scheme) = Registry::SchemeOf(RawUri) {
		let Registration = Bridge::RegistrationFor(&Scheme).map_err(|Message| {
			Status::invalid_argument(format!("delete_file: {}", Message))
		})?;

		Bridge::Delete(
			&Registration,
			Registry::Components(RawUri),
			serde_json::json!({ "recursive": true, "useTrash": false }),
		)
		.await
		.map_err(|Message| {
			Status::internal(format!("delete_file: {}", Message))
		})?;

		return Ok(Response::new(Empty {}));
	}

	let Path = CocoonServiceImpl::URIToPath(Request.uri.as_ref())
		.ok_or_else(|| Status::invalid_argument("delete_file: missing URI"))?;

	dev_log!("cocoon", "[CocoonService] delete_file: {:?}", Path);

	if Path.is_dir() {
		tokio::fs::remove_dir_all(&Path).await
	} else {
		tokio::fs::remove_file(&Path).await
	}
	.map_err(|Error| {
		Status::internal(format!("delete_file: {}: {}", Path.display(), Error))
	})?;

	Ok(Response::new(Empty {}))
}
