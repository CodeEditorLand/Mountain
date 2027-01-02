//! # LibraryMountain::IPC::CommandRuntime::Test::FileDispatchExistsMatchesHandler: exists parity

#[test]
fn Fn() {
	super::Support::Run(async {
		use serde_json::{Value, json};

		use crate::IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileExistsNative::Fn as FileExistsNative;

		use super::Support;

		use super::super::Dispatch;

		let Wire = Store::Foundation::Vocabulary::IPC::File::Exists::Const;

		let Dir = Support::Fn("exists");

		let File = Dir.join("present.txt");

		std::fs::write(&File, b"hello").unwrap();

		let FileText = File.to_string_lossy().into_owned();

		let DirText = Dir.to_string_lossy().into_owned();

		// Plain path, URI object and directory inputs match the handler.
		for Arguments in [
			vec![json!(FileText.clone())],
			vec![json!({ "scheme":"file", "fsPath":FileText.clone() })],
			vec![json!(DirText.clone())],
		] {
			let Direct = FileExistsNative(Arguments.clone()).await;

			assert_eq!(
				Dispatch::Try::Fn::<Slice::File>(Wire, &Arguments).await,
				Some(Direct)
			);
		}

		assert_eq!(
			Dispatch::Try::Fn::<Slice::File>(Wire, &[json!(FileText)]).await,
			Some(Ok(json!(true)))
		);

		// A missing path reports `false`, matching the handler.
		let MissingText = Dir.join("absent.txt").to_string_lossy().into_owned();

		let MissingArgs = vec![json!(MissingText)];

		let DirectMissing = FileExistsNative(MissingArgs.clone()).await;

		let FastMissing =
			Dispatch::Try::Fn::<Slice::File>(Wire, &MissingArgs).await;

		assert_eq!(FastMissing, Some(DirectMissing));

		let MissingValue: Value = FastMissing.unwrap().unwrap();

		assert_eq!(MissingValue, json!(false));

		// Missing path argument error parity.
		assert_eq!(
			Dispatch::Try::Fn::<Slice::File>(Wire, &[]).await,
			Some(Err("Missing file path".to_string()))
		);

		// Malformed path argument error parity.
		let InvalidArgs = vec![json!(42)];

		let DirectInvalid = FileExistsNative(InvalidArgs.clone()).await;

		let FastInvalid =
			Dispatch::Try::Fn::<Slice::File>(Wire, &InvalidArgs).await;

		assert_eq!(FastInvalid, Some(DirectInvalid));

		assert_eq!(
			FastInvalid.unwrap().unwrap_err(),
			"File path must be a string or URI object with path/fsPath field"
		);

		let _ = std::fs::remove_dir_all(&Dir);
	});
}

use crate::IPC::CommandRuntime::Slice;
