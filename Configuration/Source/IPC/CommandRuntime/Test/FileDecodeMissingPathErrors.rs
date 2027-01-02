//! # LibraryMountain::IPC::CommandRuntime::Test::FileDecodeMissingPathErrors: missing and malformed path errors

#[test]
fn Fn() {
	super::Support::Run(async {
		use serde_json::json;

		use super::super::{Decode, Dispatch};

		assert_eq!(
			Decode::Fn::Fn::<Slice::File>(
				Store::Foundation::Vocabulary::IPC::File::Read_File::Const,
				&[]
			)
			.unwrap_err(),
			"Missing file path"
		);

		assert_eq!(
			Decode::Fn::Fn::<Slice::File>(
				Store::Foundation::Vocabulary::IPC::File::Stat::Const,
				&[]
			)
			.unwrap_err(),
			"Missing file path"
		);

		assert_eq!(
			Decode::Fn::Fn::<Slice::File>(
				Store::Foundation::Vocabulary::IPC::File::Readdir::Const,
				&[]
			)
			.unwrap_err(),
			"Missing directory path"
		);

		assert_eq!(
			Decode::Fn::Fn::<Slice::File>(
				Store::Foundation::Vocabulary::IPC::File::Exists::Const,
				&[]
			)
			.unwrap_err(),
			"Missing file path"
		);

		assert_eq!(
			Decode::Fn::Fn::<Slice::File>(
				Store::Foundation::Vocabulary::IPC::File::Realpath::Const,
				&[]
			)
			.unwrap_err(),
			"Missing path"
		);

		assert_eq!(
			Decode::Fn::Fn::<Slice::File>(
				Store::Foundation::Vocabulary::IPC::File::Write_File::Const,
				&[]
			)
			.unwrap_err(),
			"Missing file path"
		);

		assert_eq!(
			Decode::Fn::Fn::<Slice::File>(
				Store::Foundation::Vocabulary::IPC::File::Write_File::Const,
				&[json!("/tmp/land-write-missing-content.txt")]
			)
			.unwrap_err(),
			"Missing file content"
		);

		let Invalid =
			"File path must be a string or URI object with path/fsPath field";

		assert_eq!(
			Decode::Fn::Fn::<Slice::File>(
				Store::Foundation::Vocabulary::IPC::File::Read_File::Const,
				&[json!(42)]
			)
			.unwrap_err(),
			Invalid
		);

		assert_eq!(
			Decode::Fn::Fn::<Slice::File>(
				Store::Foundation::Vocabulary::IPC::File::Stat::Const,
				&[json!({})]
			)
			.unwrap_err(),
			Invalid
		);

		assert_eq!(
			Decode::Fn::Fn::<Slice::File>(
				Store::Foundation::Vocabulary::IPC::File::Readdir::Const,
				&[json!(null)]
			)
			.unwrap_err(),
			Invalid
		);

		assert_eq!(
			Decode::Fn::Fn::<Slice::File>(
				Store::Foundation::Vocabulary::IPC::File::Exists::Const,
				&[json!(42)]
			)
			.unwrap_err(),
			Invalid
		);

		assert_eq!(
			Decode::Fn::Fn::<Slice::File>(
				Store::Foundation::Vocabulary::IPC::File::Realpath::Const,
				&[json!({})]
			)
			.unwrap_err(),
			Invalid
		);

		assert_eq!(
			Decode::Fn::Fn::<Slice::File>(
				Store::Foundation::Vocabulary::IPC::File::Write_File::Const,
				&[json!(42), json!("body")]
			)
			.unwrap_err(),
			Invalid
		);

		assert_eq!(
			Decode::Fn::Fn::<Slice::File>(
				Store::Foundation::Vocabulary::IPC::File::Write_File::Const,
				&[json!("/tmp/land-write-bad-content.txt"), json!(42)]
			)
			.unwrap_err(),
			"File content must be a string or VSBuffer"
		);

		assert_eq!(
			Decode::Fn::Fn::<Slice::File>(
				Store::Foundation::Vocabulary::IPC::File::Write_File::Const,
				&[
					json!("/tmp/land-write-bad-buffer.txt"),
					json!({ "buffer":42 })
				]
			)
			.unwrap_err(),
			"Unsupported buffer format"
		);

		assert_eq!(
			Dispatch::Try::Fn::<Slice::File>(
				Store::Foundation::Vocabulary::IPC::File::Read_File::Const,
				&[],
			)
			.await,
			Some(Err("Missing file path".to_string()))
		);

		assert_eq!(
			Dispatch::Try::Fn::<Slice::File>(
				Store::Foundation::Vocabulary::IPC::File::Exists::Const,
				&[]
			)
			.await,
			Some(Err("Missing file path".to_string()))
		);

		assert_eq!(
			Dispatch::Try::Fn::<Slice::File>(
				Store::Foundation::Vocabulary::IPC::File::Realpath::Const,
				&[]
			)
			.await,
			Some(Err("Missing path".to_string()))
		);

		assert_eq!(
			Dispatch::Try::Fn::<Slice::File>(
				Store::Foundation::Vocabulary::IPC::File::Write_File::Const,
				&[json!("/tmp/land-write-never-touched.txt"), json!(42)]
			)
			.await,
			Some(Err("File content must be a string or VSBuffer".to_string()))
		);
	});
}

use crate::IPC::CommandRuntime::Slice;
