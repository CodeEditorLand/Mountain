//! # LibraryMountain::Binary::Host::DebugREPL::Handles::Attach: store the live AppHandle
//!
//! ## Contract
//!
//! - `Fn(<AppHandle>)`: stores the handle in the process-wide slot; the first
//!   call wins and later calls are ignored.
//!
//! ## Limits
//!
//! - In-memory only; a `OnceLock` that is never cleared.

/// Stores the live Tauri handle for REPL control forms (first call wins).
pub fn Fn(Handle: tauri::AppHandle) { let _ = Slot().set(Handle); }

/// The process-wide handle slot shared with `Handles::Get`.
pub(in super::super::super) fn Slot() -> &'static OnceLock<tauri::AppHandle> {
	static Handle: OnceLock<tauri::AppHandle> = OnceLock::new();

	&Handle
}

use std::sync::OnceLock;
