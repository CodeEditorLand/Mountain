//! # Mountain::IPC::WindServiceHandlers::NativeHost::ClipboardTriggerPaste
//!
//! ## What this is
//!
//! Wire method `nativeHost:triggerPaste`; Tauri 2.x has no direct paste API,
//! so callers fall through to the OS native paste shortcut.
//!
//! ## What it refuses
//!
//! - Direct paste: always returns `false`.

use serde_json::{Value, json};

pub async fn Fn(_Arguments:Vec<Value>) -> Result<Value, String> {
	Ok(json!(false))
}
