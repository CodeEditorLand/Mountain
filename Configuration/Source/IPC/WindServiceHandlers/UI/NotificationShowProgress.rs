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
//!
//! Implementation detail: `NewID` is read by `Fn` alone, so it lives here
//! rather than at its own address.

use serde_json::{Value, json};
use tauri::{AppHandle, Emitter};
use CommonLibrary::IPC::SkyEvent;

use crate::IPC::WindServiceHandlers::Utilities::JSONValueHelpers::{
	ArgBool,
	ArgString,
};

fn NewID() -> String {
	use std::sync::atomic::{AtomicU64, Ordering};

	static Sequence:AtomicU64 = AtomicU64::new(1);

	format!("progress-{}", Sequence.fetch_add(1, Ordering::Relaxed))
}

pub async fn Fn(
	ApplicationHandle:AppHandle,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let Title = ArgString(&Arguments, 0);

	let Cancellable = ArgBool(&Arguments, 1);

	let ID = NewID();

	let _ = ApplicationHandle.emit(
		SkyEvent::Enum::NotificationProgressBegin.AsStr(),
		json!({
			"id": ID,
			"title": Title,
			"cancellable": Cancellable,
		}),
	);

	Ok(json!(ID))
}
