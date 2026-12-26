//! # LibraryMountain::IPC::ReactorConformance::VSCode::FileSystem: VS Code URI/path and file-service oracles
//!
//! ## Contract
//!
//! - Suite name and family are `VSCode::FileSystem`.
//! - URI checks assert Mountain's public
//!   `VSCode::base::common::uri::URI::{percentDecode, parse, file,
//!   file::ToPath, toJSON, revive}` helpers against expected values copied from
//!   `Dependency/Microsoft/Dependency/Editor/src/vs/base/test/common/uri.test.
//!   ts` (cited per check).
//! - Windows path-spelling checks follow the vendored test's `isWindows` branch
//!   and report `Unsupported` on other platforms.
//! - File-service checks exercise `ReactorCommands::Dispatch::Try::Fn` for
//!   `file:writeFile`, `file:readFile`, `file:exists`, `file:delete`,
//!   `file:realpath`, `file:mkdir` and `file:readdir` against expectations
//!   derived from `platform/files/test/node/diskFileSystemProvider.test.ts` and
//!   `platform/files/common/files.ts` (`FileType` and `readdir`). They report
//!   one `Unsupported` check when `ReactorCommands` is not compiled.
//!
//! ## Limits
//!
//! - Only the decoded URI payload fields are asserted; Mountain's canonical URL
//!   renderer does not percent-encode a drive colon the way VS Code's
//!   `toString()` does, so that surface is not asserted here.
//! - Known divergences (query/fragment parsing, malformed percent escapes,
//!   relative path leading slash, drive-letter lowercasing) live in
//!   `VSCode::FileSystemGaps`, not in this parity suite.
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
			let Input = "/c:/Source/Z%C3%BCrich%20or%20Zurich%20(%CB%88zj%CA%8A%C9%99r%C9%AAk,/Code/resources/app/plugins/c%23/plugin.json";

			let Expected = "/c:/Source/Zürich or Zurich (ˈzjʊərɪk,/Code/resources/app/plugins/c#/plugin.json";

			assert_eq!(
				crate::VSCode::base::common::uri::URI::percentDecode::Fn(Input),

				Expected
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
			let Plain =
				crate::VSCode::base::common::uri::URI::file::Fn("c:/win/path");

			assert_eq!(Plain["path"], json!("/c:/win/path"));

			let Trailing =
				crate::VSCode::base::common::uri::URI::file::Fn("c:/win/path/");

			assert_eq!(Trailing["path"], json!("/c:/win/path/"));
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
			let Literal = crate::VSCode::base::common::uri::URI::file::Fn(
				"c:\\test with %\\path",
			);

			assert_eq!(Literal["path"], json!("/c:/test with %/path"));

			let Escaped = crate::VSCode::base::common::uri::URI::file::Fn(
				"c:\\test with %25\\path",
			);

			assert_eq!(Escaped["path"], json!("/c:/test with %25/path"));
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
			let Path = crate::VSCode::base::common::uri::URI::file::ToPath::Fn(
				"file:///c:/alex.txt",
			);

			assert_eq!(Path, std::path::PathBuf::from("c:\\alex.txt"));
		},
	));

	// Oracle: vs/base/test/common/uri.test.ts:450 (percent-decoded Unicode
	// path becomes a native Windows path).
	Checks.push(Windows_Only(
		"fs-path-encoded-unicode",

		"VSCode::FileSystem::URI.file.ToPath",

		Family,

		|| {
			let Path =
				crate::VSCode::base::common::uri::URI::file::ToPath::Fn(
					"file:///c:/Source/Z%C3%BCrich%20or%20Zurich%20(%CB%88zj%CA%8A%C9%99r%C9%AAk,/Code/resources/app/plugins",
				);

			assert_eq!(
				Path,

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
			let Path = crate::VSCode::base::common::uri::URI::file::ToPath::Fn(
				"file://monacotools/folder/isi.txt",
			);

			assert_eq!(
				Path,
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
			let Relative =
				crate::VSCode::base::common::uri::URI::file::Fn("a.file");

			assert_eq!(Relative["path"], json!("/a.file"));

			let Literal = crate::VSCode::base::common::uri::URI::file::Fn(
				"file://path/to/file",
			);

			assert_eq!(Literal["path"], json!("/file://path/to/file"));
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
			let Drive =
				crate::VSCode::base::common::uri::URI::file::Fn("C:/win/path");

			assert_eq!(Drive["path"], json!("/C:/win/path"));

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

	Checks.extend(Service_Checks());

	Suite::new("VSCode::FileSystem", Family, Checks)
}

/// File-service checks through the `ReactorCommands` fast path.
#[cfg(feature = "ReactorCommands")]
fn Service_Checks() -> Vec<Check> {
	use base64::{Engine as _, engine::general_purpose::STANDARD as B64};
	use serde_json::Value;

	use crate::IPC::{
		ReactorCommands::Dispatch::Try::Fn as Dispatch_Try,
		ReactorConformance::Runtime::{Run, TempDir},
	};

	let Family = "VSCode::FileSystem";

	Run(async move {
		let Dir = TempDir::Fn("vscode-filesystem");

		let Sub = Dir.join("service");

		std::fs::create_dir(&Sub).expect("create VS Code file-service fixture");

		let mut Checks:Vec<Check> = Vec::new();

		// Oracle: vs/platform/files/test/node/diskFileSystemProvider.test.ts:
		// 106-111 (readFile reads regular files) and the file-service
		// write/read round trip it exercises.
		let Roundtrip = Sub.join("roundtrip.txt");

		let Roundtrip_Text = Roundtrip.to_string_lossy().into_owned();

		let Written = Dispatch_Try(
			"file:writeFile",
			&[json!(Roundtrip_Text.clone()), json!("contents")],
		)
		.await;

		let Read =
			Dispatch_Try("file:readFile", &[json!(Roundtrip_Text)]).await;

		Checks.push(Verify(
			"write-then-read-roundtrip",
			"VSCode::FileSystem::file:writeFile",
			Family,
			|| {
				assert!(
					matches!(&Written, Some(Ok(_))),
					"file:writeFile must succeed, got {Written:?}"
				);

				let Body = Read
					.expect("file:readFile must be routed")
					.expect("file:readFile must succeed");

				let Encoded = Body
					.get("buffer")
					.and_then(Value::as_str)
					.expect("file:readFile must return a base64 buffer");

				let Bytes =
					B64.decode(Encoded).expect("buffer must be valid base64");

				assert_eq!(Bytes, b"contents".to_vec());
			},
		));

		// Oracle: vs/platform/files/test/node/diskFileSystemProvider.test.ts:
		// 106-111.
		let Regular = Sub.join("regular.txt");

		std::fs::write(&Regular, b"contents")
			.expect("write regular file fixture");

		let Regular_Text = Regular.to_string_lossy().into_owned();

		let Read_Regular =
			Dispatch_Try("file:readFile", &[json!(Regular_Text)]).await;

		Checks.push(Verify(
			"reads-regular-file-bytes",
			"VSCode::FileSystem::file:readFile",
			Family,
			|| {
				let Body = Read_Regular
					.expect("file:readFile must be routed")
					.expect("file:readFile must succeed");

				let Encoded = Body
					.get("buffer")
					.and_then(Value::as_str)
					.expect("file:readFile must return a base64 buffer");

				let Bytes =
					B64.decode(Encoded).expect("buffer must be valid base64");

				assert_eq!(Bytes, b"contents".to_vec());
			},
		));

		// Oracle: file-service existence reflects the filesystem; a deleted
		// resource is absent (the DELETED branch of
		// vs/platform/files/test/common/files.test.ts:15-67).
		let Exists_File = Sub.join("exists.txt");

		std::fs::write(&Exists_File, b"present").expect("write exists fixture");

		let Exists_Text = Exists_File.to_string_lossy().into_owned();

		let Exists_Before =
			Dispatch_Try("file:exists", &[json!(Exists_Text.clone())]).await;

		let Deleted =
			Dispatch_Try("file:delete", &[json!(Exists_Text.clone())]).await;

		let Exists_After =
			Dispatch_Try("file:exists", &[json!(Exists_Text)]).await;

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
			Dispatch_Try("file:realpath", &[json!(Missing_Text)]).await;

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

		let Mkdir = Dispatch_Try(
			"file:mkdir",
			&[json!(Nested.to_string_lossy().into_owned())],
		)
		.await;

		std::fs::write(Root.join("a.txt"), b"a")
			.expect("write readdir fixture");

		let Listed = Dispatch_Try(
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

				let Entries = Listed
					.expect("file:readdir must be routed")
					.expect("file:readdir must succeed");

				assert_eq!(Entries, json!([["a.txt", 1], ["child", 2]]));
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
