//! # LibraryMountain::RPC::CocoonService::FileSystem::ReadFile: read a file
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
//! - `Fn(Service, Request) -> Result<Response<ReadFileResponse>, Status>`:
//!   reads the request URI path with `tokio::fs::read` and returns its bytes
//!   with `encoding: "utf-8"`.
//! - A URI with a non-`file` scheme is forwarded to the extension-host provider
//!   through `Bridge::ReadFile`; an unregistered scheme is refused with
//!   `Status::invalid_argument` naming the scheme (mechanism:
//!   `Registry::SchemeOf` + `match`).
//! - `MUST` tag every response `utf-8` regardless of content.
//! - Refuses an absent, empty or pathless URI with `Status::invalid_argument`
//!   (mechanism: `URIToPath` + `ok_or_else`).
//! - Refuses a read failure with `Status::not_found` carrying the path and
//!   error, after logging a warning (mechanism: `map_err`).
//!
//! ## Limits
//!
//! - Does not detect or transcode non-UTF-8 content: encoding negotiation
//!   belongs to Cocoon and the response always says `utf-8`.
//! - Does not distinguish a missing file from a permission or directory read
//!   error: all become `Status::not_found`.
use tonic::{Response, Status};
use Vine::Generated::{ReadFileRequest, ReadFileResponse};

use crate::{
	Environment::FileSystemProvider::{Bridge, Registry},
	RPC::CocoonService::CocoonServiceImpl,
	dev_log,
};

/// Reads a file's bytes and reports the `utf-8` encoding tag.
///
/// # Errors
///
/// Returns `Status::invalid_argument` for a missing or pathless URI and
/// `Status::not_found` when the file cannot be read.
pub async fn Fn(
	_Service:&CocoonServiceImpl,

	Request:ReadFileRequest,
) -> Result<Response<ReadFileResponse>, Status> {
	let RawUri =
		Request.uri.as_ref().map(|Uri| Uri.value.as_str()).unwrap_or("");

	if let Some(Scheme) = Registry::SchemeOf(RawUri) {
		let Registration =
			Bridge::RegistrationFor(&Scheme).map_err(|Message| {
				Status::invalid_argument(format!("read_file: {}", Message))
			})?;

		let Content =
			Bridge::ReadFile(&Registration, Registry::Components(RawUri))
				.await
				.map_err(|Message| {
					Status::internal(format!("read_file: {}", Message))
				})?;

		return Ok(Response::new(ReadFileResponse {
			content:Content,
			encoding:"utf-8".to_string(),
		}));
	}

	let Path = CocoonServiceImpl::URIToPath(Request.uri.as_ref()).ok_or_else(
		|| Status::invalid_argument("read_file: missing or empty URI"),
	)?;

	dev_log!("cocoon", "[CocoonService] Reading file: {:?}", Path);

	Ok(Response::new(ReadFileResponse {
		content:tokio::fs::read(&Path).await.map_err(|Error| {
			dev_log!(
				"cocoon",
				"warn: [CocoonService] read_file failed for {:?}: {}",
				Path,
				Error
			);

			Status::not_found(format!(
				"read_file: {}: {}",
				Path.display(),
				Error
			))
		})?,
		encoding:"utf-8".to_string(),
	}))
}
