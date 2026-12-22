//! # LibraryMountain::IPC::WindServiceHandlers::Webview: main-process webview channel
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
//!   - `webview:setIgnoreMenuShortcuts(flag)`: stores the process-local
//!     `Ignore_Menu_Shortcuts` flag and acks `Webview:MenuShortcuts`;
//!   - `webview:setContextMenuVisible(flag)`: stores `Context_Menu_Visible` and
//!     acks `Webview:ContextMenu`;
//!   - `webview:showReference(payload)` / `webview:hideReference()`: stores /
//!     clears the process-local reference payload and acks
//!     `Webview:ReferenceShown` / `Webview:ReferenceHidden`;
//!   - any other `webview:*` command returns `None`.
//! - `Ignore_Menu_Shortcuts()`, `Context_Menu_Visible()`, `Reference()`: read
//!   the stored state (used by the inline test and window code).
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
//! - The UI flags are process-local and not pushed to the renderer; the
//!   renderer owns the actual menu/context-menu/reference presentation.

use std::sync::{
	Mutex,
	OnceLock,
	atomic::{AtomicBool, Ordering},
};

use serde_json::{Value, json};

use tauri::{AppHandle, Emitter, Wry};

use crate::dev_log;

/// Process-local "ignore menu shortcuts" flag.
static Ignore_Menu_Shortcuts_Flag:AtomicBool = AtomicBool::new(false);

/// Process-local "context menu visible" flag.
static Context_Menu_Visible_Flag:AtomicBool = AtomicBool::new(false);

/// Process-local last shown reference payload.
fn Reference_State() -> &'static Mutex<Option<Value>> {

	static Reference:OnceLock<Mutex<Option<Value>>> = OnceLock::new();

	Reference.get_or_init(|| Mutex::new(None))
}

/// Reads the stored `Ignore_Menu_Shortcuts` flag.
pub fn Ignore_Menu_Shortcuts() -> bool {

	Ignore_Menu_Shortcuts_Flag.load(Ordering::Relaxed)
}

/// Reads the stored `Context_Menu_Visible` flag.
pub fn Context_Menu_Visible() -> bool {

	Context_Menu_Visible_Flag.load(Ordering::Relaxed)
}

/// Reads the stored reference payload.
pub fn Reference() -> Option<Value> {

	Reference_State().lock().ok().and_then(|Guard| Guard.clone())
}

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

/// Handles the `webview` state commands (no `AppHandle` required).
pub(crate) fn State_Route(
	Command:&str,

	Arguments:&[Value],
) -> Option<Result<Value, String>> {

	match Command {
		"webview:setIgnoreMenuShortcuts" => {
			Ignore_Menu_Shortcuts_Flag.store(
				Arguments.first().and_then(Value::as_bool).unwrap_or(false),

				Ordering::Relaxed,
			);

			Some(Store::Discard::Ack(Store::Discard::Reason::New(
				"Webview:MenuShortcuts",
			)))
		},

		"webview:setContextMenuVisible" => {
			Context_Menu_Visible_Flag.store(
				Arguments.first().and_then(Value::as_bool).unwrap_or(false),

				Ordering::Relaxed,
			);

			Some(Store::Discard::Ack(Store::Discard::Reason::New(
				"Webview:ContextMenu",
			)))
		},

		"webview:showReference" => {
			if let Ok(mut Guard) = Reference_State().lock() {
				*Guard = Arguments.first().cloned();
			}

			Some(Store::Discard::Ack(Store::Discard::Reason::New(
				"Webview:ReferenceShown",
			)))
		},

		"webview:hideReference" => {
			if let Ok(mut Guard) = Reference_State().lock() {
				*Guard = None;
			}

			Some(Store::Discard::Ack(Store::Discard::Reason::New(
				"Webview:ReferenceHidden",
			)))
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

	if let Some(Handled) = State_Route(Command, Arguments) {
		return Some(Handled);
	}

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

	#[test]
	fn State_Route_Stores_Menu_Context_And_Reference_Flags() {
		State_Route("webview:setIgnoreMenuShortcuts", &[json!(true)])
			.expect("menu arm")
			.expect("menu ok");

		assert!(Ignore_Menu_Shortcuts());

		State_Route("webview:setContextMenuVisible", &[json!(true)])
			.expect("context arm")
			.expect("context ok");

		assert!(Context_Menu_Visible());

		State_Route("webview:showReference", &[json!({ "id": "ref-1" })])
			.expect("show arm")
			.expect("show ok");

		assert_eq!(
			Reference().and_then(|Ref_| Ref_.get("id").cloned()),

			Some(json!("ref-1"))
		);

		State_Route("webview:hideReference", &[])
			.expect("hide arm")
			.expect("hide ok");

		assert!(Reference().is_none());

		State_Route("webview:setIgnoreMenuShortcuts", &[json!(false)])
			.expect("menu arm")
			.expect("menu ok");

		State_Route("webview:setContextMenuVisible", &[json!(false)])
			.expect("context arm")
			.expect("context ok");

		assert!(!Ignore_Menu_Shortcuts());

		assert!(!Context_Menu_Visible());

		assert!(State_Route("webview:other", &[]).is_none());
	}
}
