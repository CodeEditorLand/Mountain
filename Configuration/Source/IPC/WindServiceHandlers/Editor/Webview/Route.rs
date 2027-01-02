//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Webview::Route::Fn: dispatches one `webview:*` command, or `None` for an unknown command

/// Dispatches one `webview:*` command, or `None` for an unknown command.
pub fn Fn(
	ApplicationHandle: &AppHandle<Wry>,

	Command: &str,

	Arguments: &[Value],
) -> Option<Result<Value, String>> {
	if let Some(Handled) = super::State_Route::Fn(Command, Arguments) {
		return Some(Handled);
	}

	match Command {
		"webview:findInFrame" | "webview:stopFindInFrame" => {
			let (Event, Payload) =
				super::super::Events::Event_Of::Fn(Command, Arguments)?;

			match ApplicationHandle.emit(Event, &Payload) {
				Ok(_) => {
					dev_log!(
						"webview-verbose",
						"[Webview] forwarded {}",
						Command
					);

					Some(Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Webview:Forwarded",
						),
					))
				},

				Err(Error) => {
					Some(Err(format!("{} emit failed: {}", Command, Error)))
				},
			}
		},

		"webview:onFoundInFrame" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"Webview:EventAck",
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
