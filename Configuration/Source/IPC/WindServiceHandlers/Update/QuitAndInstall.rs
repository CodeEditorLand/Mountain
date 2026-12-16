//! Wire method: `update:quitAndInstall`.
//! No-op - Land has no update server.

use serde_json::Value;

pub async fn Fn() -> Result<Value, String> {
	dev_log!("update", "update:quitAndInstall");

	Ok(Value::Null)
}
