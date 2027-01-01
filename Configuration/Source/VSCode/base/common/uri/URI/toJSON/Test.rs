//! # LibraryMountain::VSCode::base::common::uri::URI::toJSON::Test: unit tests
//!
//! ## Contract
//!
//! - Asserts `URI.toJSON` stamps the `MarshalledID.URI` tag (`$mid: 1`) on a
//!   payload object once, never overwrites an existing tag and leaves
//!   non-object values untouched.

/// Objects gain `$mid: 1`; an existing tag is preserved.
#[test]
fn StampsMidWithoutOverwriting() {

	let Parsed =
		crate::VSCode::base::common::uri::URI::parse::Fn("file:///c:/x");

	let Tagged = Fn(Parsed.clone());

	assert_eq!(Tagged["$mid"], json!(1));

	assert_eq!(Tagged["scheme"], json!("file"));

	assert_eq!(Tagged["path"], json!("/c:/x"));

	let Already = json!({ "$mid": 9, "path": "/x", "scheme": "file" });

	assert_eq!(Fn(Already.clone()), Already);

	assert_eq!(Fn(json!({ "scheme": "file" }))["$mid"], json!(1));
}

/// Non-object values pass through without a tag.
#[test]
fn NonObjectsPassThrough() {

	assert_eq!(Fn(json!(null)), json!(null));

	assert_eq!(Fn(json!("file:///x")), json!("file:///x"));

	assert_eq!(Fn(json!([1, 2])), json!([1, 2]));
}

use serde_json::json;

use super::Fn;
