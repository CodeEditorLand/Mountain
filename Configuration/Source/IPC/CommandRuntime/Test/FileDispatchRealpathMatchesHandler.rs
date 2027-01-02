//! # LibraryMountain::IPC::CommandRuntime::Test::FileDispatchRealpathMatchesHandler: realpath parity

#[test]
fn Fn() {
	super::Support::Run(async {
		use serde_json::{Value, json};

		use crate::IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileRealpath::Fn as FileRealpath;

		use super::Support;

		use super::super::Dispatch;

		let Wire = Store::Foundation::Vocabulary::IPC::File::Realpath::Const;

		let Dir = Support::Fn("realpath");

		let File = Dir.join("present.txt");

		std::fs::write(&File, b"hello").unwrap();

		let FileText = File.to_string_lossy().into_owned();

		let Arguments = vec![json!(FileText.clone())];

		let Direct = FileRealpath(Arguments.clone()).await;

		let Fast = Dispatch::Try::Fn::<Slice::File>(Wire, &Arguments).await;

		assert_eq!(Fast, Some(Direct.clone()));

		let Value = Fast.unwrap().unwrap();

		let Object = Value.as_object().expect("URI component object");

		assert_eq!(Object.get("$mid").and_then(Value::as_u64), Some(1));

		assert_eq!(Object.get("scheme").and_then(Value::as_str), Some("file"));

		assert!(Object.get("path").and_then(Value::as_str).is_some());

		// URI object input decodes to the same canonical URI payload.
		let URIArguments = vec![json!({ "scheme":"file", "fsPath":FileText })];

		let DirectURI = FileRealpath(URIArguments.clone()).await;

		let FastURI =
			Dispatch::Try::Fn::<Slice::File>(Wire, &URIArguments).await;

		assert_eq!(FastURI, Some(DirectURI));

		assert_eq!(FastURI.unwrap().unwrap(), Value);

		// Missing path argument error parity: the handler says "Missing path".
		assert_eq!(
			Dispatch::Try::Fn::<Slice::File>(Wire, &[]).await,
			Some(Err("Missing path".to_string()))
		);

		// Missing file error parity with the existing handler.
		let MissingText =
			Dir.join("does-not-exist.txt").to_string_lossy().into_owned();

		let MissingArgs = vec![json!(MissingText)];

		let DirectMissing = FileRealpath(MissingArgs.clone()).await;

		let FastMissing =
			Dispatch::Try::Fn::<Slice::File>(Wire, &MissingArgs).await;

		assert_eq!(FastMissing, Some(DirectMissing));

		assert!(
			FastMissing
				.unwrap()
				.unwrap_err()
				.starts_with("Failed to realpath: ")
		);

		let _ = std::fs::remove_dir_all(&Dir);
	});
}

use crate::IPC::CommandRuntime::Slice;
