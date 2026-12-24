//! # LibraryMountain::Environment::Interface::WebviewProvider::Messaging::Post::SplitWebviewMessage: leaf

use std::collections::HashMap;
use Common::{Error::Common as Error_Common, IPC::SkyEvent};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::{Emitter, Listener, Manager};
use uuid::Uuid;
use super::super::super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::dev_log;
/// Splits a legacy `{ message, buffers | transfer | arrayBuffers }` wrapper
/// into the inner message and its buffer list so Sky's webview bridge can
/// revive binary payloads. A raw byte array is base64-encoded into a
/// one-element buffer list. The emitted JSON keeps the `WebviewMessage`
/// envelope fields and adds the canonical `{ handle, message, buffers }` keys
/// the Sky handler reads.
pub(in crate::Environment::Interface::WebviewProvider::Support::Messaging) fn Fn(Message:Value) -> (Value, Value) {
	if let Value::Object(Object) = &Message {
		if Object.contains_key("message") {
			let Buffers = Object
				.get("buffers")
				.or_else(|| Object.get("transfer"))
				.or_else(|| Object.get("arrayBuffers"))
				.cloned();

			if let Some(Buffers) = Buffers {
				return (
					Object.get("message").cloned().unwrap_or(Value::Null),
					Buffers,
				);
			}
		}
	}

	if let Value::Array(Items) = &Message {
		let IsByteArray = !Items.is_empty()
			&& Items
				.iter()
				.all(|Item| Item.as_u64().map(|N| N <= 255).unwrap_or(false));

		if IsByteArray {
			let Bytes:Vec<u8> = Items
				.iter()
				.filter_map(|Item| Item.as_u64().map(|N| N as u8))
				.collect();

			return (Value::Null, serde_json::json!([STANDARD.encode(Bytes)]));
		}
	}

	(Message, Value::Array(Vec::new()))
}
