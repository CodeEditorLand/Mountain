//! # UI::NotificationShowProgress: the `notification:showProgress` wire method
//!
//! ## What this is
//!
//! Answers one renderer call by emitting a `sky://notification/progress-update`
//! carrying a fresh progress id, the title and whether the caller can cancel
//! it.
//!
//! ## What it refuses
//!
//! - A reused id: `NewID` draws from a monotonic counter, so two progress
//!   reports never collide and the renderer can retire them independently.

use serde_json::{Value, json};
use tauri::{AppHandle, Emitter};
use Common::IPC::SkyEvent;

use crate::IPC::WindServiceHandlers::Utilities::{
	JSONValueHelpers::{ArgBool, ArgString},
	NewID,
};

pub async fn Fn(
	ApplicationHandle:AppHandle,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let Title = ArgString(&Arguments, 0);

	let Cancellable = ArgBool(&Arguments, 1);

	let ID = NewID::Fn("progress");

	let _ = ApplicationHandle.emit(
		SkyEvent::Enum::NotificationProgressBegin.AsStr(),
		json!({
			"cancellable": Cancellable,
			"id": ID,
			"title": Title,
		}),
	);

	Ok(json!(ID))
}
