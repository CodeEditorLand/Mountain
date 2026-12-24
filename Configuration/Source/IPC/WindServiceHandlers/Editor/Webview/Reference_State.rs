//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Webview::Reference_State::Fn: Reference_State
//!

/// Process-local last shown reference payload.
pub(in super::super) fn Fn() -> &'static Mutex<Option<Value>> {
	static Reference:OnceLock<Mutex<Option<Value>>> = OnceLock::new();

	Reference.get_or_init(|| Mutex::new(None))
}

use std::sync::{
	Mutex,
	OnceLock,
	atomic::{AtomicBool, Ordering},
};

use serde_json::{Value, json};

use tauri::{AppHandle, Emitter, Wry};

use crate::dev_log;
