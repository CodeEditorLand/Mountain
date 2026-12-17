//! # Mountain::RPC::CocoonService::Workspace::SaveAll
//!
//! ## What this is
//!
//! Saves every dirty editor (optionally including untitled) via
//! `sky://editor/saveAll` with `{includeUntitled}`.
//!
//! ## What it refuses
//!
//! - Emission failure: returns `Status::internal` with `"editor.saveAll: …"`.
use serde_json::json;
use tauri::Emitter;
use tonic::{Response, Status};
use ::Vine::Generated::{SaveAllRequest, SaveAllResponse};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:SaveAllRequest,
) -> Result<Response<SaveAllResponse>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] save_all: includeUntitled={}",
		Request.include_untitled
	);

	match Service.environment.ApplicationHandle.emit(
		"sky://editor/saveAll",
		json!({ "includeUntitled": Request.include_untitled }),
	) {
		Ok(()) => Ok(Response::new(SaveAllResponse { success:true })),

		Err(Error) => {
			Err(tonic::Status::internal(format!("editor.saveAll: {}", Error)))
		},
	}
}
