//! # Mountain::RPC::CocoonService::Workspace::ApplyEdit
//!
//! ## What this is
//!
//! Applies a sequence of text edits to a document via
//! `sky://editor/applyEdits`, each carrying `range` (start/end) and
//! `newText`; returns `{success: true}`.
//!
//! ## What it refuses
//!
//! - Emission failure: `Status::internal` with `"editor.applyEdits: …"`.
use serde_json::json;
use tauri::Emitter;
use tonic::{Response, Status};
use ::Vine::Generated::{ApplyEditRequest, ApplyEditResponse};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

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
				"range": {
					"start": E.range.as_ref().and_then(|R| R.start.as_ref()).map(|P| {
						json!({ "line": P.line, "character": P.character })
					}),
					"end": E.range.as_ref().and_then(|R| R.end.as_ref()).map(|P| {
						json!({ "line": P.line, "character": P.character })
					}),
				},
				"newText": E.new_text,
			})
		})
		.collect();

	match Service.environment.ApplicationHandle.emit(
		"sky://editor/applyEdits",
		json!({ "uri": URI, "edits": EditsJSON }),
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
