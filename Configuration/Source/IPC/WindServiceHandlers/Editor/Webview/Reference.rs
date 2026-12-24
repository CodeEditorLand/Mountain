//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Webview::Reference::Fn: Reference
//!

use std::sync::{
	Mutex,
	OnceLock,
	atomic::{AtomicBool, Ordering},
};

use serde_json::{Value, json};

use tauri::{AppHandle, Emitter, Wry};

use crate::dev_log;

/// Reads the stored reference payload.
pub fn Fn() -> Option<Value> {
	super::Reference_State::Fn().lock().ok().and_then(|Guard| Guard.clone())
}
