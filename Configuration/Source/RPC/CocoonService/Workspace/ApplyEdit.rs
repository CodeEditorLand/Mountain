//! # LibraryMountain::RPC::CocoonService::Workspace::ApplyEdit: apply text edits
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
//! - `Fn(Service, Request) -> Result<Response<ApplyEditResponse>, Status>`:
//!   emits `sky://editor/applyEdits` with `{edits, uri}`, each edit carrying
//!   `newText` and a `range` of `start`/`end` `{character, line}` positions,
//!   and returns `success: true`.
//! - `MUST` render an absent URI as the empty string (mechanism: `M!` with
//!   `Default`) and an absent range, start or end as `null` (mechanism:
//!   `and_then` + `map`).
//! - Refuses an emission failure with `Status::internal` prefixed
//!   `editor.applyEdits:` (mechanism: `match` + `Status::internal`).
//!
//! ## Limits
//!
//! - Does not guarantee the edits were applied: it only emits the event.
//! - Does not reject an empty edit list: zero edits are emitted as `edits: []`.
use serde_json::json;
use tauri::Emitter;
use tonic::{Response, Status};
use Vine::Generated::{ApplyEditRequest, ApplyEditResponse};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Emits `sky://editor/applyEdits` for the requested document edits.
///
/// # Errors
///
/// Returns `Status::internal` prefixed `editor.applyEdits:` when the event
/// cannot be emitted.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ApplyEditRequest,
) -> Result<Response<ApplyEditResponse>, Status> {
	let URI = M!(Request.uri.as_ref().map(|U| U.value.clone()) |> Default);

	dev_log!(
		"cocoon",
		"[CocoonService] apply_edit: uri={} edits={}",
		URI,
		Request.edits.len()
	);

	let EditsJSON:Vec<serde_json::Value> = Request
		.edits
		.iter()
		.map(|E| {
			json!({
				"newText": E.new_text,
				"range": {
					"end": E.range.as_ref().and_then(|R| R.end.as_ref()).map(|P| {
						json!({ "character": P.character, "line": P.line })
					}),
					"start": E.range.as_ref().and_then(|R| R.start.as_ref()).map(|P| {
						json!({ "character": P.character, "line": P.line })
					}),
				},
			})
		})
		.collect();

	match Service.Environment.ApplicationHandle.emit(
		"sky://editor/applyEdits",
		json!({ "edits": EditsJSON, "uri": URI }),
	) {
		Ok(()) => Ok(Response::new(ApplyEditResponse { success:true })),

		Err(Error) => {
			Err(tonic::Status::internal(format!(
				"editor.applyEdits: {}",
				Error
			)))
		},
	}
}
