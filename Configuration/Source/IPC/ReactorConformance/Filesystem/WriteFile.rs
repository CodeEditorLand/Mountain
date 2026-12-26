//! # LibraryMountain::IPC::ReactorConformance::Filesystem::WriteFile: `file:writeFile` differential cases
//!
//! ## Contract
//!
//! - Content cases: string content, numeric byte array, base64 `{ "buffer":
//!   string }` and empty string. Each case writes the same content to a
//!   separate native path and fast path, then requires both calls to succeed,
//!   both metadata objects to have exactly the `ctime`/`mtime`/`size`/`type`
//!   keys with numeric timestamps, `type == 1` and `size == expected length`,
//!   native and fast `type`/`size` to agree, and both files on disk to contain
//!   exactly the expected bytes.
//! - Error cases compare exact outcomes with `FileWriteNative::Fn`: missing
//!   path argument, missing content argument, malformed path argument, and a
//!   blocked parent path (the parent is a regular file).
//!
//! ## Limits
//!
//! - `ctime` and `mtime` are not compared across the two files because two
//!   writes at different paths and instants may legitimately differ; they are
//!   checked for presence and numeric type.
//! - `FileWriteNative` spawns a best-effort `$acceptModelSaved` notification;
//!   the notification is not part of this comparison.

use base64::{Engine as _, engine::general_purpose::STANDARD as B64};

use Reactor::Conformance::Check;

use serde_json::{Value, json};

use super::{super::Runtime::TempDir, Compare};

/// Metadata keys every write result must carry.
const Keys:[&str; 4] = ["ctime", "mtime", "size", "type"];

/// Builds every `file:writeFile` differential check.
pub(super) async fn Cases(Dir:&TempDir, Wire:&str) -> Vec<Check> {

	let mut Checks = Vec::new();

	let Sub = Dir.join("writeFile");

	std::fs::create_dir(&Sub).expect("create writeFile fixture directory");

	let Base64Payload = B64.encode([0u8, 1, 2, 250, 251]);

	let Shapes:Vec<(&str, Value, Vec<u8>)> = vec![
		("string-content", json!("hello world"), b"hello world".to_vec()),

		("byte-array-content", json!([0, 1, 255]), vec![0, 1, 255]),

		(
			"base64-buffer-content",

			json!({ "buffer":Base64Payload }),

			vec![0, 1, 2, 250, 251],
		),

		("empty-string-content", json!(""), Vec::new()),
	];

	for (Index, (Name, Content, Expected)) in Shapes.into_iter().enumerate() {
		Checks.push(
			Write_Case(&Sub, Wire, Name, Index, Content, &Expected).await,
		);
	}

	use crate::IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileWriteNative::Fn as FileWriteNative;

	Checks.push(
		Compare::Fn(Wire, "missing-path-argument", &[], FileWriteNative).await,
	);

	let ErrorPath = Sub.join("errors.txt").to_string_lossy().into_owned();

	Checks.push(
		Compare::Fn(
			Wire,

			"missing-content-argument",

			&[json!(ErrorPath)],

			FileWriteNative,
		)
		.await,
	);

	Checks.push(
		Compare::Fn(
			Wire,

			"malformed-path-argument",

			&[json!(42), json!("body")],

			FileWriteNative,
		)
		.await,
	);

	let Blocker = Sub.join("blocker");

	std::fs::write(&Blocker, b"x").expect("write blocked-parent fixture");

	Checks.push(
		Compare::Fn(
			Wire,

			"blocked-parent-write",

			&[
				json!(Blocker.join("child.txt").to_string_lossy().into_owned()),

				json!("data"),
			],

			FileWriteNative,
		)
		.await,
	);

	Checks
}

/// Runs one content shape through the native handler and the fast path on two
/// separate files and compares metadata shape, size, type and written bytes.
async fn Write_Case(
	Sub:&std::path::Path,

	Wire:&str,

	Name:&str,

	Index:usize,

	Content:Value,

	Expected:&[u8],
) -> Check {

	use crate::IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileWriteNative::Fn as FileWriteNative;

	let Check_Name = format!("{Wire}/content-{Name}");

	let Direct_Path = Sub.join(format!("shape-{Index}-direct.bin"));

	let Fast_Path = Sub.join(format!("shape-{Index}-fast.bin"));

	let Direct_Args = vec![
		json!(Direct_Path.to_string_lossy().into_owned()),

		Content.clone(),
	];

	let Fast_Args =
		vec![json!(Fast_Path.to_string_lossy().into_owned()), Content];

	let Direct = FileWriteNative(Direct_Args).await;

	let Fast =
		crate::IPC::ReactorCommands::Dispatch::Try::Fn(Wire, &Fast_Args).await;

	let mut Problems:Vec<String> = Vec::new();

	match (&Direct, &Fast) {
		(Ok(Direct_Metadata), Some(Ok(Fast_Metadata))) => {
			Metadata_Problems(
				"native",

				Direct_Metadata,

				Expected,

				&mut Problems,
			);

			Metadata_Problems(
				"fast-path",

				Fast_Metadata,

				Expected,

				&mut Problems,
			);

			for Key in ["size", "type"] {
				if Direct_Metadata.get(Key) != Fast_Metadata.get(Key) {
					Problems.push(format!(
						"metadata {Key} differs: native {:?}, fast-path {:?}",

						Direct_Metadata.get(Key),

						Fast_Metadata.get(Key)
					));
				}
			}
		},

		_ => {
			Problems.push(format!(
				"expected native Ok(metadata) and fast-path Some(Ok(metadata)); got native {Direct:?}, fast-path {Fast:?}"
			));
		},
	}

	match (std::fs::read(&Direct_Path), std::fs::read(&Fast_Path)) {
		(Ok(Direct_Bytes), Ok(Fast_Bytes)) => {
			if Direct_Bytes != Expected {
				Problems.push(format!(
					"native bytes expected {Expected:?}, got {Direct_Bytes:?}"
				));
			}

			if Fast_Bytes != Expected {
				Problems.push(format!(
					"fast-path bytes expected {Expected:?}, got {Fast_Bytes:?}"
				));
			}

			if Direct_Bytes != Fast_Bytes {
				Problems.push(format!(
					"native bytes {Direct_Bytes:?} differ from fast-path bytes {Fast_Bytes:?}"
				));
			}
		},

		(Other_Direct, Other_Fast) => {
			Problems.push(format!(
				"could not read written files: native {Other_Direct:?}, fast-path {Other_Fast:?}"
			));
		},
	}

	if Problems.is_empty() {
		Check::Passed(Check_Name, Wire, "FileSystem")
	} else {
		Check::Failed(Check_Name, Wire, "FileSystem", Problems.join("; "))
	}
}

/// Appends every metadata-shape problem for one write outcome.
fn Metadata_Problems(
	Label:&str,

	Metadata:&Value,

	Expected:&[u8],

	Problems:&mut Vec<String>,
) {

	let Some(Object) = Metadata.as_object() else {
		Problems
			.push(format!("{Label} metadata is not an object: {Metadata:?}"));

		return;
	};

	for Key in Keys {
		if !Object.contains_key(Key) {
			Problems.push(format!(
				"{Label} metadata missing key {Key}: {Metadata:?}"
			));
		}
	}

	if Object.len() != Keys.len() {
		Problems.push(format!(
			"{Label} metadata has unexpected shape: {Metadata:?}"
		));
	}

	if Object.get("size").and_then(Value::as_u64) != Some(Expected.len() as u64)

	{
		Problems.push(format!(
			"{Label} size expected {}, got {:?}",

			Expected.len(),

			Object.get("size")
		));
	}

	if Object.get("type").and_then(Value::as_u64) != Some(1) {
		Problems.push(format!(
			"{Label} type expected 1, got {:?}",

			Object.get("type")
		));
	}

	for Key in ["ctime", "mtime"] {
		if Object.get(Key).and_then(Value::as_f64).is_none() {
			Problems.push(format!(
				"{Label} {Key} is not a number: {:?}",

				Object.get(Key)
			));
		}
	}
}
