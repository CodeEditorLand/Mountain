//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry::Lookup::UnregisterByScheme: leaf

/// Removes the provider registered for `Scheme`.
pub fn Fn(Scheme:&str) -> Option<Registration> {
	let Normalized = Scheme.trim().to_ascii_lowercase();

	let Removed = {
		let mut Guard = Registry.write();

		match Guard.ByScheme.remove(&Normalized) {
			Some(Registration) => {
				Guard.ByHandle.remove(&Registration.Handle);

				Some(Registration)
			},

			None => None,
		}
	};

	if let Some(Registration) = &Removed {
		dev_log!(
			"provider-register",
			"[FileSystemProvider] unregistered scheme='{}' handle={}",
			Registration.Scheme,
			Registration.Handle
		);
	}

	Removed
}

use std::collections::HashMap;
use once_cell::sync::Lazy;
use parking_lot::RwLock;
use serde_json::{Value, json};
use crate::dev_log;

use crate::Environment::Workspace::FileSystemProvider::Registry::Types::Registration::Struct as Registration;
use crate::Environment::Workspace::FileSystemProvider::Registry::State::Registry::Const as Registry;
