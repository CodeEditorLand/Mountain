//! # LibraryMountain::IPC::WindServiceHandlers::Shared::LoggerRegistry::View::SetVisibility: record visibility
//!
//! ## Contract
//!
//! - `Fn(Name, Visible)`: records `Visible` for the logger named `Name`.
//!
//! ## Limits
//!
//! - In-memory only; ignores a poisoned lock.

use crate::IPC::WindServiceHandlers::Shared::LoggerRegistry::Table::VisibilityMap;

/// Records `Visible` for the logger named `Name`.
pub fn Fn(Name:String, Visible:bool) {
	if let Ok(mut Map) = VisibilityMap::Fn().lock() {
		let _ = Map.insert(Name, Visible);
	}
}
