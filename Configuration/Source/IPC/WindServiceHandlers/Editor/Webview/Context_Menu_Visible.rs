//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Webview::Context_Menu_Visible::Fn: Context_Menu_Visible
//!

use std::sync::{
	Mutex,
	OnceLock,
	atomic::{AtomicBool, Ordering},
};

use serde_json::{Value, json};

use tauri::{AppHandle, Emitter, Wry};

use crate::dev_log;

/// Reads the stored `Context_Menu_Visible` flag.
pub fn Fn() -> bool {
	super::Context_Menu_Visible_Flag::Const.load(Ordering::Relaxed)
}
