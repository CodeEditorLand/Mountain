//! # LibraryMountain::RPC::CocoonService::FileSystem::WriteFile: write a file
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
//! - `Fn(Service, Request) -> Result<Response<Empty>, Status>`: writes the
//!   request `content` bytes to the request URI path with `tokio::fs::write`,
//!   creating missing parent directories first.
//! - A URI with a non-`file` scheme is forwarded to the extension-host provider
//!   through `Bridge::WriteFile` with `{create: true, overwrite: true}`; an
//!   unregistered scheme is refused with `Status::invalid_argument` naming the
//!   scheme (mechanism: `Registry::SchemeOf` + `match`).
//! - `MUST` create non-empty parent directories before writing.
//! - Refuses an absent, empty or pathless URI with `Status::invalid_argument`
//!   (mechanism: `URIToPath` + `ok_or_else`).
//! - Refuses a directory-creation or write failure with `Status::internal`
//!   prefixed `write_file:` (mechanism: `map_err`).
//!
//! ## Limits
//!
//! - Does not write atomically or `fsync`; a failed write can leave a partial
//!   file.
//! - Does not remove created parent directories when the write fails.
//! - Provider-scheme writes ensure the parent directory through the bridge; the
//!   local `file:` path keeps its `create_dir_all` pre-step.
use tonic::{Response, Status};
use Vine::Generated::{Empty, WriteFileRequest};

use crate::{
	Environment::FileSystemProvider::{Bridge, Registry},
	RPC::CocoonService::CocoonServiceImpl,
	dev_log,
};

/// Writes bytes to a file, creating missing parent directories.
///
/// # Errors
///
/// Returns `Status::invalid_argument` for a missing or pathless URI and
/// `Status::internal` for directory-creation or write failures.
pub async fn Fn(
	_Service:&CocoonServiceImpl,

	Request:WriteFileRequest,
) -> Result<Response<Empty>, Status> {
	let RawUri =
		Request.uri.as_ref().map(|Uri| Uri.value.as_str()).unwrap_or("");

	if let Some(Scheme) = Registry::SchemeOf(RawUri) {
		let Registration =
			Bridge::RegistrationFor(&Scheme).map_err(|Message| {
				Status::invalid_argument(format!("write_file: {}", Message))
			})?;

		Bridge::WriteFile(
			&Registration,
			Registry::Components(RawUri),
			Request.content.clone(),
			serde_json::json!({ "create": true, "overwrite": true }),
		)
		.await
		.map_err(|Message| {
			Status::internal(format!("write_file: {}", Message))
		})?;

		return Ok(Response::new(Empty {}));
	}

	let Path = CocoonServiceImpl::URIToPath(Request.uri.as_ref()).ok_or_else(
		|| Status::invalid_argument("write_file: missing or empty URI"),
	)?;

	dev_log!(
		"cocoon",
		"[CocoonService] Writing file: {:?} ({} bytes)",
		Path,
		Request.content.len()
	);

	match Path.parent() {
		Some(Parent) => {
			if !Parent.as_os_str().is_empty() {
				tokio::fs::create_dir_all(Parent).await.map_err(|Error| {
					Status::internal(format!(
						"write_file: create_dir_all {:?}: {}",
						Parent, Error
					))
				})?;
			}
		},

		None => {},
	}

	tokio::fs::write(&Path, &Request.content).await.map_err(|Error| {
		dev_log!(
			"cocoon",
			"warn: [CocoonService] write_file failed for {:?}: {}",
			Path,
			Error
		);

		Status::internal(format!("write_file: {}: {}", Path.display(), Error))
	})?;

	Ok(Response::new(Empty {}))
}
