//! Mountain → Cocoon initialization payload (workspace folders +
//! configuration). Stores parsed folders into `ApplicationState.Workspace`
//! so the rest of the boot path sees them.
use tonic::{Response, Status};
use ::Vine::Generated::{Empty, InitExtensionHostRequest};

use crate::{
	ApplicationState::DTO::WorkSpaceFolderStateDTO::WorkSpaceFolderStateDTO,
	RPC::CocoonService::CocoonServiceImpl,
	dev_log,
};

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
			let URI = F.uri.as_ref().map(|U| U.value.as_str()).unwrap_or("");

			url::Url::parse(URI).ok().and_then(|Parsed| {
				WorkSpaceFolderStateDTO::New(Parsed, F.name.clone(), Index).ok()
			})
		})
		.collect();

	if !Folders.is_empty() {
		Service
			.environment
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
