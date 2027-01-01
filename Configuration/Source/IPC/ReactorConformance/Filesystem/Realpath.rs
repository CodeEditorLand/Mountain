//! # LibraryMountain::IPC::ReactorConformance::Filesystem::Realpath: `file:realpath` differential cases
//!
//! ## Contract
//!
//! - Cases: existing file, URI object input, missing path argument error parity
//!   (the native handler says `"Missing path"`), and missing file error parity.
//! - Outcomes are compared exactly against `FileRealpath::Fn`.
//!
//! ## Limits
//!
//! - Canonicalization may resolve symlinks in the temp directory's ancestors;
//!   both paths canonicalize the same input so the results agree.

use Reactor::Conformance::Check;

use serde_json::json;

use super::{super::Runtime::TempDirectory, Compare};

/// Builds every `file:realpath` differential check.
pub(super) async fn Cases(Dir:&TempDirectory, Wire:&str) -> Vec<Check> {

	use crate::IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileRealpath::Fn as FileRealpath;

	let mut Checks = Vec::new();

	let Sub = Dir.join("realpath");

	std::fs::create_dir(&Sub).expect("create realpath fixture");

	let File = Sub.join("present.txt");

	std::fs::write(&File, b"hello").expect("write realpath fixture");

	let FileText = File.to_string_lossy().into_owned();

	Checks.push(
		Compare::Fn(
			Wire,

			"existing-file",

			&[json!(FileText.clone())],

			FileRealpath,
		)
		.await,
	);

	Checks.push(
		Compare::Fn(
			Wire,

			"uri-object-input",

			&[json!({ "fsPath":FileText, "scheme":"file" })],

			FileRealpath,
		)
		.await,
	);

	Checks.push(
		Compare::Fn(Wire, "missing-path-argument", &[], FileRealpath).await,
	);

	Checks.push(
		Compare::Fn(
			Wire,

			"missing-file",

			&[json!(
				Sub.join("does-not-exist.txt").to_string_lossy().into_owned()
			)],

			FileRealpath,
		)
		.await,
	);

	Checks
}
