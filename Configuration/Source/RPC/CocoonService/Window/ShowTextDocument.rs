//! # LibraryMountain::RPC::CocoonService::Window::ShowTextDocument: open a document
//!
//! ## Contract
//!
//! - `Fn(Service, Request) -> Result<Response<ShowTextDocumentResponse>,
//!   Status>`: emits `sky://editor/openDocument` with `{uri, viewColumn}` and
//!   returns `success: true` when the event is emitted.
//! - `MUST` render an absent URI as the empty string (mechanism: `M!` with
//!   `Default`).
//! - Refuses an emission failure with `Status::internal` prefixed
//!   `editor.openDocument:` (mechanism: `match` + `Status::internal`).
//!
//! ## Limits
//!
//! - Does not guarantee the workbench opened the document: it only emits the
//!   event.
//! - Duplicates `Workspace::OpenDocument`: both emit
//!   `sky://editor/openDocument` with `{uri, viewColumn}`.
use serde_json::json;

use tauri::Emitter;

use tonic::{Response, Status};

use Vine::Generated::{ShowTextDocumentRequest, ShowTextDocumentResponse};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Emits `sky://editor/openDocument` for the requested URI and view column.
///
/// # Errors
///
/// Returns `Status::internal` prefixed `editor.openDocument:` when the event
/// cannot be emitted.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ShowTextDocumentRequest,
) -> Result<Response<ShowTextDocumentResponse>, Status> {

	let URI = M!(Request.uri.as_ref().map(|U| U.value.clone()) |> Default);

	dev_log!("cocoon", "[CocoonService] show_text_document: {}", URI);

	match Service.Environment.ApplicationHandle.emit(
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
