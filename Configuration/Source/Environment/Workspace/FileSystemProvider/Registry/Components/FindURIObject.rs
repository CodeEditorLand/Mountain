//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry::Components::FindURIObject: leaf

/// Recursively finds the first URI-component object in `Raw`.
pub(crate) fn Fn(Raw:&Value) -> Option<Value> {

	match Raw {
		Value::Object(Map) => {
			if Map.get("scheme").and_then(Value::as_str).is_some() {
				return Some(ComponentsFromObject(Map));
			}

			for Key in [
				"uri", "path", "resource", "source", "target", "from", "to",

				"oldUri", "newUri",
			] {
				if let Some(Inner) = Map.get(Key) {
					if let Some(Found) = FindURIObject(Inner) {
						return Some(Found);
					}
				}
			}

			None
		},

		Value::Array(Items) => Items.iter().find_map(FindURIObject),

		_ => None,
	}
}

use std::collections::HashMap;

use once_cell::sync::Lazy;

use parking_lot::RwLock;

use serde_json::{Value, json};

use crate::dev_log;

use super::{
	super::State::Registry::Const as Registry,
	ComponentsFromObject::Fn as ComponentsFromObject,
};

use self::Fn as FindURIObject;
