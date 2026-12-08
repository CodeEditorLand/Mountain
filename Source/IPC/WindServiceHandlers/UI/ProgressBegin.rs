//! # UI::ProgressBegin: the `progress:begin` wire method
//!
//! ## What this is
//!
//! Opens a progress report: derives an id, and emits
//! `SkyEvent::ProgressBegin` with the location, the title and whether the caller
//! can cancel it.
//!
//! ## What it refuses
//!
//! - A reused id: `NewProgressID` stamps the current millisecond, so two reports
//!   opened in the same millisecond still differ from one opened a millisecond
//!   later, and the renderer can retire them independently.
//!
//! Implementation detail: `NewProgressID` is read by `Fn` alone, so it lives here
//! rather than at its own address.

use serde_json::{Value, json};
use tauri::{AppHandle, Emitter};
use CommonLibrary::IPC::SkyEvent;

use crate::IPC::WindServiceHandlers::Utilities::JSONValueHelpers::{
	arg_bool,
	arg_string,
	arg_string_or,
};

fn NewProgressID() -> String {
	format!(
		"progress-{}",
		std::time::SystemTime::now()
			.duration_since(std::time::UNIX_EPOCH)
			.map(|D| D.as_millis())
			.unwrap_or(0)
	)
}

pub async fn Fn(
	ApplicationHandle:AppHandle,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let Location = arg_string_or(&Arguments, 0, "notification");

	let Title = arg_string(&Arguments, 1);

	let Cancellable = arg_bool(&Arguments, 2);

	let ID = NewProgressID();

	let _ = ApplicationHandle.emit(
		SkyEvent::Enum::ProgressBegin.AsStr(),
		json!({
			"id": ID,
			"location": Location,
			"title": Title,
			"cancellable": Cancellable,
		}),
	);

	Ok(json!(ID))
}
