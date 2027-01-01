//! # LibraryMountain::VSCode::base::common::uri::URI::toJSON: tag a URI payload
//! for revival
//!
//! ## Contract
//!
//! - `Fn(Input:Value) -> Value`: inserts `"$mid": URI::Value::Const` into a
//!   JSON object and returns any other value unchanged.
//! - `MUST NOT` overwrite an existing `$mid` (mechanism:
//!   `Map::entry(...).or_insert(...)`).
//! - `Surface::Const`: `VSCode/base/common/uri/URI/toJSON`.
//!
//! ## Limits
//!
//! - Does not validate the object's fields or tag nested values.
//! - Non-object values pass through without a tag, so the renderer will not
//!   revive them.

/// Stamps `$mid: 1` on an object; other values pass through.
pub fn Fn(Input: Value) -> Value {
	match Input {
		Value::Object(mut Map) => {
			Map.entry("$mid".to_string()).or_insert(json!(URI::Value::Const));

			Value::Object(Map)
		},

		Other => Other,
	}
}

/// Surface id constant.
#[path = "toJSON/Surface.rs"]
pub mod Surface;

#[cfg(test)]
#[path = "toJSON/Test.rs"]
mod Test;

use serde_json::{Value, json};

use crate::VSCode::base::common::marshallingIDs::MarshalledID::URI;
