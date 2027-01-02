//! # LibraryMountain::IPC::CommandRuntime::Test::FileDispatchCopyMatchesHandler: copy and cloneFile parity

#[test]
fn Fn() {
	super::Support::Run(async {
		use serde_json::{Value, json};

		use super::{super::Dispatch, Support};

		let Invalid =
			"File path must be a string or URI object with path/fsPath field";

		let Dir = Support::Fn("copy");

		let Bytes: Vec<u8> =
			vec![0, 1, 2, 3, 250, 251, 252, b'c', b'o', b'p', b'y'];

		for (Index, Wire) in [
			Store::Foundation::Vocabulary::IPC::File::Copy::Const,
			Store::Foundation::Vocabulary::IPC::File::Clone_File::Const,
		]
		.into_iter()
		.enumerate()
		{
			let Source = Dir.join(format!("source-{Index}.bin"));

			let Target = Dir
				.join(format!("out-{Index}"))
				.join("nested")
				.join("target.bin");

			std::fs::write(&Source, &Bytes).unwrap();

			let SourceText = Source.to_string_lossy().into_owned();

			let TargetText = Target.to_string_lossy().into_owned();

			// Success creates the target parent directory, copies the bytes and
			// returns the handler's typed null acknowledgement.
			assert_eq!(
				Dispatch::Try::Fn::<Slice::File>(
					Wire,
					&[json!(SourceText.clone()), json!(TargetText.clone())]
				)
				.await,
				Some(Ok(Value::Null)),
				"{Wire}"
			);

			assert_eq!(std::fs::read(&Target).unwrap(), Bytes, "{Wire} bytes");

			assert!(Source.exists(), "{Wire} keeps source");

			// Missing source and missing target argument errors match the
			// native handler.
			assert_eq!(
				Dispatch::Try::Fn::<Slice::File>(Wire, &[]).await,
				Some(Err("Missing source path".to_string())),
				"{Wire}"
			);

			assert_eq!(
				Dispatch::Try::Fn::<Slice::File>(
					Wire,
					&[json!(SourceText.clone())]
				)
				.await,
				Some(Err("Missing target path".to_string())),
				"{Wire}"
			);

			// Malformed path argument errors match the handler.
			assert_eq!(
				Dispatch::Try::Fn::<Slice::File>(
					Wire,
					&[json!(42), json!(TargetText.clone())]
				)
				.await,
				Some(Err(Invalid.to_string())),
				"{Wire} source"
			);

			assert_eq!(
				Dispatch::Try::Fn::<Slice::File>(
					Wire,
					&[json!(SourceText.clone()), json!(42)]
				)
				.await,
				Some(Err(Invalid.to_string())),
				"{Wire} target"
			);

			// Missing source file error shape matches `FileCloneNative`.
			let MissingSource = Dir.join(format!("missing-source-{Index}.bin"));

			let MissingText = MissingSource.to_string_lossy().into_owned();

			let MissingOutcome = Dispatch::Try::Fn::<Slice::File>(
				Wire,
				&[json!(MissingText.clone()), json!(TargetText.clone())],
			)
			.await
			.unwrap()
			.unwrap_err();

			assert!(
				MissingOutcome.starts_with(&format!(
					"Failed to clone: {} -> {} (",
					MissingText, TargetText
				)),
				"unexpected missing-source copy error: {MissingOutcome}"
			);

			// A target whose parent is a regular file fails while creating the
			// target directory, matching the handler's error shape.
			let Blocker = Dir.join(format!("blocker-{Index}"));

			std::fs::write(&Blocker, b"x").unwrap();

			let BlockedTarget = Blocker.join("child.bin");

			let BlockedText = BlockedTarget.to_string_lossy().into_owned();

			let BlockedOutcome = Dispatch::Try::Fn::<Slice::File>(
				Wire,
				&[json!(SourceText.clone()), json!(BlockedText)],
			)
			.await
			.unwrap()
			.unwrap_err();

			assert!(
				BlockedOutcome.starts_with(&format!(
					"Failed to create target dir {}: ",
					Blocker.display()
				)),
				"unexpected blocked-target copy error: {BlockedOutcome}"
			);

			// URI object inputs decode to the same native paths.
			let URISource = Dir.join(format!("uri-source-{Index}.bin"));

			let URITarget = Dir.join(format!("uri-out-{Index}/target.bin"));

			std::fs::write(&URISource, b"uri copy").unwrap();

			assert_eq!(
				Dispatch::Try::Fn::<Slice::File>(
					Wire,
					&vec![
						json!({ "scheme":"file", "fsPath":URISource.to_string_lossy() }),
						json!({ "scheme":"file", "fsPath":URITarget.to_string_lossy() }),
					]
				)
				.await,
				Some(Ok(Value::Null)),
				"{Wire} URI"
			);

			assert_eq!(std::fs::read(&URITarget).unwrap(), b"uri copy");
		}

		let _ = std::fs::remove_dir_all(&Dir);
	});
}

use crate::IPC::CommandRuntime::Slice;
