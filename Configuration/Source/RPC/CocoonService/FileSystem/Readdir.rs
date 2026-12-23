//! # LibraryMountain::RPC::CocoonService::FileSystem::Readdir: list a directory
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
//! - `Fn(Service, Request) -> Result<Response<ReaddirResponse>, Status>`: opens
//!   the request URI as a directory and returns each entry's file name as a
//!   string.
//! - A URI with a non-`file` scheme is forwarded to the extension-host provider
//!   through `Bridge::ReadDirectory` and returned as sorted names; an
//!   unregistered scheme is refused with `Status::invalid_argument` naming the
//!   scheme (mechanism: `Registry::SchemeOf` + `match`).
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

use crate::{
	Environment::FileSystemProvider::{Bridge, Registry},
	RPC::CocoonService::CocoonServiceImpl,
	dev_log,
};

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
	let RawUri =
		Request.uri.as_ref().map(|Uri| Uri.value.as_str()).unwrap_or("");

	if let Some(Scheme) = Registry::SchemeOf(RawUri) {
		let Registration =
			Bridge::RegistrationFor(&Scheme).map_err(|Message| {
				Status::invalid_argument(format!("readdir: {}", Message))
			})?;

		let Entries =
			Bridge::ReadDirectory(&Registration, Registry::Components(RawUri))
				.await
				.map_err(|Message| {
					Status::internal(format!("readdir: {}", Message))
				})?;

		let mut Names:Vec<String> =
			Entries.into_iter().map(|(Name, _)| Name).collect();

		Names.sort();

		return Ok(Response::new(ReaddirResponse { entries:Names }));
	}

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
