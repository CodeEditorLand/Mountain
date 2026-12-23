//! # LibraryMountain::RPC::CocoonService::Workspace::OpenDocument: open a document
//!
//! ## Legacy
//!
//! - Unreachable typed gRPC handler: `CocoonService` in `Vine.proto` exposes
//!   only the four generic RPCs (`ProcessMountainRequest`,
//!   `SendMountainNotification`, `CancelOperation` and
//!   `OpenChannelFromMountain`) and `CocoonService.rs` implements only those,
//!   so no live path calls this module. Retained as legacy reference until
//!   removal; its `sky://` emit is excluded from `SkyChannels.ts` `EmittedFrom`
//!   because `Derive::SkyChannel::Extract` skips `//! ## Legacy` modules.
//!
//! ## Contract
//!
//! - `Fn(Service, Request) -> Result<Response<OpenDocumentResponse>, Status>`:
//!   emits `sky://editor/openDocument` with `{uri, viewColumn}` and returns
//!   `success: true` when the event is emitted.
//! - `MUST` render an absent URI as the empty string (mechanism: `M!` with
//!   `Default`).
//! - Refuses an emission failure with `Status::internal` prefixed
//!   `editor.openDocument:` (mechanism: `match` + `Status::internal`).
//!
//! ## Limits
//!
//! - Does not guarantee the workbench opened the document: it only emits the
//!   event.
//! - Does not validate or resolve the URI beyond defaulting it.
use serde_json::json;
use tauri::Emitter;
use tonic::{Response, Status};
use Vine::Generated::{OpenDocumentRequest, OpenDocumentResponse};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Emits `sky://editor/openDocument` for the requested URI and view column.
///
/// # Errors
///
/// Returns `Status::internal` prefixed `editor.openDocument:` when the event
/// cannot be emitted.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:OpenDocumentRequest,
) -> Result<Response<OpenDocumentResponse>, Status> {
	let URI = M!(Request.uri.as_ref().map(|U| U.value.clone()) |> Default);

	dev_log!("cocoon", "[CocoonService] open_document: {}", URI);

	match Service.Environment.ApplicationHandle.emit(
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
