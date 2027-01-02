//! # LibraryMountain::Vine::Server::RendererService::Tests::ParametersParseEmptyNullObjectAndJSON: parameters parse empty, null, object and array JSON, and reject malformed JSON

#[test]
fn Parameters_Parse_Empty_Null_Object_And_JSON() {
	assert_eq!(ParseParameters::Fn(b"").expect("empty"), Value::Null);

	assert_eq!(ParseParameters::Fn(b"null").expect("null"), Value::Null);

	assert_eq!(ParseParameters::Fn(b"{}").expect("object"), json!({}));

	assert_eq!(ParseParameters::Fn(b"[1,2]").expect("array"), json!([1, 2]));

	assert!(ParseParameters::Fn(b"{").is_err());
}

use serde_json::{Value, json};

use super::super::Protocol::ParseParameters;
