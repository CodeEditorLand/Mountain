//! # LibraryMountain::IPC::CommandRuntime::Test::FileDispatchReaddirMatchesHandler: readdir parity

#[test]
fn Fn() {
	super::Support::Run(async {
		use serde_json::{Value, json};

	use crate::IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileReaddirNative::Fn as FileReaddirNative;

	use super::Support;

	use super::super::Dispatch;

		let Dir = Support::Fn("readdir");

		std::fs::write(Dir.join("b.txt"), b"b").unwrap();

		std::fs::write(Dir.join("a.txt"), b"a").unwrap();

		std::fs::create_dir(Dir.join("child")).unwrap();

		let Arguments = vec![json!(Dir.to_string_lossy().into_owned())];

		let Direct = FileReaddirNative(Arguments.clone()).await;

		let Fast = Dispatch::Try::Fn::<Slice::File>(
			Store::Foundation::Vocabulary::IPC::File::Readdir::Const,
			&Arguments,
		)
		.await;

		assert_eq!(Fast, Some(Direct.clone()));

		let Value = Fast.unwrap().unwrap();

		let Entries = Value.as_array().expect("readdir array");

		assert_eq!(Entries.len(), 3);

		assert_eq!(Entries[0], json!(["a.txt", 1]));

		assert_eq!(Entries[1], json!(["b.txt", 1]));

		assert_eq!(Entries[2], json!(["child", 2]));

		// Missing directory path error parity.
		assert_eq!(
			Dispatch::Try::Fn::<Slice::File>(
				Store::Foundation::Vocabulary::IPC::File::Readdir::Const,
				&[]
			)
			.await,
			Some(Err("Missing directory path".to_string()))
		);

		// Missing directory error parity with the existing handler.
		let MissingText = Dir.join("absent").to_string_lossy().into_owned();

		let MissingArgs = vec![json!(MissingText)];

		let DirectMissing = FileReaddirNative(MissingArgs.clone()).await;

		let FastMissing = Dispatch::Try::Fn::<Slice::File>(
			Store::Foundation::Vocabulary::IPC::File::Readdir::Const,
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
