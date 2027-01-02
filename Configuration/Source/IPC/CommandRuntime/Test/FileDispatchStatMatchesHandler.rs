//! # LibraryMountain::IPC::CommandRuntime::Test::FileDispatchStatMatchesHandler: stat parity

#[test]
fn Fn() {
	super::Support::Run(async {
		use serde_json::{Value, json};

	use crate::IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileStatNative::Fn as FileStatNative;

	use super::Support;

	use super::super::Dispatch;

		let Dir = Support::Fn("stat");

		let File = Dir.join("file.txt");

		std::fs::write(&File, b"hello").unwrap();

		let Arguments = vec![json!(File.to_string_lossy().into_owned())];

		let Direct = FileStatNative(Arguments.clone()).await;

		let Fast = Dispatch::Try::Fn::<Slice::File>(
			Store::Foundation::Vocabulary::IPC::File::Stat::Const,
			&Arguments,
		)
		.await;

		assert_eq!(Fast, Some(Direct.clone()));

		let Value = Fast.unwrap().unwrap();

		let Object = Value.as_object().expect("stat object");

		for Key in ["ctime", "mtime", "size", "type"] {
			assert!(Object.contains_key(Key), "stat shape has {Key}");
		}

		assert_eq!(Object.get("size").and_then(Value::as_u64), Some(5));

		assert_eq!(Object.get("type").and_then(Value::as_u64), Some(1));

		// Directory stat reports type 2 and matches the existing handler.
		let DirText = Dir.to_string_lossy().into_owned();

		let DirArgs = vec![json!(DirText)];

		let DirectDir = FileStatNative(DirArgs.clone()).await;

		let FastDir = Dispatch::Try::Fn::<Slice::File>(
			Store::Foundation::Vocabulary::IPC::File::Stat::Const,
			&DirArgs,
		)
		.await;

		assert_eq!(FastDir, Some(DirectDir));

		assert_eq!(
			FastDir.unwrap().unwrap().get("type").and_then(Value::as_u64),
			Some(2)
		);

		// Missing file path error parity.
		assert_eq!(
			Dispatch::Try::Fn::<Slice::File>(
				Store::Foundation::Vocabulary::IPC::File::Stat::Const,
				&[]
			)
			.await,
			Some(Err("Missing file path".to_string()))
		);

		let _ = std::fs::remove_dir_all(&Dir);
	});
}

use crate::IPC::CommandRuntime::Slice;
