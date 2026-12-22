//! # LibraryMountain::RPC::Configuration::ConfigurationService: configuration store
//!
//! ## Contract
//!
//! - `Struct`: in-memory configuration store mapping string keys to JSON
//!   values.
//! - `new() -> Self` and `Default`: create an empty store.
//! - `get(&self, Key) -> Option<&serde_json::Value>`: returns the stored value
//!   for `Key`, or `None` when absent (mechanism: `HashMap::get`).
//! - `set(&mut self, Key, Value)`: inserts or replaces the value under `Key`
//!   (mechanism: `HashMap::insert`).
//!
//! ## Limits
//!
//! - Does not persist settings or notify anyone on change.
//! - Does not validate keys or values.
use std::collections::HashMap;

/// Configuration read/write service backed by an in-memory JSON map.
pub struct Struct {

	/// Stored configuration values keyed by setting name.
	config:HashMap<String, serde_json::Value>,
}

impl Struct {

	/// Creates a new empty configuration store.
	pub fn new() -> Self { Self { config:HashMap::new() } }

	/// Returns the value stored under `Key`, or `None` when absent.
	pub fn get(&self, Key:&str) -> Option<&serde_json::Value> {
		self.config.get(Key)
	}

	/// Inserts or replaces the value stored under `Key`.
	pub fn set(&mut self, Key:String, Value:serde_json::Value) {
		self.config.insert(Key, Value);
	}
}

impl Default for Struct {

	/// Returns an empty configuration store.
	fn default() -> Self { Self::new() }
}
