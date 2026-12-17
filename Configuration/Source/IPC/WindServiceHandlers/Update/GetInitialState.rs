//! # Mountain::IPC::WindServiceHandlers::Update::GetInitialState
//!
//! ## What this is
//!
//! Wire method `update:_getInitialState`: returns `{ type: "idle",
//! updateType: 0 }` so the workbench renders "up to date".
//!
//! ## What it refuses
//!
//! - Any real update state: always the idle shape.

use serde_json::{Value, json};

pub async fn Fn() -> Result<Value, String> {
	dev_log!("update", "update:_getInitialState");

	Ok(json!({ "type": "idle", "updateType": 0 }))
}
