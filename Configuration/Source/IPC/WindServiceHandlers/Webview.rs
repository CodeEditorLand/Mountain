//! # Mountain::IPC::WindServiceHandlers::Webview: main-process webview channel
//!
//! ## Contract
//!
//! - `Route(ApplicationHandle: &AppHandle<Wry>, Command: &str, Arguments:
//!   &[Value]) -> Option<Result<Value, String>>`: dispatches the `webview`
//!   channel commands the vanilla workbench calls on the main process:
//!   - `webview:findInFrame`: forwards `(target, id, value, options)` to the
//!     renderer as the `sky://webview/findInFrame` Tauri event and acks;
//!   - `webview:stopFindInFrame`: forwards `(target, id, keepSelection)` as
//!     `sky://webview/stopFindInFrame` and acks;
//!   - `webview:onFoundInFrame`: result-subscription ack (`Webview:EventAck`);
//!     matches arrive through `ChannelServer::Publish("webview",
//!     "onFoundInFrame", { matches })`;
//!   - any other `webview:*` command returns `None`.
//! - `Event_Of(Command, Arguments) -> Option<(&'static str, Value)>`: builds
//!   the event name and payload for a forwarded command (pure; tested inline).
//! - `MUST` emit before acking so the renderer sees the request in order.
//! - Refuses an emit failure by returning `Err("<command> emit failed: ...")`.
//!
//! ## Limits
//!
//! - Mountain has no main-process webview guest: the renderer bridge performs
//!   the find-in-frame search; Mountain only forwards the request.
//! - `onFoundInFrame` events only fire when something publishes them
//!   (`ChannelServer::Publish`), i.e. after the renderer reports matches.

use serde_json::{Value, json};

use tauri::{AppHandle, Emitter, Wry};

use crate::dev_log;

/// Event name for a forwarded find-in-frame request.
pub(crate) const FindInFrame_Event:&str = "sky://webview/findInFrame";

/// Event name for a forwarded stop-find-in-frame request.
pub(crate) const StopFindInFrame_Event:&str = "sky://webview/stopFindInFrame";

/// Builds the event name and payload for a forwarded `webview:*` command.
pub(crate) fn Event_Of(
	Command:&str,

	Arguments:&[Value],
) -> Option<(&'static str, Value)> {

	match Command {
		"webview:findInFrame" => {
			Some((
				FindInFrame_Event,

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
				StopFindInFrame_Event,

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

/// Dispatches one `webview:*` command, or `None` for an unknown command.
pub fn Route(
	ApplicationHandle:&AppHandle<Wry>,

	Command:&str,

	Arguments:&[Value],
) -> Option<Result<Value, String>> {

	match Command {
		"webview:findInFrame" | "webview:stopFindInFrame" => {
			let (Event, Payload) = Event_Of(Command, Arguments)?;

			match ApplicationHandle.emit(Event, &Payload) {
				Ok(_) => {
					dev_log!(
						"webview-verbose",

						"[Webview] forwarded {}",

						Command
					);

					Some(Store::Discard::Ack(Store::Discard::Reason::New(
						"Webview:Forwarded",
					)))
				},

				Err(Error) => {
					Some(Err(format!("{} emit failed: {}", Command, Error)))
				},
			}
		},

		"webview:onFoundInFrame" => {
			Some(Store::Discard::Ack(Store::Discard::Reason::New(
				"Webview:EventAck",
			)))
		},

		_ => None,
	}
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn Event_Of_Builds_Find_Payloads() {
		let (Event, Payload) = Event_Of(
			"webview:findInFrame",

			&[
				json!("target-1"),

				json!("view-2"),

				json!("hello"),

				json!({ "matchCase": true }),
			],
		)
		.expect("find event");

		assert_eq!(Event, FindInFrame_Event);

		assert_eq!(Payload["target"], json!("target-1"));

		assert_eq!(Payload["id"], json!("view-2"));

		assert_eq!(Payload["value"], json!("hello"));

		assert_eq!(Payload["options"]["matchCase"], json!(true));

		let (Event, Payload) = Event_Of(
			"webview:stopFindInFrame",

			&[
				json!("target-1"),

				json!("view-2"),

				json!({ "keepSelection": true }),
			],
		)
		.expect("stop event");

		assert_eq!(Event, StopFindInFrame_Event);

		assert_eq!(Payload["keepSelection"], json!(true));

		assert!(Event_Of("webview:other", &[]).is_none());
	}
}
