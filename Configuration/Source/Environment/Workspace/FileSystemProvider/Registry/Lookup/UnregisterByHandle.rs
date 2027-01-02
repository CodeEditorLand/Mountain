//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry::Lookup::UnregisterByHandle: removes the provider registered under `Handle`

/// Removes the provider registered under `Handle`.
pub fn Fn(Handle: u64) -> Option<Registration> {
	let Removed = {
		let mut Guard = Registry.write();

		match Guard.ByHandle.remove(&Handle) {
			Some(Scheme) => Guard.ByScheme.remove(&Scheme),

			None => None,
		}
	};

	if let Some(Registration) = &Removed {
		dev_log!(
			"provider-register",
			"[FileSystemProvider] unregistered scheme='{}' handle={}",
			Registration.Scheme,
			Handle
		);
	}

	Removed
}

use once_cell::sync::Lazy;
use parking_lot::RwLock;
use serde_json::{Value, json};

use crate::{
	Environment::Workspace::FileSystemProvider::Registry::{
		State::Registry::Const as Registry,
		Types::Registration::TypesRegistration as Registration,
	},
	dev_log,
};
