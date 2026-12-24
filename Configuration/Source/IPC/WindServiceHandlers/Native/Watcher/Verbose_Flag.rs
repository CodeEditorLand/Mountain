//! # LibraryMountain::IPC::WindServiceHandlers::Native::Watcher::Verbose_Flag::Const: Verbose_Flag
//!

use std::sync::atomic::{AtomicBool, Ordering};

use serde_json::Value;

use crate::dev_log;

/// Process-wide verbose watcher logging flag.
pub(super) static Const:AtomicBool = AtomicBool::new(false);
