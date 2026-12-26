//! # LibraryMountain::IPC::ReactorCommands::Test::DispatchReadFileMatchesHandler: readFile parity

#[test]
fn Fn() {

	super::Support::Run(async {
		use base64::{Engine as _, engine::general_purpose::STANDARD as B64};

	use serde_json::{Value, json};

	use crate::IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileReadNative::Fn as FileReadNative;

	use super::Support;

	use super::super::Dispatch;

		let Dir = Support::Fn("read-file");

		let File = Dir.join("payload.bin");

		let Bytes:Vec<u8> = vec![0, 1, 2, 3, 250, 251, 252, b'h', b'i'];

		std::fs::write(&File, &Bytes).unwrap();

		let PathText = File.to_string_lossy().into_owned();

		let Arguments = vec![json!(PathText)];

		let Direct = FileReadNative(Arguments.clone()).await;

		let Fast = Dispatch::Try::Fn(
			Store::Foundation::Vocabulary::IPC::File_Read_File,

			&Arguments,
		)
		.await;

		assert_eq!(Fast, Some(Direct.clone()));

		let Value = Fast.unwrap().unwrap();

		let Buffer =
			Value.get("buffer").and_then(Value::as_str).expect("buffer string");

		assert_eq!(B64.decode(Buffer).unwrap(), Bytes);

		assert_eq!(Value.as_object().unwrap().len(), 1);

		// URI object input decodes to the same native path and bytes.
		let UriArguments = vec![json!({ "scheme":"file", "fsPath":PathText })];

		let UriOutcome = Dispatch::Try::Fn(
			Store::Foundation::Vocabulary::IPC::File_Read_File,

			&UriArguments,
		)
		.await;

		assert_eq!(UriOutcome.unwrap().unwrap(), Value);

		// Missing file path error parity.
		assert_eq!(
			Dispatch::Try::Fn(
				Store::Foundation::Vocabulary::IPC::File_Read_File,

				&[]
			)
			.await,

			Some(Err("Missing file path".to_string()))
		);

		// Missing file error parity with the existing handler.
		let MissingPath =
			Dir.join("does-not-exist.bin").to_string_lossy().into_owned();

		let MissingArgs = vec![json!(MissingPath)];

		let DirectMissing = FileReadNative(MissingArgs.clone()).await;

		let FastMissing = Dispatch::Try::Fn(
			Store::Foundation::Vocabulary::IPC::File_Read_File,

			&MissingArgs,
		)
		.await;

		assert_eq!(FastMissing, Some(DirectMissing));

		assert!(
			FastMissing.unwrap().unwrap_err().contains("resource not found")
		);

		let _ = std::fs::remove_dir_all(&Dir);
	});
}
