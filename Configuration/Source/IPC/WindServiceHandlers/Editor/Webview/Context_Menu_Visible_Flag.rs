//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Webview::Context_Menu_Visible_Flag::Const: Context_Menu_Visible_Flag
//!

use std::sync::{
	Mutex,
	OnceLock,
	atomic::{AtomicBool, Ordering},
};

use serde_json::{Value, json};

use tauri::{AppHandle, Emitter, Wry};

use crate::dev_log;

/// Process-local "context menu visible" flag.
pub(in super::super) static Const:AtomicBool = AtomicBool::new(false);
