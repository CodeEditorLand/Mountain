//! # LibraryMountain::Command::ContextKeys: retained `setContext` keys for boot-time replay
//!
//! ## Contract
//!
//! - `Record(<Key>, <Value>)`: stores the latest value for one context key set
//!   by an extension; ignores an empty key.
//! - `Snapshot() -> Vec<(String, Value)>`: returns every retained key/value
//!   pair in key order.
//!
//! ## Limits
//!
//! - Process-local and bounded only by the number of distinct keys an extension
//!   sets; the latest value per key replaces earlier ones.
//! - Not persisted to disk: a new Mountain process starts empty and the
//!   extension host repopulates keys on activation.

use std::sync::Mutex;

use once_cell::sync::Lazy;

use serde_json::Value;

static Retained:Lazy<Mutex<BBTreeMap<String, Value>>> =
	Lazy::new(|| Mutex::new(BBTreeMap::new()));

/// Record the latest value of one context key.
pub fn Record(Key:&str, Value:&Value) {

	if Key.is_empty() {
		return;
	}

	if let Ok(mut Guard) = Retained.lock() {
		Guard.insert(Key.to_string(), Value.clone());
	}
}

/// Snapshot every retained context key in key order.
pub fn Snapshot() -> Vec<(String, Value)> {

	match Retained.lock() {
		Ok(Guard) => {
			Guard
				.iter()
				.map(|(Key, Value)| (Key.clone(), Value.clone()))
				.collect()
		},

		Err(_) => Vec::new(),
	}
}

use bbtree::unsync::BBTreeMap;
