//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::SkyEmit::TreeRefresh: refresh a tree view
//!
//! ## Contract
//!
//! - `Fn(<Params>, <Environment>)`: emits `sky://tree-view/refresh` to `main`
//!   with `Params` unchanged.
//! - `MUST NOT` reshape or copy the payload (mechanism: `&Params` passed
//!   directly to `emit_to`).
//!
//! ## Limits
//!
//! - Does not validate the payload shape; the Sky bridge owns the refresh
//!   request.
//! - Ignores the result of `emit_to`; a failed emit is logged under `sky-emit`
//!   and is not reported to the caller.

/// Refresh a tree view through `sky://tree-view/refresh`.
pub fn Fn(Params:Value, Environment:&MountainEnvironment) {

	if let Err(Error) = Environment.ApplicationHandle.emit_to(
		"main",

		"sky://tree-view/refresh",

		&Params,
	) {
		crate::dev_log!(
			"sky-emit",

			"[SkyEmit] fail target=main channel={} error={}",

			"sky://tree-view/refresh",

			Error
		);
	}
}

use serde_json::Value;

use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;
