//! # LibraryMountain::IPC::ReactorConformance::Filesystem::Delete: `file:delete` detached-path cases
//!
//! ## Contract
//!
//! - Cases: existing-file delete, recursive directory delete, URI object input,
//!   missing-file failure, non-recursive non-empty directory refusal, missing
//!   path argument and malformed path argument.
//! - Success requires `Some(Ok(null))` plus the expected filesystem state;
//!   errors require the documented native error message (exact for argument
//!   validation, `"Failed to delete: "` prefix plus the path for OS failures).
//!
//! ## Limits
//!
//! - The native `FileDeleteNative::Fn` requires an `ApplicationRunTime`; this
//!   suite certifies the detached fast path against the documented native
//!   contract instead of invoking the native handler.

use Reactor::Conformance::Check;

use serde_json::json;

use super::{super::Runtime::TempDirectory, Detached};

/// Builds every `file:delete` detached-path check.
pub(super) async fn Cases(Dir:&TempDirectory, Wire:&str) -> Vec<Check> {

	let Sub = Dir.join("delete");

	std::fs::create_dir(&Sub).expect("create delete fixture directory");

	let mut Checks = Vec::new();

	// Existing file.
	{
		let Path = Sub.join("file.txt");

		std::fs::write(&Path, b"delete-me").expect("write delete fixture");

		let Text = Path.to_string_lossy().into_owned();

		let Outcome = Detached::Try(Wire, &[json!(Text.clone())]).await;

		let mut Problems = Vec::new();

		Detached::Expect_Null(&Outcome, "existing-file", &mut Problems);

		if Path.exists() {
			Problems.push(format!(
				"existing-file: {Text} still exists after delete"
			));
		}

		Checks.push(Detached::Verdict(Wire, "existing-file", Problems));
	}

	// Recursive directory tree.
	{
		let Tree = Sub.join("tree");

		std::fs::create_dir_all(Tree.join("sub")).expect("create delete tree");

		std::fs::write(Tree.join("sub").join("nested.txt"), b"nested")
			.expect("write nested delete fixture");

		std::fs::write(Tree.join("top.txt"), b"top")
			.expect("write top delete fixture");

		let Text = Tree.to_string_lossy().into_owned();

		let Outcome = Detached::Try(
			Wire,

			&[json!(Text.clone()), json!({ "recursive": true })],
		)
		.await;

		let mut Problems = Vec::new();

		Detached::Expect_Null(&Outcome, "recursive-directory", &mut Problems);

		if Tree.exists() {
			Problems.push(format!(
				"recursive-directory: {Text} still exists after recursive delete"
			));
		}

		Checks.push(Detached::Verdict(Wire, "recursive-directory", Problems));
	}

	// URI object input.
	{
		let Path = Sub.join("uri.txt");

		std::fs::write(&Path, b"uri").expect("write delete uri fixture");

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

		if Path.exists() {
			Problems.push(
				"uri-object-input: target still exists after delete"
					.to_string(),
			);
		}

		Checks.push(Detached::Verdict(Wire, "uri-object-input", Problems));
	}

	// Missing file.
	{
		let Absent = Sub.join("absent.txt");

		let Text = Absent.to_string_lossy().into_owned();

		let Outcome = Detached::Try(Wire, &[json!(Text.clone())]).await;

		let mut Problems = Vec::new();

		Detached::Expect_Error_Prefix(
			&Outcome,

			"missing-file",

			"Failed to delete: ",

			&mut Problems,
		);

		Detached::Expect_Error_Contains(
			&Outcome,

			"missing-file",

			&[Text.as_str()],

			&mut Problems,
		);

		Checks.push(Detached::Verdict(Wire, "missing-file", Problems));
	}

	// Non-recursive delete of a non-empty directory is refused.
	{
		let NonEmpty = Sub.join("nonempty");

		std::fs::create_dir_all(&NonEmpty).expect("create nonempty fixture");

		let Child = NonEmpty.join("child.txt");

		std::fs::write(&Child, b"child").expect("write nonempty child");

		let Outcome =
			Detached::Try(Wire, &[json!(NonEmpty.to_string_lossy())]).await;

		let mut Problems = Vec::new();

		Detached::Expect_Error_Prefix(
			&Outcome,

			"non-recursive-directory-refused",

			"Failed to delete: ",

			&mut Problems,
		);

		if !Child.exists() {
			Problems.push(
				"non-recursive-directory-refused: child was removed"
					.to_string(),
			);
		}

		Checks.push(Detached::Verdict(
			Wire,

			"non-recursive-directory-refused",

			Problems,
		));
	}

	// Missing path argument.
	{
		let Outcome = Detached::Try(Wire, &[]).await;

		let mut Problems = Vec::new();

		Detached::Expect_Error(
			&Outcome,

			"missing-path-argument",

			"Missing file path",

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
