//! Wire method: `notification:endProgress`.

use serde_json::{Value, json};
use tauri::{AppHandle, Emitter};
use CommonLibrary::IPC::SkyEvent;

use crate::IPC::WindServiceHandlers::Utilities::JSONValueHelpers::arg_string;

pub async fn Fn(
	ApplicationHandle:AppHandle,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let ID = arg_string(&Arguments, 0);

	let _ = ApplicationHandle.emit(
		SkyEvent::Enum::NotificationProgressEnd.AsStr(),
		json!({ "id": ID }),
	);

	Ok(Value::Null)
}
