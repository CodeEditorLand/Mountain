//! # Mountain::IPC::WindServiceHandlers::NativeHost::ClipboardHas
//!
//! ## What this is
//!
//! Wire method `nativeHost:hasClipboard`.
//!
//! ## What it refuses
//!
//! - Real clipboard state: the handler currently always returns `false`.

use serde_json::{Value, json};

pub async fn Fn(_Arguments:Vec<Value>) -> Result<Value, String> {
	Ok(json!(false))
}
