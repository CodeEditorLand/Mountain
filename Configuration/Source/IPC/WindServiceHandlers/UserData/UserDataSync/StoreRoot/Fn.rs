//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::StoreRoot::Fn: the Land sync store directory
//!
//! ## Contract
//!
//! - `Fn() -> PathBuf`: the Land sync store directory (see the parent
//!   `StoreRoot` contract).
//! - `NewSession() -> String`: a fresh sync session id for the store record.
//!
//! ## Limits
//!
//! - Pure path composition; it does not create the directory.

/// The Land sync store directory.
pub fn Fn() -> PathBuf {
	if let Some(Url) = Hosted::Environment::Read::String("LAND_SYNC_STORE_URL")
	{
		let Url = Url.trim();

		if !Url.is_empty() {
			if let Some(Path) = Url.strip_prefix("file://") {
				return PathBuf::from(Path);
			}

			if let Some(Path) = Url.strip_prefix("file:") {
				return PathBuf::from(Path);
			}

			return PathBuf::from(Url);
		}
	}

	crate::IPC::WindServiceHandlers::Shared::Utilities::Path::FiddeeRoot::Fn()
		.join("sync")
		.join("store")
}

/// A fresh sync session id for the store record.
pub fn NewSession() -> String {
	let Now = Hosted::Time::Now_Millis::Fn();

	format!("session-{Now}-{:x}", std::process::id())
}

use std::path::PathBuf;
