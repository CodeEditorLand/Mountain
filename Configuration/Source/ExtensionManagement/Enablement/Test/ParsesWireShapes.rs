//! # LibraryMountain::ExtensionManagement::Enablement::Test::ParsesWireShapes: Parse wire shapes test

/// The stored JSON string and an array of `{id}`/strings parse to one
/// canonical list.
#[test]
fn parses_wire_shapes() {

	assert_eq!(
		Parse::Fn(&json!(r#"[{"id":"A.B"},{"id":"c.d"}]"#)),

		vec!["a.b".to_string(), "c.d".to_string()]
	);

	assert_eq!(
		Parse::Fn(&json!([{ "id": "X.Y" }, "z.w"])),

		vec!["x.y".to_string(), "z.w".to_string()]
	);
}

use serde_json::json;

use crate::ExtensionManagement::Enablement::Query::Parse;
