//! # LibraryMountain::VSCode::base::common::uri::URI::revive::Test: unit tests
//!
//! ## Contract
//!
//! - Asserts VS Code `URI.revive` parity (`uri.test.ts:576-581`, `616-644`;
//!   `uri.ts:404-419`, `161-181`): missing components default to `""`, extra
//!   cached fields survive, `$mid` is stamped once and wire strings/wrappers
//!   parse.
//!
//! ## Limits
//!
//! - The Land-specific fallback for absent extension locations (`file:///extensions/unknown`)
//!   is asserted as such.

/// A full parsed payload round-trips unchanged and is tagged with `$mid: 1`.
#[test]
fn RoundTripPreservesComponentsAndTag() {
	let Parsed = parse::Fn("http://localhost:8080/far");

	let Tagged = toJSON::Fn(Parsed.clone());

	let Revived = Fn(Some(&Tagged));

	assert_eq!(Revived, Tagged);

	assert_eq!(Revived["$mid"], json!(1));

	for (Field, Expected) in [
		("scheme", json!("http")),
		("authority", json!("localhost:8080")),
		("path", json!("/far")),
		("query", json!("")),
		("fragment", json!("")),
	] {
		assert_eq!(Revived[Field], Expected, "{Field}");
	}
}

/// Missing or falsy components default to the empty string like
/// `new Uri(components)` (`uri.test.ts:580`).
#[test]
fn MissingComponentsDefaultToEmpty() {
	let Revived = Fn(Some(&json!({ "path": "/x", "scheme": "file" })));

	assert_eq!(
		Revived,
		json!({
			"$mid": 1,
			"scheme": "file",
			"authority": "",
			"path": "/x",
			"query": "",
			"fragment": ""
		})
	);

	let Empty = Fn(Some(&json!({ "scheme": "" })));

	assert_eq!(Empty["scheme"], json!(""));

	assert_eq!(Empty["authority"], json!(""));

	assert_eq!(Empty["path"], json!(""));

	assert_eq!(Empty["query"], json!(""));

	assert_eq!(Empty["fragment"], json!(""));

	let Falsy = Fn(Some(&json!({
		"authority": null,
		"fragment": 7,
		"path": false,
		"query": 0,
		"scheme": "file"
	})));

	assert_eq!(Falsy["authority"], json!(""));

	assert_eq!(Falsy["path"], json!(""));

	assert_eq!(Falsy["query"], json!(""));

	// Truthy non-string values are kept verbatim by `|| _empty`.
	assert_eq!(Falsy["fragment"], json!(7));
}

/// Cached renderer state (`external`, `fsPath`, `_sep`) and an existing `$mid`
/// survive revival.
#[test]
fn CachedFieldsSurvive() {
	let Tagged = json!({
		"$mid": 1,
		"_sep": 1,
		"authority": "",
		"external": "file:///c%3A/win/path",
		"fragment": "",
		"fsPath": "c:\\win\\path",
		"path": "/c:/win/path",
		"query": "",
		"scheme": "file"
	});

	let Revived = Fn(Some(&Tagged));

	assert_eq!(Revived, Tagged);

	let Other_Mid = Fn(Some(&json!({
		"$mid": 7,
		"path": "Untitled-1",
		"scheme": "untitled"
	})));

	assert_eq!(Other_Mid["$mid"], json!(7));

	assert_eq!(Other_Mid["scheme"], json!("untitled"));
}

/// Plain strings, legacy `value` wrappers and `$mid`-only objects are accepted;
/// other shapes fall back to Land's unknown-extension URI.
#[test]
fn WireShapes() {
	let From_String = Fn(Some(&json!("file:///c:/x")));

	assert_eq!(From_String["scheme"], json!("file"));

	assert_eq!(From_String["path"], json!("/c:/x"));

	assert_eq!(From_String["$mid"], json!(1));

	let From_Wrapper = Fn(Some(&json!({ "value": "file:///c:/wrapped" })));

	assert_eq!(From_Wrapper["path"], json!("/c:/wrapped"));

	let From_Mid = Fn(Some(&json!({ "$mid": 1 })));

	assert_eq!(From_Mid["scheme"], json!(""));

	assert_eq!(From_Mid["path"], json!(""));

	let Unknown = Fn(Some(&json!({ "value": 5 })));

	assert_eq!(Unknown, file::Fn("/extensions/unknown"));

	assert_eq!(Fn(None), file::Fn("/extensions/unknown"));

	assert_eq!(
		Fn(Some(&json!({ "unrelated": true }))),
		file::Fn("/extensions/unknown")
	);
}

use serde_json::json;

use crate::VSCode::base::common::uri::URI::{file, parse, toJSON};
use super::Fn;
