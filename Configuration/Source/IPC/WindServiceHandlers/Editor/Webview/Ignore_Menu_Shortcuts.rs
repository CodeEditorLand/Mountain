//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Webview::Ignore_Menu_Shortcuts::Fn: Ignore_Menu_Shortcuts
//!

/// Reads the stored `Ignore_Menu_Shortcuts` flag.
pub fn Fn() -> bool {
	super::Ignore_Menu_Shortcuts_Flag::Const.load(Ordering::Relaxed)
}

use std::sync::{
	Mutex,
	OnceLock,
	atomic::{AtomicBool, Ordering},
};

use serde_json::{Value, json};

use tauri::{AppHandle, Emitter, Wry};

use crate::dev_log;
