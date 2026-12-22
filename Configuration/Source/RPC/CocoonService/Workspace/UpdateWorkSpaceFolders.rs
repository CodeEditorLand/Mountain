//! # LibraryMountain::RPC::CocoonService::Workspace::UpdateWorkSpaceFolders: update workspace folders
//!
//! ## Contract
//!
//! - `Fn(Service, Request) -> Result<Response<Empty>, Status>`: reads the
//!   current workspace folders, removes folders whose `URI` matches a removal
//!   URI, appends each parsed addition after the existing set, and calls
//!   `UpdateWorkSpaceFoldersAndNotify`.
//! - `MUST` keep existing folder indices stable: additions are appended at
//!   `ExistingCount + Index` (mechanism: `WorkSpaceFolderStateDTO::New` index
//!   argument).
//! - `MUST` match removals by URI string equality only (mechanism: `retain` +
//!   `Vec::contains`).
//! - Refuses an unparseable addition URI or a rejected DTO construction by
//!   skipping that folder (mechanism: nested `match` with empty `Err` arms);
//!   `Empty` is still returned.
//!
//! ## Limits
//!
//! - Does not reject invalid additions: a skipped folder is silent and the call
//!   still succeeds.
//! - Does not guarantee contiguous indices: a skipped addition still consumes
//!   its `Index`.
//! - Does not detect duplicate additions or a URI both removed and added in the
//!   same request (removal runs first, then the addition is appended).
//! - Does not verify persistence: it delegates to
//!   `UpdateWorkSpaceFoldersAndNotify`.
use tonic::{Response, Status};

use Vine::Generated::{Empty, UpdateWorkSpaceFoldersRequest};

use crate::{
	ApplicationState::{
		DTO::WorkSpaceFolderStateDTO::WorkSpaceFolderStateDTO,
		State::WorkspaceState::WorkSpaceDelta::UpdateWorkSpaceFoldersAndNotify,
	},
	RPC::CocoonService::CocoonServiceImpl,
	dev_log,
};

/// Applies folder removals and additions and notifies the workspace.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:UpdateWorkSpaceFoldersRequest,
) -> Result<Response<Empty>, Status> {

	dev_log!(
		"cocoon",

		"[CocoonService] Updating workspace: {} additions, {} removals",

		Request.additions.len(),

		Request.removals.len()
	);

	for Addition in &Request.additions {
		dev_log!(
			"cocoon",

			"[CocoonService] Adding workspace folder: {} ({})",

			Addition.name,

			Addition.uri.as_ref().map(|U| &U.value).unwrap_or(&"?".to_string())
		);
	}

	for Removal in &Request.removals {
		dev_log!(
			"cocoon",

			"[CocoonService] Removing workspace folder: {}",

			Removal.uri.as_ref().map(|U| &U.value).unwrap_or(&"?".to_string())
		);
	}

	{
		let mut Folders = Service
			.Environment
			.ApplicationState
			.Workspace
			.GetWorkSpaceFolders();

		let RemovalURIs:Vec<String> = Request
			.removals
			.iter()
			.filter_map(|F| F.uri.as_ref().map(|U| U.value.clone()))
			.collect();

		Folders.retain(|F| !RemovalURIs.contains(&F.URI.to_string()));

		let ExistingCount = Folders.len();

		for (Index, Addition) in Request.additions.iter().enumerate() {
			match url::Url::parse(
				Addition.uri.as_ref().map(|U| U.value.as_str()).unwrap_or(""),
			) {
				Ok(Parsed) => {
					match WorkSpaceFolderStateDTO::New(
						Parsed,

						Addition.name.clone(),

						ExistingCount + Index,
					) {
						Ok(DTO) => {
							Folders.push(DTO);
						},

						Err(_) => {},
					}
				},

				Err(_) => {},
			}
		}

		UpdateWorkSpaceFoldersAndNotify(
			&Service.Environment.ApplicationState.Workspace,

			Folders,
		);
	}

	Ok(Response::new(Empty {}))
}
