//! # LibraryMountain::RPC::CocoonService::FileSystem::CopyFile: copy a file
//!
//! ## Contract
//!
//! - `Fn(Service, Request) -> Result<Response<Empty>, Status>`: resolves the
//!   source and target URIs to paths, creates the target's parent directories
//!   when missing, and copies the file with `tokio::fs::copy`.
//! - `MUST` create non-empty target parent directories before copying.
//! - Refuses an absent, empty or pathless source/target URI with
//!   `Status::invalid_argument` (mechanism: `URIToPath` returns `None` and
//!   `ok_or_else` maps it).
//! - Refuses a directory-creation or copy failure with `Status::internal`
//!   prefixed `copy_file:` (mechanism: `map_err`).
//!
//! ## Limits
//!
//! - Does not verify the source exists before creating target parents.
//! - Does not remove created parent directories when the copy fails or copy
//!   across filesystems atomically.
use tonic::{Response, Status};

use Vine::Generated::{CopyFileRequest, Empty};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Copies a file to a target URI, creating missing target parent directories.
///
/// # Errors
///
/// Returns `Status::invalid_argument` for a missing or pathless URI and
/// `Status::internal` for directory-creation or copy failures.
pub async fn Fn(
	_Service:&CocoonServiceImpl,

	Request:CopyFileRequest,
) -> Result<Response<Empty>, Status> {

	let SourcePath = CocoonServiceImpl::URIToPath(Request.source.as_ref())
		.ok_or_else(|| {
			Status::invalid_argument("copy_file: missing source URI")
		})?;

	let DestinationPath = CocoonServiceImpl::URIToPath(Request.target.as_ref())
		.ok_or_else(|| {
			Status::invalid_argument("copy_file: missing target URI")
		})?;

	dev_log!(
		"cocoon",

		"[CocoonService] copy_file: {:?} → {:?}",

		SourcePath,

		DestinationPath
	);

	match DestinationPath.parent() {
		Some(Parent) => {
			if !Parent.as_os_str().is_empty() {
				tokio::fs::create_dir_all(Parent).await.map_err(|Error| {
					Status::internal(format!(
						"copy_file: create_dir_all failed: {}",

						Error
					))
				})?;
			}
		},

		None => {},
	}

	tokio::fs::copy(&SourcePath, &DestinationPath).await.map_err(|Error| {
		Status::internal(format!(
			"copy_file: {}: {}",

			SourcePath.display(),

			Error
		))
	})?;

	Ok(Response::new(Empty {}))
}
