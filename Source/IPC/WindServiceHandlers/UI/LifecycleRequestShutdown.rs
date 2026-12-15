//! Wire method: `lifecycle:requestShutdown`.

use serde_json::Value;
use tauri::AppHandle;

pub async fn Fn(ApplicationHandle:AppHandle) -> Result<Value, String> {
	crate::Binary::Shutdown::Exit::Fn(
		&ApplicationHandle,
		"LifecycleShutdown",
		0,
	);

	Ok(Value::Null)
}
