//! # LibraryMountain::IPC::URIComponents::StampMidURI: tag a URI payload for revival
//!
//! ## Contract
//!
//! - `Fn(Input:Value) -> Value`: inserts `"$mid": MID_URI::Value` into a JSON
//!   object and returns any other value unchanged.
//! - `MUST NOT` overwrite an existing `$mid` (mechanism:
//!   `Map::entry(...).or_insert(...)`).
//!
//! ## Limits
//!
//! - Does not validate the object's fields or tag nested values.
//! - Non-object values pass through without a tag, so the renderer will not
//!   revive them.

use serde_json::{Value, json};

use crate::IPC::URIComponents::MID_URI;

/// Stamps `$mid: 1` on an object; other values pass through.
pub fn Fn(Input:Value) -> Value {

	match Input {
		Value::Object(mut Map) => {
			Map.entry("$mid".to_string()).or_insert(json!(MID_URI::Value));

			Value::Object(Map)
		},

		Other => Other,
	}
}
