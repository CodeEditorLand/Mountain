//! Wire method: `notification:showProgress`.

use serde_json::{Value, json};
use tauri::{AppHandle, Emitter};
use CommonLibrary::IPC::SkyEvent;

use crate::IPC::WindServiceHandlers::Utilities::JSONValueHelpers::{
	arg_bool,
	arg_string,
};

fn NewID() -> String {
	use std::sync::atomic::{AtomicU64, Ordering};

	static SEQ:AtomicU64 = AtomicU64::new(1);

	format!("progress-{}", SEQ.fetch_add(1, Ordering::Relaxed))
}

pub async fn Fn(
	ApplicationHandle:AppHandle,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let Title = arg_string(&Arguments, 0);

	let Cancellable = arg_bool(&Arguments, 1);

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
