//! # LibraryMountain::IPC::ReactorConformance::Filesystem::Relocate: shared rename/move and copy/clone cases
//!
//! ## Contract
//!
//! - `Rename_Cases(Dir, Wire, Sub)` builds the eight cases shared by
//!   `file:rename` and `file:move` in the fixture subdirectory `Sub`.
//! - `Copy_Cases(Dir, Wire, Sub)` builds the nine cases shared by `file:copy`
//!   and `file:cloneFile` in the fixture subdirectory `Sub`.
//! - Success requires `Some(Ok(null))` plus the expected filesystem state;
//!   errors require the documented native message (exact for argument
//!   validation, prefix/contains for OS failures).
//!
//! ## Limits
//!
//! - The native rename/clone handlers require an `ApplicationRunTime`; these
//!   cases certify the detached fast path against the documented native
//!   contract instead of invoking the native handlers.
//! - Overwriting an existing rename target is not asserted because Windows and
//!   Unix rename overwrite semantics differ.

use Reactor::Conformance::Check;

use serde_json::json;

use super::{super::Runtime::TempDirectory, Detached};

/// Builds every rename/move check for `Wire` under `Sub`.
pub(super) async fn Rename_Cases(
	Dir:&TempDirectory,

	Wire:&str,

	Sub:&str,
) -> Vec<Check> {

	let Root = Dir.join(Sub);

	std::fs::create_dir(&Root).expect("create rename fixture directory");

	let mut Checks = Vec::new();

	// File to a new path.
	{
		let Source = Root.join("file-src.txt");

		let Target = Root.join("file-dst.txt");

		let Payload = b"rename-payload".to_vec();

		std::fs::write(&Source, &Payload).expect("write rename source");

		let Outcome = Detached::Try(
			Wire,

			&[json!(Source.to_string_lossy()), json!(Target.to_string_lossy())],
		)
		.await;

		let mut Problems = Vec::new();

		Detached::Expect_Null(&Outcome, "file-to-new-path", &mut Problems);

		if Source.exists() {
			Problems.push("file-to-new-path: source still exists".to_string());
		}

		match std::fs::read(&Target) {
			Ok(Bytes) if Bytes == Payload => {},

			Other => {
				Problems.push(format!(
					"file-to-new-path: target bytes expected {Payload:?}, got {Other:?}"
				))
			},
		}

		Checks.push(Detached::Verdict(Wire, "file-to-new-path", Problems));
	}

	// Directory to a new path.
	{
		let Source = Root.join("dir-src");

		let Target = Root.join("dir-dst");

		std::fs::create_dir(&Source).expect("create rename dir source");

		std::fs::write(Source.join("child.txt"), b"child")
			.expect("write rename dir child");

		let Outcome = Detached::Try(
			Wire,

			&[json!(Source.to_string_lossy()), json!(Target.to_string_lossy())],
		)
		.await;

		let mut Problems = Vec::new();

		Detached::Expect_Null(&Outcome, "directory-to-new-path", &mut Problems);

		if Source.exists() {
			Problems
				.push("directory-to-new-path: source still exists".to_string());
		}

		if std::fs::read(Target.join("child.txt")).ok().as_deref()

			!= Some(b"child".as_slice())

		{
			Problems.push(
				"directory-to-new-path: moved child content is wrong"
					.to_string(),
			);
		}

		Checks.push(Detached::Verdict(Wire, "directory-to-new-path", Problems));
	}

	// URI object input.
	{
		let Source = Root.join("uri-src.txt");

		let Target = Root.join("uri-dst.txt");

		std::fs::write(&Source, b"uri-rename")
			.expect("write uri rename source");

		let Outcome = Detached::Try(
			Wire,

			&[
				json!({ "fsPath": Source.to_string_lossy(), "scheme": "file" }),

				json!({ "fsPath": Target.to_string_lossy(), "scheme": "file" }),
			],
		)
		.await;

		let mut Problems = Vec::new();

		Detached::Expect_Null(&Outcome, "uri-object-input", &mut Problems);

		if Source.exists() {
			Problems.push("uri-object-input: source still exists".to_string());
		}

		if std::fs::read(&Target).ok().as_deref()

			!= Some(b"uri-rename".as_slice())

		{
			Problems
				.push("uri-object-input: target content is wrong".to_string());
		}

		Checks.push(Detached::Verdict(Wire, "uri-object-input", Problems));
	}

	// Missing source.
	{
		let Absent = Root.join("absent-src.txt");

		let Target = Root.join("absent-dst.txt");

		let AbsentText = Absent.to_string_lossy().into_owned();

		let Outcome = Detached::Try(
			Wire,

			&[json!(AbsentText.clone()), json!(Target.to_string_lossy())],
		)
		.await;

		let mut Problems = Vec::new();

		Detached::Expect_Error_Prefix(
			&Outcome,

			"missing-source",

			"Failed to rename: ",

			&mut Problems,
		);

		Detached::Expect_Error_Contains(
			&Outcome,

			"missing-source",

			&[AbsentText.as_str(), "->"],

			&mut Problems,
		);

		if Target.exists() {
			Problems.push("missing-source: target was created".to_string());
		}

		Checks.push(Detached::Verdict(Wire, "missing-source", Problems));
	}

	// Missing target parent directory.
	{
		let Source = Root.join("parent-src.txt");

		let Target = Root.join("no-parent").join("out.txt");

		std::fs::write(&Source, b"parent").expect("write rename parent source");

		let Outcome = Detached::Try(
			Wire,

			&[json!(Source.to_string_lossy()), json!(Target.to_string_lossy())],
		)
		.await;

		let mut Problems = Vec::new();

		Detached::Expect_Error_Prefix(
			&Outcome,

			"missing-target-parent",

			"Failed to rename: ",

			&mut Problems,
		);

		if !Source.exists() {
			Problems.push(
				"missing-target-parent: source disappeared after failure"
					.to_string(),
			);
		}

		if Target.exists() {
			Problems.push(
				"missing-target-parent: target was created without parent"
					.to_string(),
			);
		}

		Checks.push(Detached::Verdict(Wire, "missing-target-parent", Problems));
	}

	// Missing source argument.
	{
		let Outcome = Detached::Try(Wire, &[]).await;

		let mut Problems = Vec::new();

		Detached::Expect_Error(
			&Outcome,

			"missing-source-argument",

			"Missing source path",

			&mut Problems,
		);

		Checks.push(Detached::Verdict(
			Wire,

			"missing-source-argument",

			Problems,
		));
	}

	// Missing target argument.
	{
		let Outcome =
			Detached::Try(Wire, &[json!(Root.join("only-source"))]).await;

		let mut Problems = Vec::new();

		Detached::Expect_Error(
			&Outcome,

			"missing-target-argument",

			"Missing target path",

			&mut Problems,
		);

		Checks.push(Detached::Verdict(
			Wire,

			"missing-target-argument",

			Problems,
		));
	}

	// Malformed path argument.
	{
		let Outcome = Detached::Try(
			Wire,

			&[json!(42), json!(Root.join("malformed-dst"))],
		)
		.await;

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

/// Builds every copy/clone check for `Wire` under `Sub`.
pub(super) async fn Copy_Cases(
	Dir:&TempDirectory,

	Wire:&str,

	Sub:&str,
) -> Vec<Check> {

	let Root = Dir.join(Sub);

	std::fs::create_dir(&Root).expect("create copy fixture directory");

	let mut Checks = Vec::new();

	let Payload:Vec<u8> = vec![0, 1, 2, 250, 255, b'c', b'o', b'p', b'y'];

	// Copies exact bytes and keeps the source.
	{
		let Source = Root.join("src.bin");

		let Target = Root.join("dst.bin");

		std::fs::write(&Source, &Payload).expect("write copy source");

		let Outcome = Detached::Try(
			Wire,

			&[json!(Source.to_string_lossy()), json!(Target.to_string_lossy())],
		)
		.await;

		let mut Problems = Vec::new();

		Detached::Expect_Null(&Outcome, "copies-file-bytes", &mut Problems);

		if !Hosted::File::Same::Fn(&Source, Payload.as_slice()) {
			Problems.push("copies-file-bytes: source changed".to_string());
		}

		match std::fs::read(&Target) {
			Ok(Bytes) if Bytes == Payload => {},

			Other => {
				Problems.push(format!(
					"copies-file-bytes: target bytes expected {Payload:?}, got {Other:?}"
				))
			},
		}

		Checks.push(Detached::Verdict(Wire, "copies-file-bytes", Problems));
	}

	// Creates missing target parent directories.
	{
		let Source = Root.join("nested-src.bin");

		let Target =
			Root.join("new").join("nested").join("dir").join("out.bin");

		std::fs::write(&Source, &Payload).expect("write nested copy source");

		let Outcome = Detached::Try(
			Wire,

			&[json!(Source.to_string_lossy()), json!(Target.to_string_lossy())],
		)
		.await;

		let mut Problems = Vec::new();

		Detached::Expect_Null(
			&Outcome,

			"creates-missing-parent-directories",

			&mut Problems,
		);

		if std::fs::read(&Target).ok().as_deref() != Some(Payload.as_slice()) {
			Problems.push(
				"creates-missing-parent-directories: target bytes are wrong"
					.to_string(),
			);
		}

		Checks.push(Detached::Verdict(
			Wire,

			"creates-missing-parent-directories",

			Problems,
		));
	}

	// Overwrites an existing target file.
	{
		let Source = Root.join("overwrite-src.bin");

		let Target = Root.join("overwrite-dst.bin");

		std::fs::write(&Source, b"fresh-bytes")
			.expect("write overwrite source");

		std::fs::write(&Target, b"stale-bytes")
			.expect("write overwrite target");

		let Outcome = Detached::Try(
			Wire,

			&[json!(Source.to_string_lossy()), json!(Target.to_string_lossy())],
		)
		.await;

		let mut Problems = Vec::new();

		Detached::Expect_Null(
			&Outcome,

			"overwrites-existing-target",

			&mut Problems,
		);

		if std::fs::read(&Target).ok().as_deref()

			!= Some(b"fresh-bytes".as_slice())

		{
			Problems.push(
				"overwrites-existing-target: target was not replaced"
					.to_string(),
			);
		}

		if std::fs::read(&Source).ok().as_deref()

			!= Some(b"fresh-bytes".as_slice())

		{
			Problems
				.push("overwrites-existing-target: source changed".to_string());
		}

		Checks.push(Detached::Verdict(
			Wire,

			"overwrites-existing-target",

			Problems,
		));
	}

	// URI object input.
	{
		let Source = Root.join("uri-src.bin");

		let Target = Root.join("uri-dst.bin");

		std::fs::write(&Source, b"uri-copy").expect("write uri copy source");

		let Outcome = Detached::Try(
			Wire,

			&[
				json!({ "fsPath": Source.to_string_lossy(), "scheme": "file" }),

				json!({ "fsPath": Target.to_string_lossy(), "scheme": "file" }),
			],
		)
		.await;

		let mut Problems = Vec::new();

		Detached::Expect_Null(&Outcome, "uri-object-input", &mut Problems);

		if std::fs::read(&Target).ok().as_deref()

			!= Some(b"uri-copy".as_slice())

		{
			Problems
				.push("uri-object-input: target content is wrong".to_string());
		}

		Checks.push(Detached::Verdict(Wire, "uri-object-input", Problems));
	}

	// Missing source.
	{
		let Absent = Root.join("absent-src.bin");

		let Target = Root.join("absent-dst.bin");

		let AbsentText = Absent.to_string_lossy().into_owned();

		let Outcome = Detached::Try(
			Wire,

			&[json!(AbsentText.clone()), json!(Target.to_string_lossy())],
		)
		.await;

		let mut Problems = Vec::new();

		Detached::Expect_Error_Prefix(
			&Outcome,

			"missing-source",

			"Failed to clone: ",

			&mut Problems,
		);

		Detached::Expect_Error_Contains(
			&Outcome,

			"missing-source",

			&[AbsentText.as_str(), "->"],

			&mut Problems,
		);

		if Target.exists() {
			Problems.push("missing-source: target was created".to_string());
		}

		Checks.push(Detached::Verdict(Wire, "missing-source", Problems));
	}

	// Target parent path is a regular file.
	{
		let Source = Root.join("blocked-src.bin");

		let Blocker = Root.join("blocker");

		let Target = Blocker.join("child.bin");

		std::fs::write(&Source, &Payload).expect("write blocked copy source");

		std::fs::write(&Blocker, b"x").expect("write copy blocker");

		let Outcome = Detached::Try(
			Wire,

			&[json!(Source.to_string_lossy()), json!(Target.to_string_lossy())],
		)
		.await;

		let mut Problems = Vec::new();

		Detached::Expect_Error_Prefix(
			&Outcome,

			"target-parent-blocked-by-file",

			"Failed to create target dir ",

			&mut Problems,
		);

		if !Source.exists() {
			Problems.push(
				"target-parent-blocked-by-file: source disappeared".to_string(),
			);
		}

		if Target.exists() {
			Problems.push(
				"target-parent-blocked-by-file: target was created".to_string(),
			);
		}

		Checks.push(Detached::Verdict(
			Wire,

			"target-parent-blocked-by-file",

			Problems,
		));
	}

	// Missing source argument.
	{
		let Outcome = Detached::Try(Wire, &[]).await;

		let mut Problems = Vec::new();

		Detached::Expect_Error(
			&Outcome,

			"missing-source-argument",

			"Missing source path",

			&mut Problems,
		);

		Checks.push(Detached::Verdict(
			Wire,

			"missing-source-argument",

			Problems,
		));
	}

	// Missing target argument.
	{
		let Outcome =
			Detached::Try(Wire, &[json!(Root.join("only-source"))]).await;

		let mut Problems = Vec::new();

		Detached::Expect_Error(
			&Outcome,

			"missing-target-argument",

			"Missing target path",

			&mut Problems,
		);

		Checks.push(Detached::Verdict(
			Wire,

			"missing-target-argument",

			Problems,
		));
	}

	// Malformed path argument.
	{
		let Outcome = Detached::Try(
			Wire,

			&[json!(42), json!(Root.join("malformed-dst.bin"))],
		)
		.await;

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
