//! # LibraryMountain::VSCode::base::common::uri::URI::parse::Test: unit tests
//!
//! ## Contract
//!
//! - Asserts VS Code `URI.parse` parity (`uri.test.ts:186-286`) for scheme,
//!   authority, path, query and fragment separation, reference resolution and
//!   percent decoding.
//!
//! ## Limits
//!
//! - Test-only leaf.

/// Query and fragment are split out of the path and decoded separately.
#[test]
fn QueryAndFragmentAreSplitFromPath() {
	let Http = Fn("http://api/files/test.me?t=1234");

	assert_eq!(Http["scheme"], json!("http"));

	assert_eq!(Http["authority"], json!("api"));

	assert_eq!(Http["path"], json!("/files/test.me"));

	assert_eq!(Http["query"], json!("t=1234"));

	assert_eq!(Http["fragment"], json!(""));

	let File = Fn("file://shares/pröjects/c%23/#l12");

	assert_eq!(File["scheme"], json!("file"));

	assert_eq!(File["authority"], json!("shares"));

	assert_eq!(File["path"], json!("/pröjects/c#/"));

	assert_eq!(File["query"], json!(""));

	assert_eq!(File["fragment"], json!("l12"));

	let Encoded_Query = Fn("https://twitter.com/search?src=typd&q=%23tag");

	assert_eq!(Encoded_Query["path"], json!("/search"));

	assert_eq!(Encoded_Query["query"], json!("src=typd&q=#tag"));

	assert_eq!(Encoded_Query["fragment"], json!(""));
}

/// A scheme without `//` has no authority; its path is not slash-split.
#[test]
fn SchemeWithoutSlashesHasNoAuthority() {
	let Foo = Fn("foo:api/files/test");

	assert_eq!(Foo["scheme"], json!("foo"));

	assert_eq!(Foo["authority"], json!(""));

	assert_eq!(Foo["path"], json!("api/files/test"));

	assert_eq!(Foo["query"], json!(""));

	assert_eq!(Foo["fragment"], json!(""));

	let Http = Fn("http:/api/files/test.me?t=1234");

	assert_eq!(Http["scheme"], json!("http"));

	assert_eq!(Http["authority"], json!(""));

	assert_eq!(Http["path"], json!("/api/files/test.me"));

	assert_eq!(Http["query"], json!("t=1234"));

	let Empty = Fn("inmemory:");

	assert_eq!(Empty["scheme"], json!("inmemory"));

	assert_eq!(Empty["path"], json!(""));
}

/// Hierarchical schemes resolve empty and relative paths to a leading slash.
#[test]
fn HierarchicalSchemesGetLeadingSlash() {
	for (Input, Scheme, Path, Query, Fragment) in [
		("file:?q", "file", "/", "q", ""),
		("file:#d", "file", "/", "", "d"),
		("file:foo/bar", "file", "/foo/bar", "", ""),
		("file:", "file", "/", "", ""),
		("http://api", "http", "/", "", ""),
		("file://host", "file", "/", "", ""),
		("f3ile:#d", "f3ile", "", "", "d"),
	] {
		let Payload = Fn(Input);

		assert_eq!(Payload["scheme"], json!(Scheme), "scheme of {Input}");

		assert_eq!(Payload["path"], json!(Path), "path of {Input}");

		assert_eq!(Payload["query"], json!(Query), "query of {Input}");

		assert_eq!(Payload["fragment"], json!(Fragment), "fragment of {Input}");
	}
}

/// Authority and path decoding match the existing file/UNC expectations.
#[test]
fn ExistingFileUriExpectationsStillHold() {
	let Drive = Fn("file:///c:/test/me");

	assert_eq!(Drive["authority"], json!(""));

	assert_eq!(Drive["path"], json!("/c:/test/me"));

	let Unc = Fn("file://shares/files/c%23/p.cs");

	assert_eq!(Unc["authority"], json!("shares"));

	assert_eq!(Unc["path"], json!("/files/c#/p.cs"));

	let Literal = Fn("file:///c:/test %25/path");

	assert_eq!(Literal["path"], json!("/c:/test %/path"));

	let Malformed = Fn("file://some/%.txt");

	assert_eq!(Malformed["authority"], json!("some"));

	assert_eq!(Malformed["path"], json!("/%.txt"));

	let Malformed_Utf8 = Fn("file://some/%A0.txt");

	assert_eq!(Malformed_Utf8["authority"], json!("some"));

	assert_eq!(Malformed_Utf8["path"], json!("/%A0.txt"));
}

/// Encoded delimiters stay inside their component; decoded `?`/`#` do not
/// re-split the path.
#[test]
fn EncodedDelimitersStayInComponent() {
	let Encoded = Fn("file://shares/a%3Fb/c%23d?q%3D1#f%232");

	assert_eq!(Encoded["path"], json!("/a?b/c#d"));

	assert_eq!(Encoded["query"], json!("q=1"));

	assert_eq!(Encoded["fragment"], json!("f#2"));

	let Hash_In_Query = Fn("http://localhost:3000/#/foo?bar=baz");

	assert_eq!(Hash_In_Query["authority"], json!("localhost:3000"));

	assert_eq!(Hash_In_Query["path"], json!("/"));

	assert_eq!(Hash_In_Query["query"], json!(""));

	assert_eq!(Hash_In_Query["fragment"], json!("/foo?bar=baz"));
}

use serde_json::json;

use super::Fn;
