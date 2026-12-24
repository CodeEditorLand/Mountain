//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Webview::FindInFrame_Event::Const: FindInFrame_Event
//!

/// Event name for a forwarded find-in-frame request.
pub(crate) const Const:&str = "sky://webview/findInFrame";

use std::sync::{
	Mutex,
	OnceLock,
	atomic::{AtomicBool, Ordering},
};

use serde_json::{Value, json};

use tauri::{AppHandle, Emitter, Wry};

use crate::dev_log;
