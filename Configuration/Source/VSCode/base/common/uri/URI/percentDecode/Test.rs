//! # LibraryMountain::VSCode::base::common::uri::URI::percentDecode::Test: unit tests
//!
//! ## Contract
//!
//! - Asserts VS Code `decodeURIComponentGraceful` parity: valid UTF-8 escapes
//!   decode, malformed escapes stay literal, and mixed runs retry from the
//!   first triplet.
//!
//! ## Limits
//!
//! - Test-only leaf.

/// Valid single- and multi-byte escapes still decode.
#[test]
fn ValidEscapesDecode() {

	assert_eq!(Fn("/some/a%20b.txt"), "/some/a b.txt");

	assert_eq!(Fn("%C3%BC"), "ü");

	assert_eq!(Fn("%c3%a4"), "ä");

	assert_eq!(Fn("%25"), "%");

	assert_eq!(Fn("%2e"), ".");

	assert_eq!(
		Fn(
			"/c:/Source/Z%C3%BCrich%20or%20Zurich%20(%CB%88zj%CA%8A%C9%99r%C9%AAk,/Code/resources/app/plugins/c%23/plugin.json"
		),

		"/c:/Source/Zürich or Zurich (ˈzjʊərɪk,/Code/resources/app/plugins/c#/plugin.json"
	);

	assert_eq!(Fn("/c:/test %25/path"), "/c:/test %/path");
}

/// Malformed UTF-8 escapes stay literal instead of becoming U+FFFD.
#[test]
fn MalformedUTF8EscapesStayLiteral() {

	assert_eq!(Fn("/some/%A0.txt"), "/some/%A0.txt");

	assert_eq!(Fn("file://some/%A0.txt"), "file://some/%A0.txt");

	assert_eq!(Fn("/foo/%A0.txt"), "/foo/%A0.txt");
}

/// A run with a later bad escape retries from its first triplet.
#[test]
fn MixedRunsRetryFromFirstTriplet() {

	assert_eq!(Fn("%41%2G"), "%41%2G");

	assert_eq!(Fn("%2G%41"), "%2GA");

	assert_eq!(Fn("%A0%C3%BC"), "%A0ü");

	assert_eq!(Fn("%C3%BC%A0"), "%C3%BC%A0");
}

/// Malformed `%` sequences and trailing fragments pass through verbatim.
#[test]
fn MalformedPercentSyntaxPassesThrough() {

	assert_eq!(Fn("/some/%.txt"), "/some/%.txt");

	assert_eq!(Fn("%"), "%");

	assert_eq!(Fn("%2"), "%2");

	assert_eq!(Fn("%2G"), "%2G");

	assert_eq!(Fn("%ZZ"), "%ZZ");

	assert_eq!(Fn("plain"), "plain");
}

use super::Fn;
