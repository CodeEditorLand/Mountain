//! # LibraryMountain::IPC::ReactorConformance::Filesystem::ReadFile: `file:readFile` differential cases
//!
//! ## Contract
//!
//! - Cases: binary bytes including `0` and `255`, URI object input, missing
//!   path argument error parity, and missing file error parity.
//! - Every case compares `FileReadNative::Fn` with the fast path through
//!   `Compare::Fn`.
//!
//! ## Limits
//!
//! - Fixture bytes are small and written once per suite run.

use Reactor::Conformance::Check;

use serde_json::json;

use super::{super::Runtime::TempDirectory, Compare};

/// Builds every `file:readFile` differential check.
pub(super) async fn Cases(Dir:&TempDirectory, Wire:&str) -> Vec<Check> {

	use crate::IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileReadNative::Fn as FileReadNative;

	let mut Checks = Vec::new();

	let File = Dir.join("read-payload.bin");

	std::fs::write(&File, &{
		let Eliminated:Vec<u8> =
			vec![0, 1, 2, 3, 250, 251, 252, b'h', b'i', 255];

		Eliminated
	})
	.expect("write readFile fixture");

	let PathText = File.to_string_lossy().into_owned();

	Checks.push(
		Compare::Fn(
			Wire,

			"binary-bytes",

			&[json!(PathText.clone())],

			FileReadNative,
		)
		.await,
	);

	Checks.push(
		Compare::Fn(
			Wire,

			"uri-object-input",

			&[json!({ "fsPath":PathText, "scheme":"file" })],

			FileReadNative,
		)
		.await,
	);

	Checks.push(
		Compare::Fn(Wire, "missing-path-argument", &[], FileReadNative).await,
	);

	Checks.push(
		Compare::Fn(
			Wire,

			"missing-file",

			&[json!(Dir.join_text("absent-read.bin"))],

			FileReadNative,
		)
		.await,
	);

	Checks
}
