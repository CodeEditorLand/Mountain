//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Webview::State_Route::Fn: State_Route

/// Handles the `webview` state commands (no `AppHandle` required).
pub(crate) fn Fn(
	Command:&str,

	Arguments:&[Value],
) -> Option<Result<Value, String>> {

	match Command {
		"webview:setIgnoreMenuShortcuts" => {
			super::super::Flags::Ignore_Menu_Shortcuts_Flag::Const.store(
				Arguments.first().and_then(Value::as_bool).unwrap_or(false),

				Ordering::Relaxed,
			);

			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"Webview:MenuShortcuts",
				),
			))
		},

		"webview:setContextMenuVisible" => {
			super::super::Flags::Context_Menu_Visible_Flag::Const.store(
				Arguments.first().and_then(Value::as_bool).unwrap_or(false),

				Ordering::Relaxed,
			);

			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"Webview:ContextMenu",
				),
			))
		},

		"webview:showReference" => {
			if let Ok(mut Guard) =
				super::super::Flags::Reference_State::Fn().lock()

			{
				*Guard = Arguments.first().cloned();
			}

			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"Webview:ReferenceShown",
				),
			))
		},

		"webview:hideReference" => {
			if let Ok(mut Guard) =
				super::super::Flags::Reference_State::Fn().lock()

			{
				*Guard = None;
			}

			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"Webview:ReferenceHidden",
				),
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
