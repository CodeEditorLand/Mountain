//! # Mountain::IPC::URIComponents::StampMidURI
//!
//! ## What this is
//!
//! Inserts `$mid: 1` into a `URIComponents` object if not already tagged; non-
//! object values pass through unchanged so call sites can pipe any
//! `serde_json::Value` without branching.
//!
//! ## What it refuses
//!
//! - Overwriting an existing `$mid`: `or_insert` preserves the original.

use serde_json::{Value, json};

use crate::IPC::URIComponents::MID_URI;

pub fn Fn(Input:Value) -> Value {
	match Input {
		Value::Object(mut Map) => {
			Map.entry("$mid".to_string()).or_insert(json!(MID_URI::VALUE));

			Value::Object(Map)
		},

		Other => Other,
	}
}
