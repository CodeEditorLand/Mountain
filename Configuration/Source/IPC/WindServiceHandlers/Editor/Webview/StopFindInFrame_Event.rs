//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Webview::StopFindInFrame_Event::Const: StopFindInFrame_Event
//!

use std::sync::{
	Mutex,
	OnceLock,
	atomic::{AtomicBool, Ordering},
};

use serde_json::{Value, json};

use tauri::{AppHandle, Emitter, Wry};

use crate::dev_log;

/// Event name for a forwarded stop-find-in-frame request.
pub(crate) const Const:&str = "sky://webview/stopFindInFrame";
