//! # LibraryMountain::IPC::WindServiceHandlers::UI::ProgressBegin: begin a progress report
//!
//! ## Contract
//!
//! - `Fn(<ApplicationHandle>, <Arguments>) -> Result<Value, String>`: handles
//!   wire method `progress:begin`; derives an id from the current millisecond,
//!   emits Sky `ProgressBegin` (`sky://progress/begin`) with `{ id, location,
//!   title, cancellable }` and returns the id as a JSON string.
//! - `MUST` read location from argument 0 (default `"notification"`), title
//!   from argument 1 and `cancellable` from argument 2 (default `false`)
//!   (mechanism: `ArgStringOr`/`ArgString`/`ArgBool`).
//! - `MUST` return the derived id even when the emit fails (mechanism: emit
//!   result discarded with `let _`).
//!
//! ## Limits
//!
//! - Two calls in the same millisecond mint the same id (`NewProgressID` stamps
//!   the wall clock); ids are not checked for uniqueness.
//! - A missing or non-string title becomes the empty string.
//! - Does not verify that an earlier progress item with the same id has ended.
//!
//! Implementation detail: `NewProgressID` is read by `Fn` alone, so it lives
//! here rather than at its own address.

use serde_json::{Value, json};

use tauri::{AppHandle, Emitter};

use Common::IPC::SkyEvent;

use crate::IPC::WindServiceHandlers::Utilities::JSONValueHelpers::{
	ArgBool,
	ArgString,
	ArgStringOr,
};

/// Returns `progress-<milliseconds since the UNIX epoch>`, using `0` when the
/// clock is before the epoch.
fn NewProgressID() -> String {

	format!(
		"progress-{}",

		std::time::SystemTime::now()
			.duration_since(std::time::UNIX_EPOCH)
			.map(|D| D.as_millis())
			.unwrap_or(0)
	)
}

/// Emits a progress-begin event and returns the derived id.
///
/// # Errors
///
/// Never returns `Err`.
pub async fn Fn(
	ApplicationHandle:AppHandle,

	Arguments:Vec<Value>,
) -> Result<Value, String> {

	let Location = ArgStringOr(&Arguments, 0, "notification");

	let Title = ArgString(&Arguments, 1);

	let Cancellable = ArgBool(&Arguments, 2);

	let ID = NewProgressID();

	let _ = ApplicationHandle.emit(
		SkyEvent::Enum::ProgressBegin.AsStr(),

		json!({
			"cancellable": Cancellable,
			"id": ID,
			"location": Location,
			"title": Title,
		}),
	);

	Ok(json!(ID))
}
