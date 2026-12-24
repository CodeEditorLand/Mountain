//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::HostProbe::AlwaysOnTop::Const: AlwaysOnTop
//!

/// The main window's always-on-top flag, shared by toggle and query.
pub(super) static Const:AtomicBool = AtomicBool::new(false);

use std::sync::atomic::{AtomicBool, Ordering};

use serde_json::{Value, json};

use tauri::{AppHandle, Manager};
