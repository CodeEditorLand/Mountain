//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Webview::Event_Of::Fn: Event_Of
//!

/// Builds the event name and payload for a forwarded `webview:*` command.
pub(crate) fn Fn(
	Command:&str,

	Arguments:&[Value],
) -> Option<(&'static str, Value)> {
	match Command {
		"webview:findInFrame" => {
			Some((
				super::FindInFrame_Event::Const,
				json!({
					"id": Arguments.get(1).cloned().unwrap_or(Value::Null),
					"options": Arguments.get(3).cloned().unwrap_or(Value::Null),
					"target": Arguments.first().cloned().unwrap_or(Value::Null),
					"value": Arguments.get(2).cloned().unwrap_or(Value::Null),
				}),
			))
		},

		"webview:stopFindInFrame" => {
			let Options = Arguments.get(2).cloned().unwrap_or(Value::Null);

			Some((
				super::StopFindInFrame_Event::Const,
				json!({
					"id": Arguments.get(1).cloned().unwrap_or(Value::Null),
					"keepSelection": Options
						.get("keepSelection")
						.and_then(Value::as_bool)
						.unwrap_or(false),
					"target": Arguments.first().cloned().unwrap_or(Value::Null),
				}),
			))
		},

		_ => None,
	}
}

use std::sync::{
	Mutex,
	OnceLock,
	atomic::{AtomicBool, Ordering},
};

use serde_json::{Value, json};

use tauri::{AppHandle, Emitter, Wry};

use crate::dev_log;
