//! Open a document in the workbench via `sky://editor/openDocument`.
use FactoryMacro::T;
use serde_json::json;
use tauri::Emitter;
use tonic::{Response, Status};
use ::Vine::Generated::{OpenDocumentRequest, OpenDocumentResponse};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:OpenDocumentRequest,
) -> Result<Response<OpenDocumentResponse>, Status> {
	let URI = T!(Request.uri.as_ref().map(|U| U.value.clone()) |> Default);

	dev_log!("cocoon", "[CocoonService] open_document: {}", URI);

	match Service.environment.ApplicationHandle.emit(
		"sky://editor/openDocument",
		json!({ "uri": URI, "viewColumn": Request.view_column }),
	) {
		Ok(()) => Ok(Response::new(OpenDocumentResponse { success:true })),

		Err(Error) => {
			Err(tonic::Status::internal(format!(
				"editor.openDocument: {}",
				Error
			)))
		},
	}
}
