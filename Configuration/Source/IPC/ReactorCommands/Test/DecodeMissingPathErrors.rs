//! # LibraryMountain::IPC::ReactorCommands::Test::DecodeMissingPathErrors: missing and malformed path errors

#[test]
fn Fn() {
	super::Support::Run(async {
		use serde_json::json;

		use super::super::{Decode, Dispatch};

		assert_eq!(
			Decode::Fn::Fn(
				Store::Foundation::Vocabulary::IPC::File_Read_File,
				&[]
			)
			.unwrap_err(),
			"Missing file path"
		);

		assert_eq!(
			Decode::Fn::Fn(Store::Foundation::Vocabulary::IPC::File_Stat, &[])
				.unwrap_err(),
			"Missing file path"
		);

		assert_eq!(
			Decode::Fn::Fn(
				Store::Foundation::Vocabulary::IPC::File_Readdir,
				&[]
			)
			.unwrap_err(),
			"Missing directory path"
		);

		let Invalid =
			"File path must be a string or URI object with path/fsPath field";

		assert_eq!(
			Decode::Fn::Fn(
				Store::Foundation::Vocabulary::IPC::File_Read_File,
				&[json!(42)]
			)
			.unwrap_err(),
			Invalid
		);

		assert_eq!(
			Decode::Fn::Fn(
				Store::Foundation::Vocabulary::IPC::File_Stat,
				&[json!({})]
			)
			.unwrap_err(),
			Invalid
		);

		assert_eq!(
			Decode::Fn::Fn(
				Store::Foundation::Vocabulary::IPC::File_Readdir,
				&[json!(null)]
			)
			.unwrap_err(),
			Invalid
		);

		let Outcome = Dispatch::Try::Fn(
			Store::Foundation::Vocabulary::IPC::File_Read_File,
			&[],
		)
		.await;

		assert_eq!(Outcome, Some(Err("Missing file path".to_string())));
	});
}
