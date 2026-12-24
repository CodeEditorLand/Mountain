//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Product::ProductRouter::Unquote::Fn: Unquote
//!

use serde_json::{Map, Value, json};

/// Unquotes one frozen JSON string literal, or returns it verbatim.
pub(super) fn Fn(Raw:&str) -> String {
	match serde_json::from_str::<String>(Raw) {
		Ok(Text) => Text,

		Err(_) => Raw.to_string(),
	}
}
