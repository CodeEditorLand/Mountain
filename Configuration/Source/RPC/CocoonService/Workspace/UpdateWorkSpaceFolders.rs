//! # Mountain::RPC::CocoonService::Workspace::UpdateWorkSpaceFolders
//!
//! ## What this is
//!
//! Applies folder additions/removals to `ApplicationState.Workspace`: removals
//! match by URI, additions are appended after the existing set so existing
//! indices stay stable, then `UpdateWorkSpaceFoldersAndNotify`.
//!
//! ## What it refuses
//!
//! - Unparseable addition URIs or DTO construction errors: that folder is
//!   skipped; still returns `Empty`.
use tonic::{Response, Status};
use ::Vine::Generated::{Empty, UpdateWorkSpaceFoldersRequest};

use crate::{
	ApplicationState::{
		DTO::WorkSpaceFolderStateDTO::WorkSpaceFolderStateDTO,
		State::WorkspaceState::WorkSpaceDelta::UpdateWorkSpaceFoldersAndNotify,
	},
	RPC::CocoonService::CocoonServiceImpl,
	dev_log,
};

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
			.environment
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
			let URI =
				Addition.uri.as_ref().map(|U| U.value.as_str()).unwrap_or("");

			match url::Url::parse(URI) {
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
			&Service.environment.ApplicationState.Workspace,
			Folders,
		);
	}

	Ok(Response::new(Empty {}))
}
