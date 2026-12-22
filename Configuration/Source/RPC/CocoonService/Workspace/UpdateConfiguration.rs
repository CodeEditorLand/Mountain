//! # LibraryMountain::RPC::CocoonService::Workspace::UpdateConfiguration: configuration change
//!
//! ## Contract
//!
//! - `Fn(Service, Request) -> Result<Response<Empty>, Status>`: emits
//!   `sky://configuration/changed` with `{changedKeys}` and returns an empty
//!   response.
//! - `MUST NOT` fail on an emission error: the `emit` result is discarded with
//!   `let _ =`.
//!
//! ## Limits
//!
//! - Does not guarantee the workbench refreshed: emission errors are ignored.
//! - Does not carry setting values, only the changed key names.
use serde_json::json;

use tauri::Emitter;

use tonic::{Response, Status};

use Vine::Generated::{Empty, UpdateConfigurationRequest};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Emits `sky://configuration/changed` with the changed key names.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:UpdateConfigurationRequest,
) -> Result<Response<Empty>, Status> {

	dev_log!(
		"cocoon",

		"[CocoonService] update_configuration: {} changed keys",

		Request.changed_keys.len()
	);

	let _ = Service.Environment.ApplicationHandle.emit(
		"sky://configuration/changed",

		json!({ "changedKeys": Request.changed_keys }),
	);

	Ok(Response::new(Empty {}))
}
