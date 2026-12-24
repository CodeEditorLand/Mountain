//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Webview::Ignore_Menu_Shortcuts_Flag::Const: Ignore_Menu_Shortcuts_Flag
//!

use std::sync::{
	Mutex,
	OnceLock,
	atomic::{AtomicBool, Ordering},
};

use serde_json::{Value, json};

use tauri::{AppHandle, Emitter, Wry};

use crate::dev_log;

/// Process-local "ignore menu shortcuts" flag.
pub(in super::super) static Const:AtomicBool = AtomicBool::new(false);
