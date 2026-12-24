//! # LibraryMountain::ProcessManagement::InitializationData::Configuration::InsertSetting: dotted-key insert
//!
//! ## Contract
//!
//! - `Fn(<Tree>, <Key>, <Entry>)`: inserts one settings entry into `Tree`,
//!   splitting dotted keys into nested object nodes (mirrors vanilla
//!   `toValuesTree`).
//!
//! ## Limits
//!
//! - Overwrites a non-object intermediate node with an object.

use serde_json::Value;

/// Inserts one settings entry into `Tree`, splitting dotted keys into nested
/// object nodes (mirrors vanilla `toValuesTree`).
pub(in super::super) fn Fn(
	Tree:&mut serde_json::Map<String, Value>,

	Key:&str,

	Entry:Value,
) {
	let Parts:Vec<&str> = Key.split('.').collect();

	let (Last, Parents) = match Parts.split_last() {
		Some((Last, Parents)) => (*Last, Parents),

		None => return,
	};

	let mut Current = Tree;

	for Segment in Parents {
		let Child = Current
			.entry((*Segment).to_string())
			.or_insert_with(|| Value::Object(serde_json::Map::new()));

		if !Child.is_object() {
			*Child = Value::Object(serde_json::Map::new());
		}

		match Child.as_object_mut() {
			Some(Next) => Current = Next,

			None => return,
		}
	}

	Current.insert(Last.to_string(), Entry);
}
