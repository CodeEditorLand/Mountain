//! # LibraryMountain::IPC::ReactorConformance::Filesystem::Mkdir: `file:mkdir` detached-path cases
//!
//! ## Contract
//!
//! - Cases: single directory, nested recursive directory, idempotent existing
//!   directory, blocked parent (regular file), URI object input, missing path
//!   argument and malformed path argument.
//! - Success requires `Some(Ok(null))` plus the directory existing; errors
//!   require the documented native message (exact for argument validation,
//!   `"Failed to mkdir: "` prefix for OS failures).
//!
//! ## Limits
//!
//! - The native `FileMkdirNative::Fn` requires an `ApplicationRunTime`; this
//!   suite certifies the detached fast path against the documented native
//!   contract instead of invoking the native handler.

use Reactor::Conformance::Check;

use serde_json::json;

use super::{super::Runtime::TempDirectory, Detached};

/// Builds every `file:mkdir` detached-path check.
pub(super) async fn Cases(Dir:&TempDirectory, Wire:&str) -> Vec<Check> {

	let Sub = Dir.join("mkdir");

	std::fs::create_dir(&Sub).expect("create mkdir fixture directory");

	let mut Checks = Vec::new();

	// Single directory.
	{
		let Path = Sub.join("single");

		let Text = Path.to_string_lossy().into_owned();

		let Outcome = Detached::Try(Wire, &[json!(Text.clone())]).await;

		let mut Problems = Vec::new();

		Detached::Expect_Null(
			&Outcome,

			"creates-single-directory",

			&mut Problems,
		);

		if !Path.is_dir() {
			Problems.push(format!(
				"creates-single-directory: {Text} is not a directory"
			));
		}

		Checks.push(Detached::Verdict(
			Wire,

			"creates-single-directory",

			Problems,
		));
	}

	// Nested directory tree.
	{
		let Path = Sub.join("nested").join("a").join("b").join("c");

		let Text = Path.to_string_lossy().into_owned();

		let Outcome = Detached::Try(Wire, &[json!(Text.clone())]).await;

		let mut Problems = Vec::new();

		Detached::Expect_Null(
			&Outcome,

			"creates-nested-recursively",

			&mut Problems,
		);

		if !Path.is_dir() {
			Problems.push(format!(
				"creates-nested-recursively: {Text} is not a directory"
			));
		}

		Checks.push(Detached::Verdict(
			Wire,

			"creates-nested-recursively",

			Problems,
		));
	}

	// Existing directory is idempotent.
	{
		let Path = Sub.join("existing");

		std::fs::create_dir(&Path).expect("create existing fixture");

		let Text = Path.to_string_lossy().into_owned();

		let Outcome = Detached::Try(Wire, &[json!(Text.clone())]).await;

		let mut Problems = Vec::new();

		Detached::Expect_Null(
			&Outcome,

			"existing-directory-is-idempotent",

			&mut Problems,
		);

		if !Path.is_dir() {
			Problems.push(format!(
				"existing-directory-is-idempotent: {Text} is not a directory"
			));
		}

		Checks.push(Detached::Verdict(
			Wire,

			"existing-directory-is-idempotent",

			Problems,
		));
	}

	// Parent path is a regular file.
	{
		let Blocker = Sub.join("blocker");

		std::fs::write(&Blocker, b"x").expect("write mkdir blocker");

		let Child = Blocker.join("child");

		let Outcome =
			Detached::Try(Wire, &[json!(Child.to_string_lossy())]).await;

		let mut Problems = Vec::new();

		Detached::Expect_Error_Prefix(
			&Outcome,

			"blocked-by-regular-file",

			"Failed to mkdir: ",

			&mut Problems,
		);

		if Child.exists() {
			Problems.push(
				"blocked-by-regular-file: child directory was created"
					.to_string(),
			);
		}

		Checks.push(Detached::Verdict(
			Wire,

			"blocked-by-regular-file",

			Problems,
		));
	}

	// URI object input.
	{
		let Path = Sub.join("uri");

		let Outcome = Detached::Try(
			Wire,

			&[json!({
				"fsPath": Path.to_string_lossy(),
				"scheme": "file",
			})],
		)
		.await;

		let mut Problems = Vec::new();

		Detached::Expect_Null(&Outcome, "uri-object-input", &mut Problems);

		if !Path.is_dir() {
			Problems.push(
				"uri-object-input: directory was not created".to_string(),
			);
		}

		Checks.push(Detached::Verdict(Wire, "uri-object-input", Problems));
	}

	// Missing path argument.
	{
		let Outcome = Detached::Try(Wire, &[]).await;

		let mut Problems = Vec::new();

		Detached::Expect_Error(
			&Outcome,

			"missing-path-argument",

			"Missing directory path",

			&mut Problems,
		);

		Checks.push(Detached::Verdict(Wire, "missing-path-argument", Problems));
	}

	// Malformed path argument.
	{
		let Outcome = Detached::Try(Wire, &[json!(42)]).await;

		let mut Problems = Vec::new();

		Detached::Expect_Error(
			&Outcome,

			"malformed-path-argument",

			"File path must be a string or URI object with path/fsPath field",

			&mut Problems,
		);

		Checks.push(Detached::Verdict(
			Wire,

			"malformed-path-argument",

			Problems,
		));
	}

	Checks
}
