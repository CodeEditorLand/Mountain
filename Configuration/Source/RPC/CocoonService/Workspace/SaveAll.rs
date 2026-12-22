//! # LibraryMountain::RPC::CocoonService::Workspace::SaveAll: save all documents
//!
//! ## Contract
//!
//! - `Fn(Service, Request) -> Result<Response<SaveAllResponse>, Status>`: emits
//!   `sky://editor/saveAll` with `{includeUntitled}` and returns `success:
//!   true` when the event is emitted.
//! - Refuses an emission failure with `Status::internal` prefixed
//!   `editor.saveAll:` (mechanism: `match` + `Status::internal`).
//!
//! ## Limits
//!
//! - Does not guarantee any editor was saved: it only emits the event.
//! - Does not report which documents were dirty or saved.
use serde_json::json;

use tauri::Emitter;

use tonic::{Response, Status};

use Vine::Generated::{SaveAllRequest, SaveAllResponse};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Emits `sky://editor/saveAll` with the request's `includeUntitled` flag.
///
/// # Errors
///
/// Returns `Status::internal` prefixed `editor.saveAll:` when the event cannot
/// be emitted.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:SaveAllRequest,
) -> Result<Response<SaveAllResponse>, Status> {

	dev_log!(
		"cocoon",

		"[CocoonService] save_all: includeUntitled={}",

		Request.include_untitled
	);

	match Service.Environment.ApplicationHandle.emit(
		"sky://editor/saveAll",

		json!({ "includeUntitled": Request.include_untitled }),
	) {
		Ok(()) => Ok(Response::new(SaveAllResponse { success:true })),

		Err(Error) => {
			Err(tonic::Status::internal(format!("editor.saveAll: {}", Error)))
		},
	}
}
