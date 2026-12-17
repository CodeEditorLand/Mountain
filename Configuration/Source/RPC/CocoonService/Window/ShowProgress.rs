//! # Mountain::RPC::CocoonService::Window::ShowProgress
//!
//! ## What this is
//!
//! Begins a progress notification: mints a millisecond handle and emits
//! `sky://progress/start` with `{handle, title, cancellable, location}`.
//!
//! ## What it refuses
//!
//! - Nothing locally: emission errors are ignored and the handle is still
//!   returned (clock skew yields `0`).
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::json;

use tauri::Emitter;

use tonic::{Response, Status};

use ::Vine::Generated::{ShowProgressRequest, ShowProgressResponse};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ShowProgressRequest,
) -> Result<Response<ShowProgressResponse>, Status> {

	dev_log!(
		"cocoon",

		"[CocoonService] show_progress: title={}",

		Request.title
	);

	let Handle = SystemTime::now()
		.duration_since(UNIX_EPOCH)
		.map(|D| D.as_millis() as u32)
		.unwrap_or(0);

	let _ = Service.environment.ApplicationHandle.emit(
		"sky://progress/start",

		json!({
			"handle": Handle,
			"title": Request.title,
			"cancellable": Request.cancellable,
			"location": Request.location,
		}),
	);

	Ok(Response::new(ShowProgressResponse { handle:Handle }))
}
