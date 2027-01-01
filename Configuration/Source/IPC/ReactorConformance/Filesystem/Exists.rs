//! # LibraryMountain::IPC::ReactorConformance::Filesystem::Exists: `file:exists` differential cases
//!
//! ## Contract
//!
//! - Cases: existing file, missing file, existing directory, URI object input,
//!   missing path argument error parity, and malformed path argument error
//!   parity.
//! - Outcomes are compared exactly against `FileExistsNative::Fn`.
//!
//! ## Limits
//!
//! - I/O-error propagation (permission denied and similar) is not forced
//!   because it is platform- and privilege-dependent.

use Reactor::Conformance::Check;

use serde_json::json;

use super::{super::Runtime::TempDirectory, Compare};

/// Builds every `file:exists` differential check.
pub(super) async fn Cases(Dir:&TempDirectory, Wire:&str) -> Vec<Check> {

	use crate::IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileExistsNative::Fn as FileExistsNative;

	let mut Checks = Vec::new();

	let Sub = Dir.join("exists");

	std::fs::create_dir(&Sub).expect("create exists fixture");

	let File = Sub.join("present.txt");

	std::fs::write(&File, b"hello").expect("write exists fixture");

	let FileText = File.to_string_lossy().into_owned();

	Checks.push(
		Compare::Fn(
			Wire,

			"existing-file",

			&[json!(FileText.clone())],

			FileExistsNative,
		)
		.await,
	);

	Checks.push(
		Compare::Fn(
			Wire,

			"missing-file",

			&[json!(Sub.join("absent.txt").to_string_lossy().into_owned())],

			FileExistsNative,
		)
		.await,
	);

	Checks.push(
		Compare::Fn(
			Wire,

			"existing-directory",

			&[json!(Sub.to_string_lossy().into_owned())],

			FileExistsNative,
		)
		.await,
	);

	Checks.push(
		Compare::Fn(
			Wire,

			"uri-object-input",

			&[json!({ "fsPath":FileText, "scheme":"file" })],

			FileExistsNative,
		)
		.await,
	);

	Checks.push(
		Compare::Fn(Wire, "missing-path-argument", &[], FileExistsNative).await,
	);

	Checks.push(
		Compare::Fn(
			Wire,

			"malformed-path-argument",

			&[json!(42)],

			FileExistsNative,
		)
		.await,
	);

	Checks
}
