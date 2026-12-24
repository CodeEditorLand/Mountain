//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry::Lookup::UnregisterByHandle: leaf

/// Removes the provider registered under `Handle`.
pub fn Fn(Handle:u64) -> Option<Registration> {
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

use std::collections::HashMap;
use once_cell::sync::Lazy;
use parking_lot::RwLock;
use serde_json::{Value, json};
use crate::dev_log;

use crate::Environment::Workspace::FileSystemProvider::Registry::Types::Registration::Struct as Registration;
use crate::Environment::Workspace::FileSystemProvider::Registry::State::Registry::Const as Registry;
