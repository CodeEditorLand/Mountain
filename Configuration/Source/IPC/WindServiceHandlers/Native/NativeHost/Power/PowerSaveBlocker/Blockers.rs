//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Power::PowerSaveBlocker::Blockers::Const: Blockers
//!

use std::sync::{Mutex, OnceLock};

use serde_json::{Value, json};

/// Running blockers: `(blocker id, child process)`.
pub(super) static Const:OnceLock<Mutex<Vec<(u64, std::process::Child)>>> =
	OnceLock::new();
