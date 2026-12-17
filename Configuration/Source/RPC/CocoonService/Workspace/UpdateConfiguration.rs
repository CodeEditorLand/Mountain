//! # Mountain::RPC::CocoonService::Workspace::UpdateConfiguration
//!
//! ## What this is
//!
//! Forwards a Cocoon-side configuration change to Sky on
//! `sky://configuration/changed` with `{changedKeys}` for workbench settings
//! refresh.
//!
//! ## What it refuses
//!
//! - Nothing locally: emission errors are ignored and `Empty` returned.
use serde_json::json;
use tauri::Emitter;
use tonic::{Response, Status};
use ::Vine::Generated::{Empty, UpdateConfigurationRequest};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:UpdateConfigurationRequest,
) -> Result<Response<Empty>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] update_configuration: {} changed keys",
		Request.changed_keys.len()
	);

	let _ = Service.environment.ApplicationHandle.emit(
		"sky://configuration/changed",
		json!({ "changedKeys": Request.changed_keys }),
	);

	Ok(Response::new(Empty {}))
}
