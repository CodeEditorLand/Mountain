//! # LibraryMountain::IPC::ReactorConformance::VSCode::FileSystem: VS Code URI/path and file-service oracles
//!
//! ## Contract
//!
//! - Suite name and family are `VSCode::FileSystem`.
//! - URI checks assert Mountain's public
//!   `VSCode::base::common::uri::URI::{percentDecode, parse, file,
//!   file::ToPath, toString, fsPath, toJSON, revive}` helpers against expected
//!   values copied from `Dependency/Microsoft/Dependency/Editor/src/vs/base/
//!   test/common/uri.test.ts` and `vs/base/common/uri.ts` (cited per check).
//! - Windows path-spelling checks follow the vendored test's `isWindows` branch
//!   and report `Unsupported` on other platforms.
//! - File-service checks exercise `CommandRuntime::Dispatch::Try::Fn::<Slice::File>` for
//!   `file:writeFile`, `file:readFile`, `file:exists`, `file:delete`,
//!   `file:realpath`, `file:mkdir` and `file:readdir` against expectations
//!   derived from `platform/files/test/node/diskFileSystemProvider.test.ts` and
//!   `platform/files/common/files.ts` (`FileType` and `readdir`). They report
//!   one `Unsupported` check when `ReactorCommands` is not compiled.
//!
//! ## Limits
//!
//! - `URI::toString::{Fn, Fn_With}` is asserted for the decoded payloads the
//!   parser and `URI.file` produce (drive colon encoded as `%3A`, authority
//!   userinfo/port/IPv6 handling, minimal `toString(true)` encoding); it does
//!   not hold VS Code's cached `external` string. `URI::fsPath::{Fn, Fn_With}`
//!   asserts the platform-native path spelling; the Windows separator cases
//!   report `Unsupported` on other platforms. Lone UTF-16 surrogates from the
//!   upstream minimal-encoding table cannot be represented in Rust `str` and
//!   are omitted.
//! - `VSCode::FileSystemGaps` is the historical diagnostic inventory and is
//!   excluded from this parity suite; its entries delegate to the checks here
//!   and this suite asserts the realised VS Code expectations directly.
//! - The file-service checks assert observable filesystem side effects and
//!   coarse success/error outcomes, not every metadata field; full wire-shape
//!   parity belongs to `FileSystem::Differential`.

use Reactor::Conformance::{Check, Suite};

use serde_json::json;

use super::Check::{Fn as Verify, Windows_Only};

/// Builds the `VSCode::FileSystem` behavioural suite.
pub fn Fn() -> Suite {

	let Family = "VSCode::FileSystem";

	let mut Checks:Vec<Check> = Vec::new();

	use crate::VSCode::base::common::uri::URI::{
		file,
		fsPath,
		parse,
		revive,
		toString,
	};

	// ------------------------------------------------------------------
	// URI.percentDecode
	// ------------------------------------------------------------------

	// Oracle: vs/base/test/common/uri.test.ts:217-222 (path decoded from
	// file:///c:/Source/Z%C3%BCrich%20or%20Zurich%20(...) percent escapes).
	Checks.push(Verify(
		"valid-utf8-escapes",

		"VSCode::FileSystem::URI.percentDecode",

		Family,

		|| {


			assert_eq!(
				crate::VSCode::base::common::uri::URI::percentDecode::Fn("/c:/Source/Z%C3%BCrich%20or%20Zurich%20(%CB%88zj%CA%8A%C9%99r%C9%AAk,/Code/resources/app/plugins/c%23/plugin.json"),

				"/c:/Source/Zürich or Zurich (ˈzjʊərɪk,/Code/resources/app/plugins/c#/plugin.json"
			);
		},
	));

	// Oracle: vs/base/test/common/uri.test.ts:224-229 (`%25` decodes to a
	// literal percent sign in the URI path).
	Checks.push(Verify(
		"percent-25-decodes-to-percent",

		"VSCode::FileSystem::URI.percentDecode",

		Family,

		|| {
			assert_eq!(
				crate::VSCode::base::common::uri::URI::percentDecode::Fn(
					"/c:/test %25/path"
				),

				"/c:/test %/path"
			);
		},
	));

	// ------------------------------------------------------------------
	// URI.parse
	// ------------------------------------------------------------------

	// Oracle: vs/base/test/common/uri.test.ts:201-207.
	Checks.push(Verify(
		"file-drive-uri",

		"VSCode::FileSystem::URI.parse",

		Family,

		|| {
			let Payload = crate::VSCode::base::common::uri::URI::parse::Fn(
				"file:///c:/test/me",
			);

			assert_eq!(Payload["scheme"], json!("file"));

			assert_eq!(Payload["authority"], json!(""));

			assert_eq!(Payload["path"], json!("/c:/test/me"));

			assert_eq!(Payload["query"], json!(""));

			assert_eq!(Payload["fragment"], json!(""));
		},
	));

	// Oracle: vs/base/test/common/uri.test.ts:209-215.
	Checks.push(Verify(
		"unc-share-uri",

		"VSCode::FileSystem::URI.parse",

		Family,

		|| {
			let Payload = crate::VSCode::base::common::uri::URI::parse::Fn(
				"file://shares/files/c%23/p.cs",
			);

			assert_eq!(Payload["scheme"], json!("file"));

			assert_eq!(Payload["authority"], json!("shares"));

			assert_eq!(Payload["path"], json!("/files/c#/p.cs"));

			assert_eq!(Payload["query"], json!(""));

			assert_eq!(Payload["fragment"], json!(""));
		},
	));

	// Oracle: vs/base/test/common/uri.test.ts:217-222.
	Checks.push(Verify(
		"encoded-unicode-path",

		"VSCode::FileSystem::URI.parse",

		Family,

		|| {
			let Payload = crate::VSCode::base::common::uri::URI::parse::Fn(
				"file:///c:/Source/Z%C3%BCrich%20or%20Zurich%20(%CB%88zj%CA%8A%C9%99r%C9%AAk,/Code/resources/app/plugins/c%23/plugin.json",
			);

			assert_eq!(Payload["scheme"], json!("file"));

			assert_eq!(Payload["authority"], json!(""));

			assert_eq!(
				Payload["path"],

				json!(
					"/c:/Source/Zürich or Zurich (ˈzjʊərɪk,/Code/resources/app/plugins/c#/plugin.json"
				)
			);

			assert_eq!(Payload["query"], json!(""));

			assert_eq!(Payload["fragment"], json!(""));
		},
	));

	// Oracle: vs/base/test/common/uri.test.ts:224-229.
	Checks.push(Verify(
		"literal-percent-path",

		"VSCode::FileSystem::URI.parse",

		Family,

		|| {
			let Payload = crate::VSCode::base::common::uri::URI::parse::Fn(
				"file:///c:/test %25/path",
			);

			assert_eq!(Payload["scheme"], json!("file"));

			assert_eq!(Payload["authority"], json!(""));

			assert_eq!(Payload["path"], json!("/c:/test %/path"));

			assert_eq!(Payload["query"], json!(""));

			assert_eq!(Payload["fragment"], json!(""));
		},
	));

	// Oracle: vs/base/test/common/uri.test.ts:231-236.
	Checks.push(Verify(
		"inmemory-empty-path",

		"VSCode::FileSystem::URI.parse",

		Family,

		|| {
			let Payload =
				crate::VSCode::base::common::uri::URI::parse::Fn("inmemory:");

			assert_eq!(Payload["scheme"], json!("inmemory"));

			assert_eq!(Payload["authority"], json!(""));

			assert_eq!(Payload["path"], json!(""));

			assert_eq!(Payload["query"], json!(""));

			assert_eq!(Payload["fragment"], json!(""));
		},
	));

	// Oracle: vs/base/test/common/uri.test.ts:266-285 (scheme characters
	// `+`, `-` and `.` are accepted; a colon-only path yields no authority).
	Checks.push(Verify(
		"scheme-special-characters",

		"VSCode::FileSystem::URI.parse",

		Family,

		|| {
			for (Input, Scheme) in [
				("foo+bar:path", "foo+bar"),
				("foo-bar:path", "foo-bar"),
				("foo.bar:path", "foo.bar"),
			] {
				let Payload =
					crate::VSCode::base::common::uri::URI::parse::Fn(Input);

				assert_eq!(Payload["scheme"], json!(Scheme));

				assert_eq!(Payload["authority"], json!(""));

				assert_eq!(Payload["path"], json!("path"));

				assert_eq!(Payload["query"], json!(""));

				assert_eq!(Payload["fragment"], json!(""));
			}
		},
	));

	// Oracle: vs/base/test/common/uri.test.ts:616-625 (`URI.parse(
	// 'http://localhost:8080/far')` is the first `(de)serialize` value).
	Checks.push(Verify(
		"http-port-and-path",

		"VSCode::FileSystem::URI.parse",

		Family,

		|| {
			let Payload = crate::VSCode::base::common::uri::URI::parse::Fn(
				"http://localhost:8080/far",
			);

			assert_eq!(Payload["scheme"], json!("http"));

			assert_eq!(Payload["authority"], json!("localhost:8080"));

			assert_eq!(Payload["path"], json!("/far"));

			assert_eq!(Payload["query"], json!(""));

			assert_eq!(Payload["fragment"], json!(""));
		},
	));

	// Oracle: vs/base/test/common/uri.test.ts:583-586 (`file://some/%.txt`
	// keeps the malformed `%` escape literal; toString encodes it as `%25`).
	Checks.push(Verify(
		"malformed-percent-escape-passes-through",

		"VSCode::FileSystem::URI.parse",

		Family,

		|| {
			let Payload = crate::VSCode::base::common::uri::URI::parse::Fn(
				"file://some/%.txt",
			);

			assert_eq!(Payload["scheme"], json!("file"));

			assert_eq!(Payload["authority"], json!("some"));

			assert_eq!(Payload["path"], json!("/%.txt"));
		},
	));

	// ------------------------------------------------------------------
	// URI.file payload fields (Windows branches of uri.test.ts)
	// ------------------------------------------------------------------

	// Oracle: vs/base/test/common/uri.test.ts:292-296.
	Checks.push(Windows_Only(
		"windows-drive-path",

		"VSCode::FileSystem::URI.file",

		Family,

		|| {
			let Payload = crate::VSCode::base::common::uri::URI::file::Fn(
				"c:\\test\\drive",
			);

			assert_eq!(Payload["scheme"], json!("file"));

			assert_eq!(Payload["authority"], json!(""));

			assert_eq!(Payload["path"], json!("/c:/test/drive"));

			assert_eq!(Payload["query"], json!(""));

			assert_eq!(Payload["fragment"], json!(""));
		},
	));

	// Oracle: vs/base/test/common/uri.test.ts:14-19 (forward-slash drive path
	// and a preserved trailing slash).
	Checks.push(Windows_Only(
		"windows-drive-forward-slash-and-trailing-slash",

		"VSCode::FileSystem::URI.file",

		Family,

		|| {
			assert_eq!(
				crate::VSCode::base::common::uri::URI::file::Fn("c:/win/path")
					["path"],

				json!("/c:/win/path")
			);

			assert_eq!(
				crate::VSCode::base::common::uri::URI::file::Fn("c:/win/path/")
					["path"],

				json!("/c:/win/path/")
			);
		},
	));

	// Oracle: vs/base/test/common/uri.test.ts:306-312.
	Checks.push(Windows_Only(
		"windows-unc-localhost",

		"VSCode::FileSystem::URI.file",

		Family,

		|| {
			let Payload = crate::VSCode::base::common::uri::URI::file::Fn(
				"\\\\localhost\\c$\\GitDevelopment\\express",
			);

			assert_eq!(Payload["scheme"], json!("file"));

			assert_eq!(Payload["authority"], json!("localhost"));

			assert_eq!(Payload["path"], json!("/c$/GitDevelopment/express"));

			assert_eq!(Payload["query"], json!(""));

			assert_eq!(Payload["fragment"], json!(""));
		},
	));

	// Oracle: vs/base/test/common/uri.test.ts:314-320 (a literal `%` and a
	// literal `%25` in a filesystem path are not percent-decoded by URI.file).
	Checks.push(Windows_Only(
		"windows-literal-percent-in-path",

		"VSCode::FileSystem::URI.file",

		Family,

		|| {
			assert_eq!(
				crate::VSCode::base::common::uri::URI::file::Fn(
					"c:\\test with %\\path",
				)["path"],

				json!("/c:/test with %/path")
			);

			assert_eq!(
				crate::VSCode::base::common::uri::URI::file::Fn(
					"c:\\test with %25\\path",
				)["path"],

				json!("/c:/test with %25/path")
			);
		},
	));

	// ------------------------------------------------------------------
	// URI.file.ToPath (`fsPath` semantics)
	// ------------------------------------------------------------------

	// Oracle: vs/base/test/common/uri.test.ts:439-449.
	Checks.push(Windows_Only(
		"fs-path-drive",

		"VSCode::FileSystem::URI.file.ToPath",

		Family,

		|| {
			assert_eq!(
				crate::VSCode::base::common::uri::URI::file::ToPath::Fn(
					"file:///c:/alex.txt",
				),

				std::path::PathBuf::from("c:\\alex.txt")
			);
		},
	));

	// Oracle: vs/base/test/common/uri.test.ts:450 (percent-decoded Unicode
	// path becomes a native Windows path).
	Checks.push(Windows_Only(
		"fs-path-encoded-unicode",

		"VSCode::FileSystem::URI.file.ToPath",

		Family,

		|| {

			assert_eq!(
				crate::VSCode::base::common::uri::URI::file::ToPath::Fn(
					"file:///c:/Source/Z%C3%BCrich%20or%20Zurich%20(%CB%88zj%CA%8A%C9%99r%C9%AAk,/Code/resources/app/plugins",
				),

				std::path::PathBuf::from(
					"c:\\Source\\Zürich or Zurich (ˈzjʊərɪk,\\Code\\resources\\app\\plugins"
				)
			);
		},
	));

	// Oracle: vs/base/test/common/uri.test.ts:451.
	Checks.push(Windows_Only(
		"fs-path-unc-share",

		"VSCode::FileSystem::URI.file.ToPath",

		Family,

		|| {
			assert_eq!(
				crate::VSCode::base::common::uri::URI::file::ToPath::Fn(
					"file://monacotools/folder/isi.txt",
				),

				std::path::PathBuf::from("\\\\monacotools\\folder\\isi.txt")
			);
		},
	));

	// ------------------------------------------------------------------
	// URI.parse query/fragment and non-hierarchical authority
	// ------------------------------------------------------------------

	// Oracle: vs/base/test/common/uri.test.ts:194-199 (query is split out).
	Checks.push(Verify(
		"parse-splits-query-component",

		"VSCode::FileSystem::URI.parse",

		Family,

		|| {
			let Payload = crate::VSCode::base::common::uri::URI::parse::Fn(
				"http://api/files/test.me?t=1234",
			);

			assert_eq!(Payload["authority"], json!("api"));

			assert_eq!(Payload["path"], json!("/files/test.me"));

			assert_eq!(Payload["query"], json!("t=1234"));
		},
	));

	// Oracle: vs/base/test/common/uri.test.ts:78-83 (`#l12` is a fragment and
	// `%23` decodes into the path).
	Checks.push(Verify(
		"parse-splits-fragment-from-file-uri",

		"VSCode::FileSystem::URI.parse",

		Family,

		|| {
			let Payload = crate::VSCode::base::common::uri::URI::parse::Fn(
				"file://shares/pröjects/c%23/#l12",
			);

			assert_eq!(Payload["authority"], json!("shares"));

			assert_eq!(Payload["path"], json!("/pröjects/c#/"));

			assert_eq!(Payload["fragment"], json!("l12"));
		},
	));

	// Oracle: vs/base/test/common/uri.test.ts:238-243 (a scheme without `//`
	// has no authority).
	Checks.push(Verify(
		"parse-authority-requires-double-slash",

		"VSCode::FileSystem::URI.parse",

		Family,

		|| {
			let Payload = crate::VSCode::base::common::uri::URI::parse::Fn(
				"foo:api/files/test",
			);

			assert_eq!(Payload["authority"], json!(""));

			assert_eq!(Payload["path"], json!("api/files/test"));
		},
	));

	// Oracle: vs/base/test/common/uri.test.ts:352-358, 343-350 (relative path
	// gets a leading slash; the argument is a path, never parsed as a URI).
	Checks.push(Verify(
		"file-relative-path-gets-leading-slash",

		"VSCode::FileSystem::URI.file",

		Family,

		|| {
			assert_eq!(
				crate::VSCode::base::common::uri::URI::file::Fn("a.file")["path"],

				json!("/a.file")
			);

			assert_eq!(
				crate::VSCode::base::common::uri::URI::file::Fn(
					"file://path/to/file",
				)["path"],

				json!("/file://path/to/file")
			);
		},
	));

	// Oracle: vs/base/test/common/uri.test.ts:14-19, 32-40, 510-521, 583-586
	// (path keeps drive case; fsPath lowercases it; malformed escapes stay
	// literal).
	Checks.push(Verify(
		"file-drive-case-and-malformed-escape",

		"VSCode::FileSystem::URI.file",

		Family,

		|| {
			assert_eq!(
				crate::VSCode::base::common::uri::URI::file::Fn("C:/win/path")
					["path"],

				json!("/C:/win/path")
			);

			#[cfg(windows)]
			assert_eq!(
				crate::VSCode::base::common::uri::URI::file::ToPath::Fn(
					"/C:/win/path"
				),

				std::path::PathBuf::from("c:\\win\\path")
			);

			assert_eq!(
				crate::VSCode::base::common::uri::URI::percentDecode::Fn(
					"/some/%A0.txt"
				),

				"/some/%A0.txt"
			);
		},
	));

	// ------------------------------------------------------------------
	// URI.toJSON / URI.revive round trip
	// ------------------------------------------------------------------

	// Oracle: vs/base/test/common/uri.test.ts:616-644 (toJSON/revive preserve
	// scheme, authority, path, query and fragment for
	// `http://localhost:8080/far`).
	Checks.push(Verify(
		"roundtrip-preserves-components",

		"VSCode::FileSystem::URI.revive",

		Family,

		|| {
			let Parsed = crate::VSCode::base::common::uri::URI::parse::Fn(
				"http://localhost:8080/far",
			);

			let Tagged = crate::VSCode::base::common::uri::URI::toJSON::Fn(
				Parsed.clone(),
			);

			let Revived = crate::VSCode::base::common::uri::URI::revive::Fn(
				Some(&Tagged),
			);

			assert_eq!(Revived, Tagged);

			assert_eq!(Revived["$mid"], json!(1));

			assert_eq!(Revived["scheme"], json!("http"));

			assert_eq!(Revived["authority"], json!("localhost:8080"));

			assert_eq!(Revived["path"], json!("/far"));

			assert_eq!(Revived["query"], json!(""));

			assert_eq!(Revived["fragment"], json!(""));
		},
	));

	// Oracle: vs/base/test/common/uri.test.ts:576-581 (`URI.revive({
	// scheme: '' }).scheme === ''`; revival skips validation) and
	// vs/base/common/uri.ts:161-181 (`new URI(components)` defaults every
	// missing or falsy component with `|| _empty`).
	Checks.push(Verify(
		"revive-empty-scheme-stays-empty",

		"VSCode::FileSystem::URI.revive",

		Family,

		|| {
			let Empty = revive::Fn(Some(&json!({ "scheme": "" })));

			assert_eq!(Empty["scheme"], json!(""));

			assert_eq!(Empty["authority"], json!(""));

			assert_eq!(Empty["path"], json!(""));

			assert_eq!(Empty["query"], json!(""));

			assert_eq!(Empty["fragment"], json!(""));
		},
	));

	// Oracle: vs/base/common/uri.ts:161-181 (`this.authority =
	// schemeOrData.authority || _empty`, ...): missing components and falsy
	// JSON values (null, false, 0) become the empty string while a truthy
	// non-string value is kept verbatim.
	Checks.push(Verify(
		"revive-defaults-missing-and-falsy-components",

		"VSCode::FileSystem::URI.revive",

		Family,

		|| {
			assert_eq!(
				revive::Fn(Some(&json!({
					"path": "/x",
					"scheme": "file"
				}))),

				json!({
					"$mid": 1,
					"scheme": "file",
					"authority": "",
					"path": "/x",
					"query": "",
					"fragment": ""
				})
			);

			let Falsy = revive::Fn(Some(&json!({
				"authority": null,
				"fragment": 7,
				"path": false,
				"query": 0,
				"scheme": "file"
			})));

			assert_eq!(Falsy["authority"], json!(""));

			assert_eq!(Falsy["path"], json!(""));

			assert_eq!(Falsy["query"], json!(""));

			assert_eq!(Falsy["fragment"], json!(7));
		},
	));

	// Oracle: vs/base/common/uri.ts:404-419 (`URI.revive` clones the
	// components and `new URI(components)` keeps extra fields; the cached
	// `external`, `fsPath` and `_sep` renderer state survives revival and an
	// existing `$mid` is preserved).
	Checks.push(Verify(
		"revive-preserves-cached-renderer-fields",

		"VSCode::FileSystem::URI.revive",

		Family,

		|| {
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

			let Revived = revive::Fn(Some(&Tagged));

			assert_eq!(Revived, Tagged);

			assert_eq!(Revived["external"], json!("file:///c%3A/win/path"));

			assert_eq!(Revived["fsPath"], json!("c:\\win\\path"));

			assert_eq!(Revived["_sep"], json!(1));
		},
	));

	// ------------------------------------------------------------------
	// URI.toString
	// ------------------------------------------------------------------

	let ToString = "VSCode::FileSystem::URI.toString";

	// Oracle: vs/base/test/common/uri.test.ts:14-19 (`file#toString`),
	// :343-358 (`URI.file` keeps the argument as a path and always emits a
	// leading slash), :367-380 (query-only scheme, upper-case percent
	// escapes and non-HTTP drive-letter lowercasing), :402-406 (reserved and
	// non-ASCII escapes), :481-498 (`file:foo/bar` renders with an
	// authority-less slash) and :583-586 (malformed escapes re-encode as
	// `%25`); `uri.ts:673-742` `_asFormatted`.
	Checks.push(Verify(
		"toString-file-and-scheme-rendering",

		ToString,

		Family,

		|| {
			for (Input, Expected) in [
				("c:/win/path", "file:///c%3A/win/path"),
				("C:/win/path", "file:///c%3A/win/path"),
				("c:/win/path/", "file:///c%3A/win/path/"),
				("/c:/win/path", "file:///c%3A/win/path"),
				("a.file", "file:///a.file"),
			] {
				assert_eq!(
					toString::Fn(&file::Fn(Input)),

					Expected,

					"{Input}"
				);
			}

			assert_eq!(
				toString::Fn(&file::Fn("file://path/to/file")),

				"file:///file%3A//path/to/file"
			);

			assert_eq!(
				toString::Fn(&file::Fn(
					"/Users/jrieken/Code/_samples/18500/Mödel + Other Thîngß/model.js"
				)),

				"file:///Users/jrieken/Code/_samples/18500/M%C3%B6del%20%2B%20Other%20Th%C3%AEng%C3%9F/model.js"
			);

			assert_eq!(
				toString::Fn(&parse::Fn("stuff:?qüery")),

				"stuff:?q%C3%BCery"
			);

			assert_eq!(
				toString::Fn(&parse::Fn("file://sh%c3%a4res/path")),

				"file://sh%C3%A4res/path"
			);

			assert_eq!(
				toString::Fn(&parse::Fn(
					"untitled:c:/Users/jrieken/Code/abc.txt"
				)),

				"untitled:c%3A/Users/jrieken/Code/abc.txt"
			);

			assert_eq!(
				toString::Fn(&parse::Fn(
					"untitled:C:/Users/jrieken/Code/abc.txt"
				)),

				"untitled:c%3A/Users/jrieken/Code/abc.txt"
			);

			assert_eq!(
				toString::Fn(&parse::Fn("file:foo/bar")),

				"file:///foo/bar"
			);

			assert_eq!(
				toString::Fn(&parse::Fn("file://some/%.txt")),

				"file://some/%25.txt"
			);

			assert_eq!(
				toString::Fn(&parse::Fn("file://some/%A0.txt")),

				"file://some/%25A0.txt"
			);
		},
	));

	// Oracle: vs/base/test/common/uri.test.ts:408-437 (port kept, userinfo
	// encoded per component, colon in password encoded as `%3A`) and
	// :710-715 (IPv6 literals keep `[`/`]`/`:` while the host is lowercased).
	Checks.push(Verify(
		"toString-authority-userinfo-port-ipv6",

		ToString,

		Family,

		|| {
			assert_eq!(
				toString::Fn(&parse::Fn("http://localhost:8080/far")),

				"http://localhost:8080/far"
			);

			assert_eq!(
				toString::Fn(&json!({
					"scheme": "http",
					"authority": "löcalhost:8080",
					"path": "/far"
				})),

				"http://l%C3%B6calhost:8080/far"
			);

			for (Input, Expected) in [
				(
					"http://foo:bar@localhost/far",

					"http://foo:bar@localhost/far",
				),
				("http://foo@localhost/far", "http://foo@localhost/far"),
				(
					"http://foo:bAr@localhost:8080/far",

					"http://foo:bAr@localhost:8080/far",
				),
				(
					"http://foo@localhost:8080/far",

					"http://foo@localhost:8080/far",
				),
			] {
				assert_eq!(
					toString::Fn(&parse::Fn(Input)),

					Expected,

					"{Input}"
				);
			}

			assert_eq!(
				toString::Fn(&json!({
					"scheme": "http",
					"authority": "föö:bör@löcalhost:8080",
					"path": "/far"
				})),

				"http://f%C3%B6%C3%B6:b%C3%B6r@l%C3%B6calhost:8080/far"
			);

			assert_eq!(
				toString::Fn(&parse::Fn("http://foo:pa:ss@localhost/far")),

				"http://foo:pa%3Ass@localhost/far"
			);

			assert_eq!(
				parse::Fn(&toString::Fn(&parse::Fn(
					"http://foo:pa:ss@localhost/far"
				)))["authority"],

				json!("foo:pa:ss@localhost")
			);

			for (Input, Expected) in [
				(
					"http://[FEDC:BA98:7654:3210:FEDC:BA98:7654:3210]:80/index.html",

					"http://[fedc:ba98:7654:3210:fedc:ba98:7654:3210]:80/index.html",
				),
				(
					"http://user@[FEDC:BA98:7654:3210:FEDC:BA98:7654:3210]:80/index.html",

					"http://user@[fedc:ba98:7654:3210:fedc:ba98:7654:3210]:80/index.html",
				),
				(
					"http://us[er@[FEDC:BA98:7654:3210:FEDC:BA98:7654:3210]:80/index.html",

					"http://us%5Ber@[fedc:ba98:7654:3210:fedc:ba98:7654:3210]:80/index.html",
				),
			] {
				assert_eq!(
					toString::Fn(&parse::Fn(Input)),

					Expected,

					"{Input}"
				);
			}
		},
	));

	// Oracle: vs/base/test/common/uri.test.ts:377-400 (`http`/`https` keep
	// drive-like path case in normal and minimal form; other schemes
	// lowercase the drive letter).
	Checks.push(Verify(
		"toString-drive-letter-normalization",

		ToString,

		Family,

		|| {
			for Scheme in ["http", "https", "HtTp", "HTTPS"] {
				let Parsed =
					parse::Fn(&format!("{Scheme}://example.test/C:/Secret"));

				let Minimal = format!("{Scheme}://example.test/C:/Secret");

				assert_eq!(
					toString::Fn(&Parsed),

					format!("{Scheme}://example.test/C%3A/Secret"),

					"{Scheme}"
				);

				assert_eq!(
					toString::Fn_With(&Parsed, true),

					Minimal,

					"{Scheme}"
				);

				assert_eq!(
					toString::Fn_With(&parse::Fn(&toString::Fn(&Parsed)), true),

					Minimal,

					"{Scheme}"
				);
			}

			for Scheme in ["file", "untitled", "vscode-remote", "custom"] {
				assert_eq!(
					toString::Fn_With(
						&parse::Fn(&format!("{Scheme}://server/C:/Secret")),

						true
					),

					format!("{Scheme}://server/c:/Secret"),

					"{Scheme}"
				);
			}
		},
	));

	// Oracle: vs/base/test/common/uri.test.ts:93-121 (minimal encoding
	// escapes only `?` and `#` and preserves unchanged runs) and :123-143
	// (minimal and normal serialization are independent of cached forms).
	// Lone UTF-16 surrogates from the upstream table are not representable
	// in a Rust `str` and are omitted.
	Checks.push(Verify(
		"toString-minimal-encoding",

		ToString,

		Family,

		|| {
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
					toString::Fn_With(
						&json!({ "scheme": "test", "path": Path }),

						true
					),

					format!("test:{Expected}"),

					"{Path}"
				);
			}


			assert_eq!(
				toString::Fn_With(
					&json!({ "scheme": "test", "path": format!("prefix?{Suffix}#tail") }),

					true
				),

				format!("test:prefix%3F{Suffix}%23tail")
			);

			let Components = json!({
				"authority": "us?er:pa#ss@EXAMPLE.com:8080",
				"fragment": "fragment?#",
				"path": "/path#before?after",
				"query": "query#part?more",
				"scheme": "foo"
			});

			let Minimal = "foo://us%3Fer:pa%23ss@example.com:8080/path%23before%3Fafter?query%23part%3Fmore#fragment?#";

			let Normal = "foo://us%3Fer:pa%23ss@example.com:8080/path%23before%3Fafter?query%23part%3Fmore#fragment%3F%23";

			assert_eq!(toString::Fn_With(&Components, true), Minimal);

			assert_eq!(toString::Fn(&Components), Normal);

			assert_eq!(toString::Fn_With(&Components, true), Minimal);

			assert_eq!(toString::Fn(&Components), Normal);
		},
	));

	// Oracle: vs/base/test/common/uri.test.ts:62-91 (`http#toString` and
	// `encode=FALSE`), :455-478 (query encoding and parse(toString()) round
	// trip), :500-508 (`toString(true)` keeps hash/query delimiters) and
	// :616-644 (parse -> toString -> parse preserves every component).
	Checks.push(Verify(
		"toString-http-query-fragment-and-roundtrip",

		ToString,

		Family,

		|| {
			assert_eq!(
				toString::Fn(&json!({
					"scheme": "http",
					"authority": "www.example.com",
					"path": "/my/path"
				})),

				"http://www.example.com/my/path"
			);

			assert_eq!(
				toString::Fn(&json!({
					"scheme": "http",
					"authority": "www.EXAMPLE.com",
					"path": "/my/path"
				})),

				"http://www.example.com/my/path"
			);

			// `URI.from({ scheme: 'http', authority: '', path: 'my/path' })`
			// applies `_referenceResolution` in the constructor (uri.ts:175)
			// before rendering; `parse` performs the same resolution for the
			// decoded payload the renderer receives.
			assert_eq!(toString::Fn(&parse::Fn("http:/my/path")), "http:/my/path");

			assert_eq!(
				toString::Fn(&json!({
					"scheme": "http",
					"authority": "",
					"path": "/my/path"
				})),

				"http:/my/path"
			);

			let Query = json!({
				"authority": "example.com",
				"path": "/",
				"query": "test=true",
				"scheme": "http"
			});

			assert_eq!(toString::Fn(&Query), "http://example.com/?test%3Dtrue");

			assert_eq!(
				toString::Fn_With(&Query, true),

				"http://example.com/?test=true"
			);

			let Fragment = json!({
				"authority": "example.com",
				"fragment": "test=true",
				"path": "/",
				"query": "",
				"scheme": "http"
			});

			assert_eq!(toString::Fn(&Fragment), "http://example.com/#test%3Dtrue");

			assert_eq!(
				toString::Fn_With(&Fragment, true),

				"http://example.com/#test=true"
			);

			assert_eq!(
				toString::Fn_With(
					&json!({
						"scheme": "http",
						"path": "/api/files/test.me",
						"query": "t=1234"
					}),

					true
				),

				"http:/api/files/test.me?t=1234"
			);

			let Parsed = parse::Fn("file://shares/pröjects/c%23/#l12");

			assert_eq!(
				toString::Fn(&Parsed),

				"file://shares/pr%C3%B6jects/c%23/#l12"
			);

			assert_eq!(
				toString::Fn_With(&Parsed, true),

				"file://shares/pröjects/c%23/#l12"
			);

			let Minimal_Again = parse::Fn(&toString::Fn_With(&Parsed, true));

			let Normal_Again = parse::Fn(&toString::Fn(&Parsed));

			for Field in ["authority", "path", "query", "fragment"] {
				assert_eq!(
					Minimal_Again[Field], Normal_Again[Field],

					"{Field}"
				);
			}

			let URI = parse::Fn("https://go.microsoft.com/fwlink/?LinkId=518008");

			assert_eq!(
				toString::Fn_With(&URI, true),

				"https://go.microsoft.com/fwlink/?LinkId=518008"
			);

			assert_eq!(
				toString::Fn(&URI),

				"https://go.microsoft.com/fwlink/?LinkId%3D518008"
			);

			assert_eq!(parse::Fn(&toString::Fn(&URI))["query"], URI["query"]);

			let URI = parse::Fn(
				"https://go.microsoft.com/fwlink/?LinkId=518008&foö&ké¥=üü",
			);

			assert_eq!(
				toString::Fn_With(&URI, true),

				"https://go.microsoft.com/fwlink/?LinkId=518008&foö&ké¥=üü"
			);

			assert_eq!(
				toString::Fn(&URI),

				"https://go.microsoft.com/fwlink/?LinkId%3D518008%26fo%C3%B6%26k%C3%A9%C2%A5%3D%C3%BC%C3%BC"
			);

			assert_eq!(
				parse::Fn(&toString::Fn(&URI))["query"],

				json!("LinkId=518008&foö&ké¥=üü")
			);

			assert_eq!(
				toString::Fn_With(
					&parse::Fn(
						"https://twitter.com/search?src=typd&q=%23tag"
					),

					true
				),

				"https://twitter.com/search?src=typd&q=%23tag"
			);

			for Input in [
				"http://localhost:3000/#/foo?bar=baz",
				"http://localhost:3000/foo?bar=baz",
			] {
				assert_eq!(
					toString::Fn_With(&parse::Fn(Input), true),

					Input,

					"{Input}"
				);
			}

			for Value in [
				parse::Fn("http://localhost:8080/far"),
				file::Fn("c:\\test with %25\\c#code"),
				file::Fn("\\\\shäres\\path\\c#\\plugin.json"),
				parse::Fn("http://api/files/test.me?t=1234"),
				parse::Fn("http://api/files/test.me?t=1234#fff"),
				parse::Fn("http://api/files/test.me#fff"),
			] {
				let Rendered = toString::Fn(&Value);

				let Again = parse::Fn(&Rendered);

				for Field in ["scheme", "authority", "path", "query", "fragment"] {
					assert_eq!(
						Again[Field], Value[Field],

						"{Field} of {Rendered}"
					);
				}
			}
		},
	));

	// ------------------------------------------------------------------
	// URI.fsPath
	// ------------------------------------------------------------------

	let FSPath = "VSCode::FileSystem::URI.fsPath";

	// Oracle: vs/base/test/common/uri.test.ts:32-48 (`file#fsPath
	// (win-special)`), :51-60 (authority-only root), :207-215 (`parse`
	// fsPath for drive and UNC URIs), :338-341 (`_:` is not a drive letter),
	// :439-453 (`correctFileUriToFilePath2`) and :717-724 (apostrophes in
	// user directory names). Windows separators follow the vendored
	// `isWindows` branch; `uri.ts:643-668` `uriToFsPath`.
	Checks.push(Windows_Only(
		"fs-path-windows-spelling",

		FSPath,

		Family,

		|| {
			for (Input, Expected) in [
				("c:\\win\\path", "c:\\win\\path"),
				("c:\\win/path", "c:\\win\\path"),
				("c:/win/path", "c:\\win\\path"),
				("c:/win/path/", "c:\\win\\path\\"),
				("C:/win/path", "c:\\win\\path"),
				("/c:/win/path", "c:\\win\\path"),
				("./c/win/path", "\\.\\c\\win\\path"),
			] {
				assert_eq!(fsPath::Fn(&file::Fn(Input)), Expected, "{Input}");
			}

			for (Input, Expected) in [
				("file:///c:/test/me", "c:\\test\\me"),
				(
					"file://shares/files/c%23/p.cs",

					"\\\\shares\\files\\c#\\p.cs"
				),
				(
					"file:///c:/Source/Z%C3%BCrich%20or%20Zurich%20(%CB%88zj%CA%8A%C9%99r%C9%AAk,/Code/resources/app/plugins",

					"c:\\Source\\Zürich or Zurich (ˈzjʊərɪk,\\Code\\resources\\app\\plugins"
				),
				(
					"file://monacotools/folder/isi.txt",

					"\\\\monacotools\\folder\\isi.txt"
				),
				(
					"file://monacotools1/certificates/SSL/",

					"\\\\monacotools1\\certificates\\SSL\\"
				),
				("file:///_:/path", "\\_:\\path"),
				(
					"file:///C:/Users/Abd-al-Haseeb's_Dell/Studio/w3mage/wp-content/database.ht.sqlite",

					"c:\\Users\\Abd-al-Haseeb's_Dell\\Studio\\w3mage\\wp-content\\database.ht.sqlite"
				),
			] {
				assert_eq!(fsPath::Fn(&parse::Fn(Input)), Expected, "{Input}");
			}


			assert_eq!(fsPath::Fn(&parse::Fn(
				"file://%2Fhome%2Fticino%2Fdesktop%2Fcpluscplus%2Ftest.cpp",
			)), "\\");
		},
	));

	// Oracle: vs/base/common/uri.ts:643-668 (`uriToFsPath(uri,
	// keepDriveLetterCasing)`: when the flag is true the drive letter keeps
	// its case and the leading slash is still dropped; the default
	// lowercases it).
	Checks.push(Windows_Only(
		"fs-path-keep-drive-letter-casing",

		FSPath,

		Family,

		|| {
			assert_eq!(
				fsPath::Fn_With(&file::Fn("C:/win/path"), true),

				"C:\\win\\path"
			);

			assert_eq!(
				fsPath::Fn_With(&parse::Fn("file:///C:/alex.txt"), true),

				"C:\\alex.txt"
			);

			assert_eq!(
				fsPath::Fn_With(&parse::Fn("file:///c:/alex.txt"), true),

				"c:\\alex.txt"
			);

			assert_eq!(
				fsPath::Fn(&parse::Fn("file:///C:/alex.txt")),

				"c:\\alex.txt"
			);

			// The UNC branch precedes the drive-letter branch.
			assert_eq!(
				fsPath::Fn_With(
					&parse::Fn("file://shares/files/c%23/p.cs"),

					true
				),

				"\\\\shares\\files\\c#\\p.cs"
			);
		},
	));

	// Oracle: vs/base/common/uri.ts:643-668 (only `file` URIs with a
	// non-empty authority and a path longer than one code unit take the UNC
	// branch; other schemes keep the drive-letter/separator rules) and
	// uri.test.ts:51-60, :338-341.
	Checks.push(Windows_Only(
		"fs-path-non-file-schemes-and-root",

		FSPath,

		Family,

		|| {
			assert_eq!(
				fsPath::Fn(&parse::Fn("untitled:Untitled-1")),

				"Untitled-1"
			);

			assert_eq!(
				fsPath::Fn(&parse::Fn("git:/c:/repo/file.ts")),

				"c:\\repo\\file.ts"
			);

			assert_eq!(
				fsPath::Fn(&json!({
					"scheme": "inmemory",
					"authority": "server",
					"path": "/a/b"
				})),

				"\\a\\b"
			);

			assert_eq!(
				fsPath::Fn(&json!({
					"scheme": "file",
					"authority": "server",
					"path": "/"
				})),

				"\\"
			);
		},
	));

	Checks.extend(Service_Checks());

	Suite::new("VSCode::FileSystem", Family, Checks)
}

/// File-service checks through the `ReactorCommands` fast path.
#[cfg(feature = "ReactorCommands")]
fn Service_Checks() -> Vec<Check> {

	use base64::{Engine as _, engine::general_purpose::STANDARD as B64};

	use serde_json::Value;

	use crate::IPC::{
		CommandRuntime::{Dispatch::Try::Fn as Dispatch_Try, Slice},
		ReactorConformance::Runtime::{Run, TempDirectory},
	};

	let Family = "VSCode::FileSystem";

	Run(async move {
		let Dir = TempDirectory::Fn("vscode-filesystem");

		let Sub = Dir.join("service");

		std::fs::create_dir(&Sub).expect("create VS Code file-service fixture");

		let mut Checks:Vec<Check> = Vec::new();

		// Oracle: vs/platform/files/test/node/diskFileSystemProvider.test.ts:
		// 106-111 (readFile reads regular files) and the file-service
		// write/read round trip it exercises.
		let Roundtrip = Sub.join("roundtrip.txt");

		let Roundtrip_Text = Roundtrip.to_string_lossy().into_owned();

		let Written = Dispatch_Try::<Slice::File>(
			"file:writeFile",

			&[json!(Roundtrip_Text.clone()), json!("contents")],
		)
		.await;

		let Read =
			Dispatch_Try::<Slice::File>("file:readFile", &[json!(Roundtrip_Text)]).await;

		Checks.push(Verify(
			"write-then-read-roundtrip",

			"VSCode::FileSystem::file:writeFile",

			Family,

			|| {
				assert!(
					matches!(&Written, Some(Ok(_))),

					"file:writeFile must succeed, got {Written:?}"
				);

				assert_eq!(
					B64.decode(
						Read.expect("file:readFile must be routed")
							.expect("file:readFile must succeed")
							.get("buffer")
							.and_then(Value::as_str)
							.expect(
								"file:readFile must return a base64 buffer"
							)
					)
					.expect("buffer must be valid base64"),

					b"contents".to_vec()
				);
			},
		));

		// Oracle: vs/platform/files/test/node/diskFileSystemProvider.test.ts:
		// 106-111.
		let Regular = Sub.join("regular.txt");

		std::fs::write(&Regular, b"contents")
			.expect("write regular file fixture");

		let Regular_Text = Regular.to_string_lossy().into_owned();

		let Read_Regular =
			Dispatch_Try::<Slice::File>("file:readFile", &[json!(Regular_Text)]).await;

		Checks.push(Verify(
			"reads-regular-file-bytes",

			"VSCode::FileSystem::file:readFile",

			Family,

			|| {
				assert_eq!(
					B64.decode(
						Read_Regular
							.expect("file:readFile must be routed")
							.expect("file:readFile must succeed")
							.get("buffer")
							.and_then(Value::as_str)
							.expect(
								"file:readFile must return a base64 buffer"
							)
					)
					.expect("buffer must be valid base64"),

					b"contents".to_vec()
				);
			},
		));

		// Oracle: file-service existence reflects the filesystem; a deleted
		// resource is absent (the DELETED branch of
		// vs/platform/files/test/common/files.test.ts:15-67).
		let Exists_File = Sub.join("exists.txt");

		std::fs::write(&Exists_File, b"present").expect("write exists fixture");

		let Exists_Text = Exists_File.to_string_lossy().into_owned();

		let Exists_Before =
			Dispatch_Try::<Slice::File>("file:exists", &[json!(Exists_Text.clone())]).await;

		let Deleted =
			Dispatch_Try::<Slice::File>("file:delete", &[json!(Exists_Text.clone())]).await;

		let Exists_After =
			Dispatch_Try::<Slice::File>("file:exists", &[json!(Exists_Text)]).await;

		Checks.push(Verify(
			"exists-true-then-false-after-delete",

			"VSCode::FileSystem::file:exists",

			Family,

			|| {
				assert_eq!(Exists_Before, Some(Ok(json!(true))));

				assert!(
					matches!(&Deleted, Some(Ok(_))),

					"file:delete must succeed, got {Deleted:?}"
				);

				assert_eq!(Exists_After, Some(Ok(json!(false))));
			},
		));

		// Oracle: vs/platform/files/test/node/diskFileSystemProvider.test.ts:
		// 113-118 (realpath reports missing paths as a filesystem error).
		let Missing_Text =
			Sub.join("removed-checkout").to_string_lossy().into_owned();

		let Realpath =
			Dispatch_Try::<Slice::File>("file:realpath", &[json!(Missing_Text)]).await;

		Checks.push(Verify(
			"missing-path-is-an-error",

			"VSCode::FileSystem::file:realpath",

			Family,

			|| {
				assert!(
					matches!(&Realpath, Some(Err(_))),

					"file:realpath on a missing path must be a filesystem error, got {Realpath:?}"
				);
			},
		));

		// Oracle: vs/platform/files/common/files.ts:460-480 (`FileType.File =
		// 1`, `FileType.Directory = 2`) and :706 (`readdir` returns `[name,
		// type]` pairs); nested directory creation is `file:mkdir`'s recursive
		// contract.
		let Root = Sub.join("tree");

		let Nested = Root.join("child");

		let Mkdir = Dispatch_Try::<Slice::File>(
			"file:mkdir",

			&[json!(Nested.to_string_lossy().into_owned())],
		)
		.await;

		std::fs::write(Root.join("a.txt"), b"a")
			.expect("write readdir fixture");

		let Listed = Dispatch_Try::<Slice::File>(
			"file:readdir",

			&[json!(Root.to_string_lossy().into_owned())],
		)
		.await;

		Checks.push(Verify(
			"creates-nested-directory-then-lists-file-types",

			"VSCode::FileSystem::file:mkdir",

			Family,

			|| {
				assert!(
					matches!(&Mkdir, Some(Ok(_))),

					"file:mkdir must succeed, got {Mkdir:?}"
				);

				assert!(
					Nested.is_dir(),

					"file:mkdir must create the nested directory"
				);

				assert_eq!(
					Listed
						.expect("file:readdir must be routed")
						.expect("file:readdir must succeed"),

					json!([["a.txt", 1], ["child", 2]])
				);
			},
		));

		Checks
	})
}

/// Reports one `Unsupported` check when the file-service wires are not
/// compiled.
#[cfg(not(feature = "ReactorCommands"))]
fn Service_Checks() -> Vec<Check> {

	vec![Check::Unsupported(
		"VSCode::FileSystem::file-service/feature-off",

		"VSCode::FileSystem::file-service",

		"VSCode::FileSystem",

		"ReactorCommands not compiled: no file-service wires are available to exercise",
	)]
}
