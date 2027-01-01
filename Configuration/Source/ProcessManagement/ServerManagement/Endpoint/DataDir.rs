//! # LibraryMountain::ProcessManagement::ServerManagement::Endpoint::DataDir: server data directory
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle) -> PathBuf`: server data directory
//!   (`LandServerDataDir` or `<app data dir>/Server`).
//!
//! ## Limits
//!
//! - Falls back to `<temp>/land-server` when the app data dir is unavailable.

/// Server data directory (`LandServerDataDir` or `<app data dir>/Server`).
pub fn Fn(ApplicationHandle: &AppHandle) -> PathBuf {
	if let Some(Text) = Hosted::Environment::Read::String("LandServerDataDir") {
		if !Text.trim().is_empty() {
			return PathBuf::from(Text);
		}
	}

	crate::IPC::WindServiceHandlers::Shared::Utilities::Path::UserdataDir::Resolve::Fn(
		ApplicationHandle,
	)
		.map(|Dir| Dir.join("Server"))
		.unwrap_or_else(|_| std::env::temp_dir().join("land-server"))
}

use std::path::PathBuf;

use tauri::{AppHandle, Manager};
