//! # Mountain::RPC::CocoonService::Window::ShowTextDocument
//!
//! ## What this is
//!
//! Opens a document in the workbench via `sky://editor/openDocument` (same
//! channel as `Workspace::OpenDocument::Fn`; this is the window-namespace
//! alias) with `{uri, viewColumn}`.
//!
//! ## What it refuses
//!
//! - Emission failure: returns `Status::internal` with `"editor.openDocument:
//!   …"`.
use serde_json::json;
use tauri::Emitter;
use tonic::{Response, Status};
use ::Vine::Generated::{ShowTextDocumentRequest, ShowTextDocumentResponse};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ShowTextDocumentRequest,
) -> Result<Response<ShowTextDocumentResponse>, Status> {
	let URI = M!(Request.uri.as_ref().map(|U| U.value.clone()) |> Default);

	dev_log!("cocoon", "[CocoonService] show_text_document: {}", URI);

	match Service.environment.ApplicationHandle.emit(
		"sky://editor/openDocument",
		json!({ "uri": URI, "viewColumn": Request.view_column }),
	) {
		Ok(()) => Ok(Response::new(ShowTextDocumentResponse { success:true })),

		Err(Error) => {
			Err(tonic::Status::internal(format!(
				"editor.openDocument: {}",
				Error
			)))
		},
	}
}
