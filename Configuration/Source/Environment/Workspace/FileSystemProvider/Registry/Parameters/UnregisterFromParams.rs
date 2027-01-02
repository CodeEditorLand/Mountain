//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry::Parameters::UnregisterFromParams: removes a provider from a legacy notification payload object, by `handle` when present or by `scheme` otherwise

/// Removes a provider from a legacy notification payload object, by `handle`
/// when present or by `scheme` otherwise.
pub fn Fn(Params: &Value) -> Option<Registration> {
	if let Some(Handle) = NumberAt(Params, "handle", 0) {
		return UnregisterByHandle(Handle);
	}

	match TextField(Params, "scheme") {
		Some(Scheme) if !Scheme.trim().is_empty() => {
			UnregisterByScheme(&Scheme)
		},

		_ => None,
	}
}

use once_cell::sync::Lazy;
use parking_lot::RwLock;
use serde_json::{Value, json};

use crate::dev_log;
use super::{
	super::{
		Lookup::{
			UnregisterByHandle::Fn as UnregisterByHandle,
			UnregisterByScheme::Fn as UnregisterByScheme,
		},
		Types::Registration::TypesRegistration as Registration,
	},
	NumberAt::Fn as NumberAt,
	TextField::Fn as TextField,
};
