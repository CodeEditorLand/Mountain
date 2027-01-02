//! # LibraryMountain::IPC::ReactorConformance::Filesystem::Readdir: `file:readdir` differential cases
//!
//! ## Contract
//!
//! - Cases: a directory holding two files, one subdirectory and one nested
//!   file; missing path argument error parity; missing directory error parity.
//! - Entry arrays are compared exactly, including the native handler's sorted
//!   order and `File=1`/`Directory=2` type codes.
//!
//! ## Limits
//!
//! - Symbolic links are not created because creating them may require elevated
//!   privileges on Windows.

/// Builds every `file:readdir` differential check.
pub(super) async fn Cases(Dir: &TempDirectory, Wire: &str) -> Vec<Check> {
	use crate::IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileReaddirNative::Fn as FileReaddirNative;

	let mut Checks = Vec::new();

	let Sub = Dir.join("readdir");

	std::fs::create_dir(&Sub).expect("create readdir fixture");

	std::fs::write(Sub.join("b.txt"), b"b").expect("write readdir fixture b");

	std::fs::write(Sub.join("a.txt"), b"a").expect("write readdir fixture a");

	std::fs::create_dir(Sub.join("child")).expect("create readdir child");

	std::fs::write(Sub.join("child").join("nested.txt"), b"nested")
		.expect("write readdir nested fixture");

	Checks.push(
		Compare::Fn(
			Wire,
			"directory-entries",
			&[json!(Sub.to_string_lossy().into_owned())],
			FileReaddirNative,
		)
		.await,
	);

	Checks.push(
		Compare::Fn(Wire, "missing-path-argument", &[], FileReaddirNative)
			.await,
	);

	Checks.push(
		Compare::Fn(
			Wire,
			"missing-directory",
			&[json!(Sub.join("absent").to_string_lossy().into_owned())],
			FileReaddirNative,
		)
		.await,
	);

	Checks
}

use Reactor::Conformance::Check::Check;
use serde_json::json;

use super::{super::Runtime::TempDirectory, Compare};
