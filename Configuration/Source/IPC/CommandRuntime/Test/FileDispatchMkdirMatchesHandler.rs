//! # LibraryMountain::IPC::CommandRuntime::Test::FileDispatchMkdirMatchesHandler: mkdir parity

#[test]
fn Fn() {
	super::Support::Run(async {
		use serde_json::{Value, json};

		use super::{super::Dispatch, Support};

		let Wire = Store::Foundation::Vocabulary::IPC::File::Mkdir::Const;

		let Dir = Support::Fn("mkdir");

		// `file:mkdir` creates the whole directory tree recursively and returns
		// the handler's typed null acknowledgement.
		let Nested = Dir.join("a/b/c");

		let NestedText = Nested.to_string_lossy().into_owned();

		assert_eq!(
			Dispatch::Try::Fn::<Slice::File>(
				Wire,
				&[json!(NestedText.clone())]
			)
			.await,
			Some(Ok(Value::Null))
		);

		assert!(Nested.is_dir());

		// Re-creating an existing directory also succeeds.
		assert_eq!(
			Dispatch::Try::Fn::<Slice::File>(Wire, &[json!(NestedText)]).await,
			Some(Ok(Value::Null))
		);

		// URI object input decodes to the same native path.
		let URIDir = Dir.join("uri-dir");

		assert_eq!(
			Dispatch::Try::Fn::<Slice::File>(
				Wire,
				&vec![
					json!({ "scheme":"file", "fsPath":URIDir.to_string_lossy() })
				]
			)
			.await,
			Some(Ok(Value::Null))
		);

		assert!(URIDir.is_dir());

		// A blocked parent fails with the handler's error shape.
		let Blocker = Dir.join("blocker");

		std::fs::write(&Blocker, b"x").unwrap();

		let Blocked = Blocker.join("child");

		let BlockedText = Blocked.to_string_lossy().into_owned();

		let BlockedOutcome = Dispatch::Try::Fn::<Slice::File>(
			Wire,
			&[json!(BlockedText.clone())],
		)
		.await
		.unwrap()
		.unwrap_err();

		assert!(
			BlockedOutcome
				.starts_with(&format!("Failed to mkdir: {} (", BlockedText)),
			"unexpected mkdir error: {BlockedOutcome}"
		);

		// Missing and malformed directory argument errors match the handler.
		assert_eq!(
			Dispatch::Try::Fn::<Slice::File>(Wire, &[]).await,
			Some(Err("Missing directory path".to_string()))
		);

		assert_eq!(
			Dispatch::Try::Fn::<Slice::File>(Wire, &[json!(42)]).await,

			Some(Err("File path must be a string or URI object with path/fsPath field".to_string()))
		);

		let _ = std::fs::remove_dir_all(&Dir);
	});
}

use crate::IPC::CommandRuntime::Slice;
