//! # LibraryMountain::RPC::CocoonService::FileSystem::CreateDirectory: make a directory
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
//! - `Fn(Service, Request) -> Result<Response<Empty>, Status>`: creates the
//!   directory and any missing parents at the request URI via
//!   `tokio::fs::create_dir_all`.
//! - A URI with a non-`file` scheme is forwarded to the extension-host provider
//!   through `Bridge::CreateDirectory` with `Recursive == true`; an
//!   unregistered scheme is refused with `Status::invalid_argument` naming the
//!   scheme (mechanism: `Registry::SchemeOf` + `match`).
//! - Refuses an absent, empty or pathless URI with
//!   `Status::invalid_argument("create_directory: missing URI")` (mechanism:
//!   `URIToPath` + `ok_or_else`).
//! - Refuses a filesystem failure with `Status::internal` carrying the path and
//!   error (mechanism: `map_err`).
//!
//! ## Limits
//!
//! - Does not reject an existing directory; `create_dir_all` succeeds.
//! - Does not verify the resulting path is inside a workspace.
use tonic::{Response, Status};
use Vine::Generated::{CreateDirectoryRequest, Empty};

use crate::{
	Environment::FileSystemProvider::{Bridge, Registry},
	RPC::CocoonService::CocoonServiceImpl,
	dev_log,
};

/// Creates a directory and its missing parents from the request URI.
///
/// # Errors
///
/// Returns `Status::invalid_argument` for a missing or pathless URI and
/// `Status::internal` for filesystem failures.
pub async fn Fn(
	_Service:&CocoonServiceImpl,

	Request:CreateDirectoryRequest,
) -> Result<Response<Empty>, Status> {
	let RawUri =
		Request.uri.as_ref().map(|Uri| Uri.value.as_str()).unwrap_or("");

	if let Some(Scheme) = Registry::SchemeOf(RawUri) {
		let Registration =
			Bridge::RegistrationFor(&Scheme).map_err(|Message| {
				Status::invalid_argument(format!(
					"create_directory: {}",
					Message
				))
			})?;

		Bridge::CreateDirectory(
			&Registration,
			Registry::Components(RawUri),
			true,
		)
		.await
		.map_err(|Message| {
			Status::internal(format!("create_directory: {}", Message))
		})?;

		return Ok(Response::new(Empty {}));
	}

	let Path = CocoonServiceImpl::URIToPath(Request.uri.as_ref()).ok_or_else(
		|| Status::invalid_argument("create_directory: missing URI"),
	)?;

	dev_log!("cocoon", "[CocoonService] create_directory: {:?}", Path);

	tokio::fs::create_dir_all(&Path).await.map_err(|Error| {
		Status::internal(format!(
			"create_directory: {}: {}",
			Path.display(),
			Error
		))
	})?;

	Ok(Response::new(Empty {}))
}
