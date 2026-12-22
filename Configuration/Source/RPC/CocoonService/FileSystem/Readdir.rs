//! # LibraryMountain::RPC::CocoonService::FileSystem::Readdir: list a directory
//!
//! ## Contract
//!
//! - `Fn(Service, Request) -> Result<Response<ReaddirResponse>, Status>`: opens
//!   the request URI as a directory and returns each entry's file name as a
//!   string.
//! - `MUST` skip entries whose file name is not valid UTF-8 (mechanism: `match
//!   Entry.file_name().to_str()`).
//! - Refuses an absent, empty or pathless URI with `Status::invalid_argument`
//!   (mechanism: `URIToPath` + `ok_or_else`).
//! - Refuses a directory-open failure with `Status::not_found` carrying the
//!   path and error, after logging a warning (mechanism: `map_err`).
//!
//! ## Limits
//!
//! - Does not report errors while iterating entries: `while let Ok(Some(...))`
//!   stops at the first error and returns the entries collected so far.
//! - Does not return entry metadata, only names, sorted so the reply is
//!   deterministic across filesystems.
use tonic::{Response, Status};

use Vine::Generated::{ReaddirRequest, ReaddirResponse};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Lists the UTF-8 entry names of a directory.
///
/// # Errors
///
/// Returns `Status::invalid_argument` for a missing or pathless URI and
/// `Status::not_found` when the directory cannot be opened.
pub async fn Fn(
	_Service:&CocoonServiceImpl,

	Request:ReaddirRequest,
) -> Result<Response<ReaddirResponse>, Status> {

	let Path = CocoonServiceImpl::URIToPath(Request.uri.as_ref()).ok_or_else(
		|| Status::invalid_argument("readdir: missing or empty URI"),
	)?;

	dev_log!("cocoon", "[CocoonService] Readdir: {:?}", Path);

	let mut ReadDir = tokio::fs::read_dir(&Path).await.map_err(|Error| {
		dev_log!(
			"cocoon",

			"warn: [CocoonService] readdir failed for {:?}: {}",

			Path,

			Error
		);

		Status::not_found(format!("readdir: {}: {}", Path.display(), Error))
	})?;

	let mut Entries = Vec::new();

	while let Ok(Some(Entry)) = ReadDir.next_entry().await {
		match Entry.file_name().to_str() {
			Some(Name) => {
				Entries.push(Name.to_string());
			},

			None => {},
		}
	}

	Entries.sort();

	Ok(Response::new(ReaddirResponse { entries:Entries }))
}
