//! # LibraryMountain::IPC::CommandRuntime::Test::FileDispatchRenameMatchesHandler: rename and move parity

#[test]
fn Fn() {
	super::Support::Run(async {
		use serde_json::{Value, json};

		use super::{super::Dispatch, Support};

		let Invalid =
			"File path must be a string or URI object with path/fsPath field";

		let Dir = Support::Fn("rename");

		for (Index, Wire) in [
			Store::Foundation::Vocabulary::IPC::File::Rename::Const,
			Store::Foundation::Vocabulary::IPC::File::Move::Const,
		]
		.into_iter()
		.enumerate()
		{
			let Source = Dir.join(format!("source-{Index}.txt"));

			let Target = Dir.join(format!("target-{Index}.txt"));

			std::fs::write(&Source, b"renamed payload").unwrap();

			let SourceText = Source.to_string_lossy().into_owned();

			let TargetText = Target.to_string_lossy().into_owned();

			// Success returns the handler's typed null acknowledgement, removes
			// the source and writes the target.
			assert_eq!(
				Dispatch::Try::Fn::<Slice::File>(
					Wire,
					&[json!(SourceText.clone()), json!(TargetText.clone())]
				)
				.await,
				Some(Ok(Value::Null)),
				"{Wire}"
			);

			assert!(!Source.exists(), "{Wire} source removed");

			assert_eq!(
				std::fs::read(&Target).unwrap(),
				b"renamed payload",
				"{Wire} target bytes"
			);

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

			// Missing source file error shape matches `FileRenameNative`.
			let MissingSource = Dir.join(format!("missing-source-{Index}.txt"));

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
					"Failed to rename: {} -> {} (",
					MissingText, TargetText
				)),
				"unexpected missing-source rename error: {MissingOutcome}"
			);

			// URI object inputs decode to the same native paths.
			let URISource = Dir.join(format!("uri-source-{Index}.txt"));

			let URITarget = Dir.join(format!("uri-target-{Index}.txt"));

			std::fs::write(&URISource, b"uri rename").unwrap();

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

			assert!(!URISource.exists());

			assert_eq!(std::fs::read(&URITarget).unwrap(), b"uri rename");
		}

		let _ = std::fs::remove_dir_all(&Dir);
	});
}

use crate::IPC::CommandRuntime::Slice;
