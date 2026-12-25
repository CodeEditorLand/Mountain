//! # LibraryMountain::Binary::Host::DebugREPL::Handles::Get: read the stored AppHandle
//!
//! ## Contract
//!
//! - `Fn() -> Option<AppHandle>`: a clone of the captured handle, or `None`
//!   before `Attach` runs.
//!
//! ## Limits
//!
//! - Clones the handle per call; cheap (an `Arc` bump inside Tauri).

/// Returns a clone of the captured handle, if setup has reached the window.
pub fn Fn() -> Option<tauri::AppHandle> {
	super::Attach::Slot().get().cloned()
}
