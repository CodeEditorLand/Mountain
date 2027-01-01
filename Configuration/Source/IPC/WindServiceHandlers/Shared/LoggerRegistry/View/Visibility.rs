//! # LibraryMountain::IPC::WindServiceHandlers::Shared::LoggerRegistry::View::Visibility: read visibility
//!
//! ## Contract
//!
//! - `Fn(Name) -> Option<bool>`: returns the recorded visibility for `Name`, if
//!   any.
//!
//! ## Limits
//!
//! - Returns `None` on an unknown name or a poisoned lock.

/// Returns the recorded visibility for `Name`, if any.
pub fn Fn(Name: &str) -> Option<bool> {
	VisibilityMap::Fn().lock().ok().and_then(|Map| Map.get(Name).copied())
}

use crate::IPC::WindServiceHandlers::Shared::LoggerRegistry::Table::VisibilityMap;
