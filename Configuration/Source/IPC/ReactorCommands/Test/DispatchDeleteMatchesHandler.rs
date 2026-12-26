//! # LibraryMountain::IPC::ReactorCommands::Test::DispatchDeleteMatchesHandler: delete parity

#[test]
fn Fn() {

	super::Support::Run(async {
		use serde_json::{Value, json};

		use super::{super::Dispatch, Support};

		let Wire = Store::Foundation::Vocabulary::IPC::File_Delete;

		let Invalid =
			"File path must be a string or URI object with path/fsPath field";

		let Dir = Support::Fn("delete");

		// Deleting a regular file returns the same typed null acknowledgement
		// as `FileDeleteNative` and removes the file.
		let File = Dir.join("delete-me.txt");

		std::fs::write(&File, b"payload").unwrap();

		let FileText = File.to_string_lossy().into_owned();

		assert_eq!(
			Dispatch::Try::Fn(Wire, &[json!(FileText)]).await,

			Some(Ok(Value::Null))
		);

		assert!(!File.exists());

		// URI object input decodes to the same native path.
		let UriFile = Dir.join("uri.txt");

		std::fs::write(&UriFile, b"uri").unwrap();

		let UriArgs = vec![
			json!({ "scheme":"file", "fsPath":UriFile.to_string_lossy() }),
		];

		assert_eq!(
			Dispatch::Try::Fn(Wire, &UriArgs).await,

			Some(Ok(Value::Null))
		);

		assert!(!UriFile.exists());

		// An empty directory deletes without `recursive`.
		let Empty = Dir.join("empty");

		std::fs::create_dir(&Empty).unwrap();

		let EmptyText = Empty.to_string_lossy().into_owned();

		assert_eq!(
			Dispatch::Try::Fn(Wire, &[json!(EmptyText)]).await,

			Some(Ok(Value::Null))
		);

		assert!(!Empty.exists());

		// A non-empty directory fails without `recursive` and succeeds with
		// `{ recursive: true }`.
		let Tree = Dir.join("tree");

		std::fs::create_dir_all(Tree.join("nested")).unwrap();

		std::fs::write(Tree.join("nested/child.txt"), b"child").unwrap();

		let TreeText = Tree.to_string_lossy().into_owned();

		let NonRecursive = Dispatch::Try::Fn(Wire, &[json!(TreeText.clone())])
			.await
			.unwrap()
			.unwrap_err();

		assert!(
			NonRecursive
				.starts_with(&format!("Failed to delete: {} (", TreeText)),

			"unexpected non-recursive delete error: {NonRecursive}"
		);

		assert!(Tree.exists());

		assert_eq!(
			Dispatch::Try::Fn(
				Wire,

				&[json!(TreeText.clone()), json!({ "recursive":true })]
			)
			.await,

			Some(Ok(Value::Null))
		);

		assert!(!Tree.exists());

		// Missing-file error shape matches `FileDeleteNative`.
		let Missing = Dir.join("absent.txt");

		let MissingText = Missing.to_string_lossy().into_owned();

		let MissingOutcome =
			Dispatch::Try::Fn(Wire, &[json!(MissingText.clone())])
				.await
				.unwrap()
				.unwrap_err();

		assert!(
			MissingOutcome
				.starts_with(&format!("Failed to delete: {} (", MissingText)),

			"unexpected missing-file delete error: {MissingOutcome}"
		);

		// Missing and malformed path argument errors match the handler.
		assert_eq!(
			Dispatch::Try::Fn(Wire, &[]).await,

			Some(Err("Missing file path".to_string()))
		);

		assert_eq!(
			Dispatch::Try::Fn(Wire, &[json!(42)]).await,

			Some(Err(Invalid.to_string()))
		);

		let _ = std::fs::remove_dir_all(&Dir);
	});
}
