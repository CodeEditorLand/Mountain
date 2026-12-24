//! # LibraryMountain::IPC::WindServiceHandlers::Native::Watcher::Verbose::Fn: Verbose
//!

/// Reads the verbose watcher logging flag.
pub fn Fn() -> bool { super::Verbose_Flag::Const.load(Ordering::Relaxed) }

use std::sync::atomic::{AtomicBool, Ordering};

use serde_json::Value;

use crate::dev_log;
