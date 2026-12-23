//! # LibraryMountain::RPC::CocoonService::FileSystem::CopyFile: copy a file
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
//! - `Fn(Service, Request) -> Result<Response<Empty>, Status>`: resolves the
//!   source and target URIs to paths, creates the target's parent directories
//!   when missing, and copies the file with `tokio::fs::copy`.
//! - Same-scheme non-`file` URIs are forwarded to the extension-host provider
//!   through `Bridge::Copy`; an unregistered scheme is refused with
//!   `Status::invalid_argument` naming the scheme, and a cross-scheme copy is
//!   refused with `Status::invalid_argument` (mechanism: `Registry::SchemeOf`
//!   + `match`).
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

use crate::{
	Environment::FileSystemProvider::{Bridge, Registry},
	RPC::CocoonService::CocoonServiceImpl,
	dev_log,
};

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
	let SourceUri = Request
		.source
		.as_ref()
		.map(|Uri| Uri.value.as_str())
		.unwrap_or("");

	let TargetUri = Request
		.target
		.as_ref()
		.map(|Uri| Uri.value.as_str())
		.unwrap_or("");

	let SourceScheme = Registry::SchemeOf(SourceUri);

	let TargetScheme = Registry::SchemeOf(TargetUri);

	match (SourceScheme, TargetScheme) {
		(Some(SourceScheme), Some(TargetScheme))
			if SourceScheme == TargetScheme =>
		{
			let Registration =
				Bridge::RegistrationFor(&SourceScheme).map_err(|Message| {
					Status::invalid_argument(format!(
						"copy_file: {}",
						Message
					))
				})?;

			Bridge::Copy(
				&Registration,
				Registry::Components(SourceUri),
				Registry::Components(TargetUri),
				serde_json::json!({ "overwrite": true }),
			)
			.await
			.map_err(|Message| {
				Status::internal(format!("copy_file: {}", Message))
			})?;

			return Ok(Response::new(Empty {}));
		},

		(Some(SourceScheme), Some(TargetScheme)) => {
			return Err(Status::invalid_argument(format!(
				"copy_file: cannot copy from scheme '{}' to scheme '{}': \
				 only same-scheme provider operations are bridged",
				SourceScheme, TargetScheme
			)));
		},

		(Some(SourceScheme), None) => {
			return Err(Status::invalid_argument(format!(
				"copy_file: cannot copy from scheme '{}' to a local file \
				 path: only same-scheme provider operations are bridged",
				SourceScheme
			)));
		},

		(None, Some(TargetScheme)) => {
			return Err(Status::invalid_argument(format!(
				"copy_file: cannot copy from a local file path to scheme \
				 '{}': only same-scheme provider operations are bridged",
				TargetScheme
			)));
		},

		(None, None) => {},
	}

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
