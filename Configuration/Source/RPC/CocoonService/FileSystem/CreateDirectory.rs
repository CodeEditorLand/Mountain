//! # LibraryMountain::RPC::CocoonService::FileSystem::CreateDirectory: make a directory
//!
//! ## Contract
//!
//! - `Fn(Service, Request) -> Result<Response<Empty>, Status>`: creates the
//!   directory and any missing parents at the request URI via
//!   `tokio::fs::create_dir_all`.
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

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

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
