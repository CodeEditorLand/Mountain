//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Webview: main-process webview channel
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
//!
//! ## Categories
//!
//! - `Flags` groups the process-local flags and their accessors:
//!   `Ignore_Menu_Shortcuts_Flag`, `Context_Menu_Visible_Flag`,
//!   `Reference_State`, `Ignore_Menu_Shortcuts`, `Context_Menu_Visible` and
//!   `Reference`.
//! - `Events` groups the forwarded event constants and event builder:
//!   `FindInFrame_Event`, `StopFindInFrame_Event` and `Event_Of`.
//! - `Routing` groups state and command routing: `State_Route` and `Route`.
//!
//! All categories are public and re-exported at this root, so every original
//! path (`Webview::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

#[path = "Webview/Flags.rs"]
pub mod Flags;

#[path = "Webview/Events.rs"]
pub mod Events;

#[path = "Webview/Routing.rs"]
pub mod Routing;

#[cfg(test)]
mod Test {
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

	use serde_json::json;

	use super::{
		Context_Menu_Visible::Fn as Context_Menu_Visible,
		Context_Menu_Visible_Flag::Const as Context_Menu_Visible_Flag,
		Event_Of::Fn as Event_Of,
		FindInFrame_Event::Const as FindInFrame_Event,
		Ignore_Menu_Shortcuts::Fn as Ignore_Menu_Shortcuts,
		Ignore_Menu_Shortcuts_Flag::Const as Ignore_Menu_Shortcuts_Flag,
		Reference::Fn as Reference,
		Reference_State::Fn as Reference_State,
		Route::Fn as Route,
		State_Route::Fn as State_Route,
		StopFindInFrame_Event::Const as StopFindInFrame_Event,
	};
}

pub use Flags::*;

pub use Events::*;

pub use Routing::*;
