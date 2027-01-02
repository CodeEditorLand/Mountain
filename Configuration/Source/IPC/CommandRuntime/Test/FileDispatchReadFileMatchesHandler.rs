//! # LibraryMountain::IPC::CommandRuntime::Test::FileDispatchReadFileMatchesHandler: readFile parity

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

		let Bytes: Vec<u8> = vec![0, 1, 2, 3, 250, 251, 252, b'h', b'i'];

		std::fs::write(&File, &Bytes).unwrap();

		let PathText = File.to_string_lossy().into_owned();

		let Arguments = vec![json!(PathText)];

		let Direct = FileReadNative(Arguments.clone()).await;

		let Fast = Dispatch::Try::Fn::<Slice::File>(
			Store::Foundation::Vocabulary::IPC::File::Read_File::Const,
			&Arguments,
		)
		.await;

		assert_eq!(Fast, Some(Direct.clone()));

		let Value = Fast.unwrap().unwrap();

		assert_eq!(
			B64.decode(
				Value
					.get("buffer")
					.and_then(Value::as_str)
					.expect("buffer string")
			)
			.unwrap(),
			Bytes
		);

		assert_eq!(Value.as_object().unwrap().len(), 1);

		// URI object input decodes to the same native path and bytes.
		let URIArguments = vec![json!({ "scheme":"file", "fsPath":PathText })];

		assert_eq!(
			Dispatch::Try::Fn::<Slice::File>(
				Store::Foundation::Vocabulary::IPC::File::Read_File::Const,
				&URIArguments,
			)
			.await
			.unwrap()
			.unwrap(),
			Value
		);

		// Missing file path error parity.
		assert_eq!(
			Dispatch::Try::Fn::<Slice::File>(
				Store::Foundation::Vocabulary::IPC::File::Read_File::Const,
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

		let FastMissing = Dispatch::Try::Fn::<Slice::File>(
			Store::Foundation::Vocabulary::IPC::File::Read_File::Const,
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

use crate::IPC::CommandRuntime::Slice;
