//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Power::PowerSaveBlocker::NextBlocker::Const: NextBlocker
//!

/// Monotonic blocker id.
pub(super) static Const:std::sync::atomic::AtomicU64 =
	std::sync::atomic::AtomicU64::new(1);

use std::sync::{Mutex, OnceLock};

use serde_json::{Value, json};
