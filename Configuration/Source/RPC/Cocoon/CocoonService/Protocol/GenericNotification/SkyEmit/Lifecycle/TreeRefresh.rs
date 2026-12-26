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
//! - Ignores the result of `emit_to`; a failed emit is not reported.

/// Refresh a tree view through `sky://tree-view/refresh`.
pub fn Fn(Params:Value, Environment:&MountainEnvironment) {

	let _ = Environment.ApplicationHandle.emit_to(
		"main",

		"sky://tree-view/refresh",

		&Params,
	);
}

use serde_json::Value;

use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;
