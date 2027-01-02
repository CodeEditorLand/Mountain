//! # LibraryMountain::IPC::CommandRuntime::Test::FileDispatchWriteFileMatchesHandler: writeFile parity

#[test]
fn Fn() {
	super::Support::Run(async {
		use base64::{Engine as _, engine::general_purpose::STANDARD as B64};

		use serde_json::{Value, json};

		use crate::IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileWriteNative::Fn as FileWriteNative;

		use super::Support;

		use super::super::Dispatch;

		let Wire = Store::Foundation::Vocabulary::IPC::File::Write_File::Const;

		let Dir = Support::Fn("write-file");

		// String content: direct handler and fast path write identical bytes
		// and return the same metadata shape.
		let DirectPath = Dir.join("direct.txt");

		let FastPath = Dir.join("fast.txt");

		let FastArgs = vec![
			json!(FastPath.to_string_lossy().into_owned()),
			json!("hello world"),
		];

		let Direct = FileWriteNative(vec![
			json!(DirectPath.to_string_lossy().into_owned()),
			json!("hello world"),
		])
		.await
		.expect("direct write");

		let Fast = Dispatch::Try::Fn::<Slice::File>(Wire, &FastArgs)
			.await
			.expect("fast path handled")
			.expect("fast write");

		for Outcome in [&Direct, &Fast] {
			let Object = Outcome.as_object().expect("metadata object");

			for Key in ["ctime", "mtime", "size", "type"] {
				assert!(Object.contains_key(Key), "write metadata has {Key}");
			}

			assert_eq!(Object.get("size").and_then(Value::as_u64), Some(11));

			assert_eq!(Object.get("type").and_then(Value::as_u64), Some(1));

			assert!(Object.get("mtime").and_then(Value::as_u64).is_some());
		}

		assert_eq!(std::fs::read(&DirectPath).unwrap(), b"hello world");

		assert_eq!(std::fs::read(&FastPath).unwrap(), b"hello world");

		// Every content shape accepted by BufferBytes writes the same bytes
		// through the fast path as the handler writes for the decoded bytes.
		let Base64Payload = B64.encode([0u8, 1, 2, 250, 251]);

		let Shapes: Vec<(Value, Vec<u8>)> = vec![
			(json!("utf8 text"), b"utf8 text".to_vec()),
			(json!([0, 1, 255]), vec![0, 1, 255]),
			(json!({ "buffer":[9, 8, 7] }), vec![9, 8, 7]),
			(json!({ "buffer":Base64Payload }), vec![0, 1, 2, 250, 251]),
			(
				json!({ "buffer":"%%% not base64 %%%" }),
				b"%%% not base64 %%%".to_vec(),
			),
			(json!({ "key":"value" }), br#"{"key":"value"}"#.to_vec()),
			(json!(""), Vec::new()),
		];

		for (Index, (Content, Expected)) in Shapes.into_iter().enumerate() {
			let Path = Dir.join(format!("shape-{}.bin", Index));

			let PathText = Path.to_string_lossy().into_owned();

			assert_eq!(
				Dispatch::Try::Fn::<Slice::File>(
					Wire,
					&vec![json!(PathText.clone()), Content]
				)
				.await
				.expect("fast path handled")
				.expect("shape write succeeded")
				.get("size")
				.and_then(Value::as_u64),
				Some(Expected.len() as u64),
				"shape {Index} metadata size"
			);

			assert_eq!(
				std::fs::read(&Path).unwrap(),
				Expected,
				"shape {Index} file bytes"
			);

			// The handler given the decoded bytes returns the same metadata
			// size/type as the fast path.
			let DirectShape =
				FileWriteNative(vec![json!(PathText), json!(Expected)])
					.await
					.expect("direct rewrite");

			assert_eq!(
				DirectShape.get("size").and_then(Value::as_u64),
				Some(Expected.len() as u64),
				"shape {Index} direct size"
			);

			assert_eq!(
				DirectShape.get("type").and_then(Value::as_u64),
				Some(1),
				"shape {Index} direct type"
			);
		}

		// A URI object with an `external` hint is accepted and writes the
		// decoded `fsPath`.
		let URIPath = Dir.join("uri.txt");

		assert_eq!(
			Dispatch::Try::Fn::<Slice::File>(
				Wire,
				&vec![
					json!({
						"scheme":"file",
						"fsPath":URIPath.to_string_lossy().into_owned(),
						"external":"file:///land/reactor/write-uri.txt"
					}),
					json!("via uri"),
				]
			)
			.await
			.expect("fast path handled")
			.expect("URI write succeeded")
			.get("size")
			.and_then(Value::as_u64),
			Some(7)
		);

		assert_eq!(std::fs::read(&URIPath).unwrap(), b"via uri");

		// A URI object without an `external` hint writes the decoded `fsPath`
		// verbatim: no second percent-decoding pass on the reconstructed path.
		let LiteralPath = Dir.join("literal%20name.txt");

		assert_eq!(Dispatch::Try::Fn::<Slice::File>(Wire, &vec![
			json!({ "scheme":"file", "fsPath":LiteralPath.to_string_lossy().into_owned() }),

			json!("literal"),
		])
			.await
			.expect("fast path handled")
			.expect("literal URI write succeeded").get("size").and_then(Value::as_u64), Some(7));

		assert_eq!(std::fs::read(&LiteralPath).unwrap(), b"literal");

		// Error parity: missing path, missing content, malformed content and
		// unsupported buffer.
		assert_eq!(
			Dispatch::Try::Fn::<Slice::File>(Wire, &[]).await,
			Some(Err("Missing file path".to_string()))
		);

		let ErrorPath = Dir.join("errors.txt").to_string_lossy().into_owned();

		assert_eq!(
			Dispatch::Try::Fn::<Slice::File>(Wire, &[json!(ErrorPath.clone())])
				.await,
			Some(Err("Missing file content".to_string()))
		);

		assert_eq!(
			Dispatch::Try::Fn::<Slice::File>(
				Wire,
				&[json!(ErrorPath.clone()), json!(42)]
			)
			.await,
			Some(Err("File content must be a string or VSBuffer".to_string()))
		);

		assert_eq!(
			Dispatch::Try::Fn::<Slice::File>(
				Wire,
				&[json!(ErrorPath), json!({ "buffer":42 })]
			)
			.await,
			Some(Err("Unsupported buffer format".to_string()))
		);

		assert!(!Dir.join("errors.txt").exists());

		// Malformed path argument error parity with the handler.
		let InvalidPathArgs = vec![json!(42), json!("body")];

		let DirectInvalid = FileWriteNative(InvalidPathArgs.clone()).await;

		let FastInvalid =
			Dispatch::Try::Fn::<Slice::File>(Wire, &InvalidPathArgs).await;

		assert_eq!(FastInvalid, Some(DirectInvalid));

		assert_eq!(
			FastInvalid.unwrap().unwrap_err(),
			"File path must be a string or URI object with path/fsPath field"
		);

		// Write failure parity: the parent "directory" is a regular file.
		let Blocker = Dir.join("blocker");

		std::fs::write(&Blocker, b"x").unwrap();

		let BlockedArgs = vec![
			json!(Blocker.join("child.txt").to_string_lossy().into_owned()),
			json!("data"),
		];

		let DirectBlocked = FileWriteNative(BlockedArgs.clone()).await;

		let FastBlocked =
			Dispatch::Try::Fn::<Slice::File>(Wire, &BlockedArgs).await;

		assert_eq!(FastBlocked, Some(DirectBlocked));

		let BlockedError = FastBlocked.unwrap().unwrap_err();

		assert!(
			BlockedError.starts_with("Failed to write file: "),
			"unexpected write error: {BlockedError}"
		);

		let _ = std::fs::remove_dir_all(&Dir);
	});
}

use crate::IPC::CommandRuntime::Slice;
