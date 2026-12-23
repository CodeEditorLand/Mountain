//! # LibraryMountain::RPC::CocoonService::Window::ShowTextDocument: open a document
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
//! - `Fn(Service, Request) -> Result<Response<ShowTextDocumentResponse>,
//!   Status>`: emits `sky://window/showTextDocument` with `{uri, viewColumn,
//!   preserveFocus}` and returns `success: true` when the event is emitted.
//! - `MUST` map the proto `ViewColumn` enum to the 1-based workbench view
//!   column (`VIEW_COLUMN_ONE` = 2 -> `1`, ..., `VIEW_COLUMN_NINE` = 10 -> `9`;
//!   `VIEW_COLUMN_UNDEFINED` and `VIEW_COLUMN_ACTIVE` -> `null`) (mechanism:
//!   `ViewColumnOf`).
//! - `MUST` forward `Request.preserve_focus` as `preserveFocus` (mechanism:
//!   `json!`).
//! - `MUST` render an absent URI as the empty string (mechanism: `M!` with
//!   `Default`).
//! - Refuses an emission failure with `Status::internal` prefixed
//!   `editor.openDocument:` (mechanism: `match` + `Status::internal`).
//!
//! ## Limits
//!
//! - Does not guarantee the workbench opened the document: it only emits the
//!   event, so the typed response cannot return the workbench editor id (the
//!   generic `showTextDocument` route is the one that round-trips an editor id
//!   back to the ext host).
//! - Selection and pin state are not part of `ShowTextDocumentRequest`.
use serde_json::json;
use tauri::Emitter;
use tonic::{Response, Status};
use Vine::Generated::{ShowTextDocumentRequest, ShowTextDocumentResponse};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Maps the proto `ViewColumn` enum to the 1-based workbench view column.
fn ViewColumnOf(Column:i32) -> Option<i64> {
	match Column {
		2..=10 => Some(i64::from(Column - 1)),

		_ => None,
	}
}

/// Emits `sky://window/showTextDocument` for the requested URI, view column and
/// focus flag.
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

	let ViewColumn = ViewColumnOf(Request.view_column);

	dev_log!("cocoon", "[CocoonService] show_text_document: {}", URI);

	match Service.Environment.ApplicationHandle.emit(
		"sky://window/showTextDocument",
		json!({
			"preserveFocus": Request.preserve_focus,
			"uri": URI,
			"viewColumn": ViewColumn,
		}),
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
