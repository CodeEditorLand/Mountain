//! # LibraryMountain::IPC::DevLog::Path::AppDataPrefix: app-data prefix resolution
//!
//! ## Contract
//!
//! - `Fn() -> Option<&'static str>`: resolves entries under the macOS
//!   app-support root (`Common::Probe::Root::Root::MacAppSupport::Const`) whose
//!   name starts with `Common::Probe::Root::Segment::SegmentPrefix::Const` and
//!   contains `Common::Probe::Root::Segment::MountainSegment::Const`.
//! - `MUST` prefer an entry ending with the binary signature built from
//!   `CARGO_PKG_NAME`, else return the first matching entry.
//! - `MUST` cache the first resolved prefix in `Resolved` and stop retrying
//!   once found; a failed lookup leaves `Retry` true so later calls try again.
//! - Refuses a lookup while another thread holds `Retry` (mechanism: `try_lock`
//!   returns `None`), and refuses when `HOME` is unset or the base directory
//!   cannot be read (mechanism: `?` / `match` -> `None`).
//!
//! ## Limits
//!
//! - The base path is macOS-specific
//!   (`Common::Probe::Root::Root::MacAppSupport::Const`); other platforms
//!   return `None` unless that directory exists.
//! - A miss is retried on every call until a prefix resolves; there is no
//!   backoff or attempt cap.
//! - `Resolved` is never cleared; a wrong first match is permanent for the
//!   process.

/// Resolve and cache the Mountain app-data directory under the macOS
/// app-support root, or return `None` when unavailable.
pub fn Fn() -> Option<&'static str> {

	match Resolved::Static.get() {
		Some(S) => {
			return Some(S.as_str());
		},

		None => {},
	}

	// Skip this attempt when another caller holds the retry guard.
	let Ok(mut Guard) = Retry::Static.try_lock() else {
		return None;
	};

	if !*Guard {
		return None;
	}

	match DetectAppDataPrefix::Fn() {
		Some(Prefix) => {
			// Resolved may already be set by a concurrent caller - that's fine.
			let _ = Resolved::Static.set(Prefix);

			*Guard = false;
			return Resolved::Static.get().map(String::as_str);
		},

		None => {},
	}

	// Not found yet - leave Retry=true so the next write retries.
	None
}

#[path = "AppDataPrefix/Resolved.rs"]
pub mod Resolved;

#[path = "AppDataPrefix/Retry.rs"]
pub mod Retry;

#[path = "AppDataPrefix/BinarySignature.rs"]
pub mod BinarySignature;

#[path = "AppDataPrefix/SplitPascalCaseIntoWords.rs"]
pub mod SplitPascalCaseIntoWords;

#[path = "AppDataPrefix/DetectAppDataPrefix.rs"]
pub mod DetectAppDataPrefix;

use std::sync::{Mutex, OnceLock};
