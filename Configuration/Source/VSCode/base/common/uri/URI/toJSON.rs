//! # LibraryMountain::VSCode::base::common::uri::URI::toJSON: tag a URI payload
//! for revival
//!
//! ## Contract
//!
//! - `Fn(Input:Value) -> Value`: inserts `"$mid": URI::Value` into a JSON
//!   object and returns any other value unchanged.
//! - `MUST NOT` overwrite an existing `$mid` (mechanism:
//!   `Map::entry(...).or_insert(...)`).
//! - `SURFACE`: `VSCode/base/common/uri/URI/toJSON`.
//!
//! ## Limits
//!
//! - Does not validate the object's fields or tag nested values.
//! - Non-object values pass through without a tag, so the renderer will not
//!   revive them.

use serde_json::{Value, json};

use crate::VSCode::base::common::marshallingIDs::MarshalledID::URI;

/// Surface id of this module in the `VSCode/<module-path>/<Symbol>/<member>`
/// grammar.
pub const SURFACE:&str = "VSCode/base/common/uri/URI/toJSON";

/// Stamps `$mid: 1` on an object; other values pass through.
pub fn Fn(Input:Value) -> Value {
	match Input {
		Value::Object(mut Map) => {
			Map.entry("$mid".to_string()).or_insert(json!(URI::Value));

			Value::Object(Map)
		},

		Other => Other,
	}
}
