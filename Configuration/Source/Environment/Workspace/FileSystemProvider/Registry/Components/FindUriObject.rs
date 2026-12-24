//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry::Components::FindUriObject: leaf

use std::collections::HashMap;
use once_cell::sync::Lazy;
use parking_lot::RwLock;
use serde_json::{Value, json};
use crate::dev_log;

use super::super::State::Registry::Const as Registry;
use super::ComponentsFromObject::Fn as ComponentsFromObject;
use self::Fn as FindUriObject;
/// Recursively finds the first URI-component object in `Raw`.
pub(in crate::Environment::Workspace::FileSystemProvider::Registry) fn Fn(Raw:&Value) -> Option<Value> {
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
					if let Some(Found) = FindUriObject(Inner) {
						return Some(Found);
					}
				}
			}

			None
		},

		Value::Array(Items) => Items.iter().find_map(FindUriObject),

		_ => None,
	}
}
