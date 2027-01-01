//! # LibraryMountain::IPC::ReactorConformance::Filesystem::Stat: `file:stat` differential cases
//!
//! ## Contract
//!
//! - Cases: regular-file metadata, directory metadata (type 2), missing path
//!   argument error parity, and missing file error parity.
//! - Metadata is compared exactly: the native and fast paths stat the same
//!   untouched file sequentially, so `ctime`/`mtime`/`size`/`type` agree.
//!
//! ## Limits
//!
//! - The directory fixture is dedicated to this module so other fixtures cannot
//!   change its timestamps between the two calls.

use Reactor::Conformance::Check;

use serde_json::json;

use super::{super::Runtime::TempDirectory, Compare};

/// Builds every `file:stat` differential check.
pub(super) async fn Cases(Dir:&TempDirectory, Wire:&str) -> Vec<Check> {

	use crate::IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileStatNative::Fn as FileStatNative;

	let mut Checks = Vec::new();

	let File = Dir.join("stat-file.txt");

	std::fs::write(&File, b"hello").expect("write stat fixture");

	Checks.push(
		Compare::Fn(
			Wire,

			"file-metadata",

			&[json!(File.to_string_lossy().into_owned())],

			FileStatNative,
		)
		.await,
	);

	let Sub = Dir.join("stat-dir");

	std::fs::create_dir(&Sub).expect("create stat directory fixture");

	Checks.push(
		Compare::Fn(
			Wire,

			"directory-metadata",

			&[json!(Sub.to_string_lossy().into_owned())],

			FileStatNative,
		)
		.await,
	);

	Checks.push(
		Compare::Fn(Wire, "missing-path-argument", &[], FileStatNative).await,
	);

	Checks.push(
		Compare::Fn(
			Wire,

			"missing-file",

			&[json!(Dir.join_text("absent-stat.txt"))],

			FileStatNative,
		)
		.await,
	);

	Checks
}
