//! # LibraryMountain::VSCode::base::common::uri::URI::toString::Test: unit tests
//!
//! ## Contract
//!
//! - Asserts VS Code `URI.toString` parity (`uri.test.ts:14-19`, `62-143`,
//!   `367-437`, `455-478`, `510-521`, `583-586`, `616-644`, `710-715`) for
//!   scheme/authority/path/query/fragment rendering, percent encoding, minimal
//!   encoding, drive-letter lowercasing and round trips through `parse`.
//!
//! ## Limits
//!
//! - Windows-specific `URI.file` backslash normalization is asserted only on
//!   Windows; the drive-letter rendering cases run on every platform. Lone
//!   UTF-16 surrogates from the upstream minimal-encoding table cannot be
//!   represented in Rust `str` and are omitted.

/// `URI.file(...).toString()` encodes the drive colon and lowercases the
/// drive letter.
#[test]
fn FileUriRendering() {
	assert_eq!(Fn(&file::Fn("c:/win/path")), "file:///c%3A/win/path");

	assert_eq!(Fn(&file::Fn("C:/win/path")), "file:///c%3A/win/path");

	assert_eq!(Fn(&file::Fn("c:/win/path/")), "file:///c%3A/win/path/");

	assert_eq!(Fn(&file::Fn("/c:/win/path")), "file:///c%3A/win/path");

	assert_eq!(Fn(&file::Fn("a.file")), "file:///a.file");

	assert_eq!(
		Fn(&file::Fn("file://path/to/file")),
		"file:///file%3A//path/to/file"
	);
}

/// On Windows backslashes become forward slashes before rendering.
#[cfg(windows)]
#[test]
fn WindowsBackslashRendering() {
	assert_eq!(Fn(&file::Fn("c:\\win\\path")), "file:///c%3A/win/path");

	assert_eq!(Fn(&file::Fn("c:\\win/path")), "file:///c%3A/win/path");

	assert_eq!(Fn(&file::Fn("c:\\test\\drive")), "file:///c%3A/test/drive");

	assert_eq!(
		Fn(&file::Fn("\\\\shäres\\path\\c#\\plugin.json")),
		"file://sh%C3%A4res/path/c%23/plugin.json"
	);

	assert_eq!(
		Fn(&file::Fn("\\\\localhost\\c$\\GitDevelopment\\express")),
		"file://localhost/c%24/GitDevelopment/express"
	);

	assert_eq!(
		Fn(&file::Fn("c:\\test with %\\path")),
		"file:///c%3A/test%20with%20%25/path"
	);

	assert_eq!(
		Fn(&file::Fn("c:\\test with %25\\path")),
		"file:///c%3A/test%20with%20%2525/path"
	);

	assert_eq!(
		Fn(&file::Fn("c:\\test with %25\\c#code")),
		"file:///c%3A/test%20with%20%2525/c%23code"
	);
}

/// `http` rendering: host lowercased, port kept, query/fragment encoded.
#[test]
fn HttpRendering() {
	assert_eq!(
		Fn(
			&json!({ "scheme": "http", "authority": "www.example.com", "path": "/my/path" })
		),
		"http://www.example.com/my/path"
	);

	assert_eq!(
		Fn(
			&json!({ "scheme": "http", "authority": "www.EXAMPLE.com", "path": "/my/path" })
		),
		"http://www.example.com/my/path"
	);

	assert_eq!(
		Fn(&json!({ "scheme": "http", "authority": "", "path": "/my/path" })),
		"http:/my/path"
	);

	assert_eq!(
		Fn(
			&json!({ "scheme": "http", "authority": "example.com", "path": "/", "query": "test=true" })
		),
		"http://example.com/?test%3Dtrue"
	);

	assert_eq!(
		Fn(
			&json!({ "scheme": "http", "authority": "example.com", "path": "/", "query": "", "fragment": "test=true" })
		),
		"http://example.com/#test%3Dtrue"
	);

	assert_eq!(
		Fn(
			&json!({ "scheme": "http", "authority": "example.com", "path": "/", "query": "test=true" })
		),
		"http://example.com/?test%3Dtrue"
	);
}

/// `toString(true)` uses minimal encoding for authority/path/query and keeps
/// the fragment raw.
#[test]
fn SkipEncodingMinimal() {
	assert_eq!(
		Fn_With(
			&json!({ "scheme": "http", "authority": "example.com", "path": "/", "query": "test=true" }),
			true
		),
		"http://example.com/?test=true"
	);

	assert_eq!(
		Fn_With(
			&json!({ "scheme": "http", "authority": "example.com", "path": "/", "query": "", "fragment": "test=true" }),
			true
		),
		"http://example.com/#test=true"
	);

	assert_eq!(
		Fn_With(
			&json!({ "scheme": "http", "path": "/api/files/test.me", "query": "t=1234" }),
			true
		),
		"http:/api/files/test.me?t=1234"
	);

	let Parsed = parse::Fn("file://shares/pröjects/c%23/#l12");

	assert_eq!(Parsed["authority"], json!("shares"));

	assert_eq!(Parsed["path"], json!("/pröjects/c#/"));

	assert_eq!(Parsed["fragment"], json!("l12"));

	assert_eq!(Fn(&Parsed), "file://shares/pr%C3%B6jects/c%23/#l12");

	assert_eq!(Fn_With(&Parsed, true), "file://shares/pröjects/c%23/#l12");

	let Minimal_Again = parse::Fn(&Fn_With(&Parsed, true));

	let Normal_Again = parse::Fn(&Fn(&Parsed));

	for Field in ["authority", "path", "query", "fragment"] {
		assert_eq!(Minimal_Again[Field], Normal_Again[Field], "{Field}");
	}
}

/// Minimal encoding escapes only `?` and `#` and preserves every other run
/// (`uri.test.ts:93-121`).
#[test]
fn MinimalEncodingPreservesDelimitersAndRuns() {
	let Suffix = "segment/".repeat(32);

	for (Path, Expected) in [
		("", ""),
		("a", "a"),
		("plain/path", "plain/path"),
		("?", "%3F"),
		("#", "%23"),
		("?#", "%3F%23"),
		("#?", "%23%3F"),
		("??##", "%3F%3F%23%23"),
		("?tail", "%3Ftail"),
		("#tail", "%23tail"),
		("head?", "head%3F"),
		("head#", "head%23"),
		("before?between#after", "before%3Fbetween%23after"),
		("before#between?after", "before%23between%3Fafter"),
		("before??##after", "before%3F%3F%23%23after"),
		("%23/%3F?raw#", "%23/%3F%3Fraw%23"),
		("é/🐱?終#", "é/🐱%3F終%23"),
	] {
		assert_eq!(
			Fn_With(&json!({ "scheme": "test", "path": Path }), true),
			format!("test:{Expected}"),
			"path {Path}"
		);
	}

	let Long = format!("prefix?{Suffix}#tail");

	assert_eq!(
		Fn_With(&json!({ "scheme": "test", "path": Long }), true),
		format!("test:prefix%3F{Suffix}%23tail")
	);
}

/// Normal and minimal serialization are independent of each other
/// (`uri.test.ts:123-143`).
#[test]
fn NormalAndMinimalSerializationAreIndependent() {
	let Components = json!({
		"authority": "us?er:pa#ss@EXAMPLE.com:8080",
		"fragment": "fragment?#",
		"path": "/path#before?after",
		"query": "query#part?more",
		"scheme": "foo"
	});

	let Minimal = "foo://us%3Fer:pa%23ss@example.com:8080/path%23before%3Fafter?query%23part%3Fmore#fragment?#";

	let Normal = "foo://us%3Fer:pa%23ss@example.com:8080/path%23before%3Fafter?query%23part%3Fmore#fragment%3F%23";

	assert_eq!(Fn_With(&Components, true), Minimal);

	assert_eq!(Fn(&Components), Normal);

	assert_eq!(Fn_With(&Components, true), Minimal);

	assert_eq!(Fn(&Components), Normal);
}

/// Authority userinfo, port and IPv6 literal rendering
/// (`uri.test.ts:408-437`, `710-715`).
#[test]
fn AuthorityUserInfoPortAndIpv6() {
	assert_eq!(
		Fn(&parse::Fn("http://localhost:8080/far")),
		"http://localhost:8080/far"
	);

	assert_eq!(
		Fn(
			&json!({ "scheme": "http", "authority": "löcalhost:8080", "path": "/far" })
		),
		"http://l%C3%B6calhost:8080/far"
	);

	assert_eq!(
		Fn(&parse::Fn("http://foo:bar@localhost/far")),
		"http://foo:bar@localhost/far"
	);

	assert_eq!(
		Fn(&parse::Fn("http://foo@localhost/far")),
		"http://foo@localhost/far"
	);

	assert_eq!(
		Fn(&parse::Fn("http://foo:bAr@localhost:8080/far")),
		"http://foo:bAr@localhost:8080/far"
	);

	assert_eq!(
		Fn(&parse::Fn("http://foo@localhost:8080/far")),
		"http://foo@localhost:8080/far"
	);

	assert_eq!(
		Fn(
			&json!({ "scheme": "http", "authority": "föö:bör@löcalhost:8080", "path": "/far" })
		),
		"http://f%C3%B6%C3%B6:b%C3%B6r@l%C3%B6calhost:8080/far"
	);

	assert_eq!(
		Fn(&parse::Fn("http://foo:pa:ss@localhost/far")),
		"http://foo:pa%3Ass@localhost/far"
	);

	assert_eq!(
		parse::Fn(&Fn(&parse::Fn("http://foo:pa:ss@localhost/far")))["authority"],
		json!("foo:pa:ss@localhost")
	);

	assert_eq!(
		Fn(&parse::Fn(
			"http://[FEDC:BA98:7654:3210:FEDC:BA98:7654:3210]:80/index.html"
		)),
		"http://[fedc:ba98:7654:3210:fedc:ba98:7654:3210]:80/index.html"
	);

	assert_eq!(
		Fn(&parse::Fn(
			"http://user@[FEDC:BA98:7654:3210:FEDC:BA98:7654:3210]:80/index.html"
		)),
		"http://user@[fedc:ba98:7654:3210:fedc:ba98:7654:3210]:80/index.html"
	);

	assert_eq!(
		Fn(&parse::Fn(
			"http://us[er@[FEDC:BA98:7654:3210:FEDC:BA98:7654:3210]:80/index.html"
		)),
		"http://us%5Ber@[fedc:ba98:7654:3210:fedc:ba98:7654:3210]:80/index.html"
	);
}

/// Drive-like path prefixes are lowercased for non-HTTP schemes and preserved
/// for HTTP(S) (`uri.test.ts:377-400`).
#[test]
fn DriveLetterNormalization() {
	assert_eq!(
		Fn(&parse::Fn("untitled:c:/Users/jrieken/Code/abc.txt")),
		"untitled:c%3A/Users/jrieken/Code/abc.txt"
	);

	assert_eq!(
		Fn(&parse::Fn("untitled:C:/Users/jrieken/Code/abc.txt")),
		"untitled:c%3A/Users/jrieken/Code/abc.txt"
	);

	for Scheme in ["http", "https", "HtTp", "HTTPS"] {
		let Parsed = parse::Fn(&format!("{Scheme}://example.test/C:/Secret"));

		let Normal = format!("{Scheme}://example.test/C%3A/Secret");

		let Minimal = format!("{Scheme}://example.test/C:/Secret");

		assert_eq!(Fn(&Parsed), Normal);

		assert_eq!(Fn_With(&Parsed, true), Minimal);

		assert_eq!(Fn_With(&parse::Fn(&Fn(&Parsed)), true), Minimal);
	}

	for Scheme in ["file", "untitled", "vscode-remote", "custom"] {
		assert_eq!(
			Fn_With(&parse::Fn(&format!("{Scheme}://server/C:/Secret")), true),
			format!("{Scheme}://server/c:/Secret"),
			"{Scheme}"
		);
	}
}

/// Encoding all reserved and non-ASCII bits (`uri.test.ts:402-406`, `367-375`).
#[test]
fn EscapingAndRoundTrip() {
	assert_eq!(
		Fn(&file::Fn(
			"/Users/jrieken/Code/_samples/18500/Mödel + Other Thîngß/model.js"
		)),
		"file:///Users/jrieken/Code/_samples/18500/M%C3%B6del%20%2B%20Other%20Th%C3%AEng%C3%9F/model.js"
	);

	assert_eq!(Fn(&parse::Fn("stuff:?qüery")), "stuff:?q%C3%BCery");

	assert_eq!(
		Fn(&parse::Fn("file://sh%c3%a4res/path")),
		"file://sh%C3%A4res/path"
	);

	assert_eq!(Fn(&parse::Fn("file://some/%.txt")), "file://some/%25.txt");

	assert_eq!(Fn(&parse::Fn("file://some/%A0.txt")), "file://some/%25A0.txt");

	let Malformed = parse::Fn(&Fn(&file::Fn("/foo/%A0.txt")));

	assert_eq!(Malformed["path"], json!("/foo/%A0.txt"));

	let Escaped = parse::Fn(&Fn(&file::Fn("/foo/%2e.txt")));

	assert_eq!(Escaped["path"], json!("/foo/%2e.txt"));
}

/// Query and fragment encoding round-trips through `parse`
/// (`uri.test.ts:455-478`).
#[test]
fn QueryAndFragmentRoundTrip() {
	let Uri = parse::Fn("https://go.microsoft.com/fwlink/?LinkId=518008");

	assert_eq!(
		Fn_With(&Uri, true),
		"https://go.microsoft.com/fwlink/?LinkId=518008"
	);

	assert_eq!(Fn(&Uri), "https://go.microsoft.com/fwlink/?LinkId%3D518008");

	let Again = parse::Fn(&Fn(&Uri));

	assert_eq!(Again["query"], Uri["query"]);

	let Uri =
		parse::Fn("https://go.microsoft.com/fwlink/?LinkId=518008&foö&ké¥=üü");

	assert_eq!(
		Fn_With(&Uri, true),
		"https://go.microsoft.com/fwlink/?LinkId=518008&foö&ké¥=üü"
	);

	assert_eq!(
		Fn(&Uri),
		"https://go.microsoft.com/fwlink/?LinkId%3D518008%26fo%C3%B6%26k%C3%A9%C2%A5%3D%C3%BC%C3%BC"
	);

	assert_eq!(
		parse::Fn(&Fn(&Uri))["query"],
		json!("LinkId=518008&foö&ké¥=üü")
	);

	assert_eq!(
		Fn_With(
			&parse::Fn("https://twitter.com/search?src=typd&q=%23tag"),
			true
		),
		"https://twitter.com/search?src=typd&q=%23tag"
	);
}

/// `file:foo/bar` renders as `file:///foo/bar` and parses back to the same
/// components (`uri.test.ts:481-508`).
#[test]
fn FileWithoutAuthorityAndHashQuery() {
	let Parsed = parse::Fn("file:foo/bar");

	assert_eq!(Parsed["path"], json!("/foo/bar"));

	assert_eq!(Parsed["authority"], json!(""));

	let Rendered = Fn(&Parsed);

	assert_eq!(Rendered, "file:///foo/bar");

	let Again = parse::Fn(&Rendered);

	assert_eq!(Again["path"], json!("/foo/bar"));

	assert_eq!(Again["authority"], json!(""));

	let Input = "http://localhost:3000/#/foo?bar=baz";

	assert_eq!(Fn_With(&parse::Fn(Input), true), Input);

	let Input = "http://localhost:3000/foo?bar=baz";

	assert_eq!(Fn_With(&parse::Fn(Input), true), Input);
}

/// `parse(toString())` preserves all five components for the upstream
/// `(de)serialize` values (`uri.test.ts:616-644`).
#[test]
fn ParseToStringRoundTrip() {
	for Value in [
		parse::Fn("http://localhost:8080/far"),
		file::Fn("c:\\test with %25\\c#code"),
		file::Fn("\\\\shäres\\path\\c#\\plugin.json"),
		parse::Fn("http://api/files/test.me?t=1234"),
		parse::Fn("http://api/files/test.me?t=1234#fff"),
		parse::Fn("http://api/files/test.me#fff"),
	] {
		let Rendered = Fn(&Value);

		let Again = parse::Fn(&Rendered);

		for Field in ["scheme", "authority", "path", "query", "fragment"] {
			assert_eq!(Again[Field], Value[Field], "{Field} of {Rendered}");
		}

		assert_eq!(Fn(&Again), Rendered);
	}
}

use serde_json::json;

use crate::VSCode::base::common::uri::URI::{file, parse};
use super::{Fn, Fn_With};
