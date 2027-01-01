//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Power::PowerSaveBlocker::Blockers::Const: Blockers

/// Running blockers: `(blocker id, backend handle)`.
pub(super) static Const: OnceLock<Mutex<Vec<(u64, super::Blocker)>>> =
	OnceLock::new();

use std::sync::{Mutex, OnceLock};

use serde_json::{Value, json};
