//! # LibraryMountain::RPC::CocoonService::Initialization::InitExtensionHost: ingest workspace folders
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
//! - `Fn(<Service>, <Request>) -> Result<Response<Empty>, Status>`: parses each
//!   requested workspace folder URI into a `WorkSpaceFolderStateDTO` and
//!   replaces the `ApplicationState.Workspace` folders when at least one
//!   parses.
//! - `MUST` reply `Ok(Empty)` (mechanism: no error path).
//! - Refuses a folder that does not parse: skipped (mechanism: `filter_map`
//!   over `Option`).
//!
//! ## Limits
//!
//! - `Request.configuration` is only logged (key count); it is not stored.
//! - When no folder parses, the existing workspace folders are left unchanged.
//! - A folder's index is its position in the request list.
//! - Never returns `Err`.
use tonic::{Response, Status};
use Vine::Generated::{Empty, InitExtensionHostRequest};

use crate::{
	ApplicationState::DTO::WorkSpaceFolderStateDTO::WorkSpaceFolderStateDTO,
	RPC::CocoonService::CocoonServiceImpl,
	dev_log,
};

/// Parse the request's workspace folders and store them when any parse.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:InitExtensionHostRequest,
) -> Result<Response<Empty>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] Initializing extension host with {} workspace folders",
		Request.work_space_folders.len()
	);

	for Folder in &Request.work_space_folders {
		dev_log!(
			"cocoon",
			"[CocoonService] Workspace folder: {} ({})",
			Folder.name,
			Folder.uri.as_ref().map(|U| &U.value).unwrap_or(&String::new())
		);
	}

	dev_log!(
		"cocoon",
		"[CocoonService] Configuration: {} keys",
		Request.configuration.len()
	);

	let Folders:Vec<WorkSpaceFolderStateDTO> = Request
		.work_space_folders
		.iter()
		.enumerate()
		.filter_map(|(Index, F)| {
			url::Url::parse(
				F.uri.as_ref().map(|U| U.value.as_str()).unwrap_or(""),
			)
			.ok()
			.and_then(|Parsed| {
				WorkSpaceFolderStateDTO::New(Parsed, F.name.clone(), Index).ok()
			})
		})
		.collect();

	if !Folders.is_empty() {
		Service
			.Environment
			.ApplicationState
			.Workspace
			.SetWorkSpaceFolders(Folders);

		dev_log!(
			"cocoon",
			"[CocoonService] Workspace folders stored: {}",
			Request.work_space_folders.len()
		);
	}

	Ok(Response::new(Empty {}))
}
