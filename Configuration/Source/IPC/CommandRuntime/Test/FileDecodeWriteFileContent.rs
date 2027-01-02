//! # LibraryMountain::IPC::CommandRuntime::Test::FileDecodeWriteFileContent: writeFile content and external-URI decode

#[test]
fn Fn() {
	use base64::{Engine as _, engine::general_purpose::STANDARD as B64};
	use serde_json::json;

	use crate::IPC::WindServiceHandlers::Shared::Utilities::{
		Path::PathExtraction::Fn::Fn as ExtractPath,
		Wire::BufferBytes::Fn as BufferBytes,
	};
	use super::super::{Command, Decode};

	let Wire = Store::Foundation::Vocabulary::IPC::File::Write_File::Const;

	let Plain = "/tmp/land reactor/write.txt";

	let Shapes = [
		json!("hello UTF-8 \u{00e9}"),
		json!([0, 1, 255]),
		json!([0, 1, 255, 256, -1, "dropped"]),
		json!({ "buffer":[9, 8, 7] }),
		json!({ "buffer": B64.encode([1u8, 2, 3, 250, 251]) }),
		json!({ "buffer":"%%% not base64 %%%" }),
		json!({ "key":"value" }),
		json!(""),
	];

	for Content in Shapes {
		let Expected = BufferBytes(&Content).expect("content shape decodes");

		let Decoded = Decode::Fn::Fn::<Slice::File>(
			Wire,
			&[json!(Plain), Content.clone()],
		)
		.unwrap()
		.expect("writeFile decodes");

		assert_eq!(Decoded.wire(), Wire);

		assert_eq!(Decoded.path(), ExtractPath(&json!(Plain)).unwrap());

		match Decoded {
			Command::File::WriteFile { content, external, .. } => {
				assert_eq!(content, Expected);

				assert_eq!(external, None);
			},

			Other => panic!("expected WriteFile, got {Other:?}"),
		}
	}

	// The content decoder owns the error strings; decode must not rewrite them.
	for Bad in [json!(42), json!(true), json!({ "buffer":42 })] {
		assert_eq!(
			Decode::Fn::Fn::<Slice::File>(Wire, &[json!(Plain), Bad.clone()])
				.unwrap_err(),
			BufferBytes(&Bad).unwrap_err()
		);
	}

	// `external` is captured from the resource argument exactly like the
	// handler's `M!(... |> Key("external") |> Texted)` pipeline: only a string
	// counts, anything else is ignored.
	let FSPath = if cfg!(windows) {
		"C:\\land\\write external.txt"
	} else {
		"/tmp/land/write external.txt"
	};

	let External = "file:///land/write-external.txt";

	let WithExternal = json!({
		"external":External,
		"fsPath":FSPath,
		"scheme":"file",
	});

	match Decode::Fn::Fn::<Slice::File>(
		Wire,
		&[WithExternal.clone(), json!("body")],
	)
	.unwrap()
	.unwrap()
	{
		Command::File::WriteFile { path, content, external } => {
			assert_eq!(path, ExtractPath(&WithExternal).unwrap());

			assert_eq!(path, FSPath);

			assert_eq!(content, b"body");

			assert_eq!(external.as_deref(), Some(External));
		},

		Other => panic!("expected WriteFile, got {Other:?}"),
	}

	let NonStringExternal = json!({
		"external":42,
		"fsPath":FSPath,
		"scheme":"file",
	});

	match Decode::Fn::Fn::<Slice::File>(
		Wire,
		&[NonStringExternal.clone(), json!("body")],
	)
	.unwrap()
	.unwrap()
	{
		Command::File::WriteFile { path, external, .. } => {
			assert_eq!(path, ExtractPath(&NonStringExternal).unwrap());

			assert_eq!(external, None);
		},

		Other => panic!("expected WriteFile, got {Other:?}"),
	}

	// A plain string resource carries no external URI hint.
	let Decoded =
		Decode::Fn::Fn::<Slice::File>(Wire, &[json!(Plain), json!("body")])
			.unwrap()
			.unwrap();

	match Decoded {
		Command::File::WriteFile { path, external, .. } => {
			assert_eq!(path, ExtractPath(&json!(Plain)).unwrap());

			assert_eq!(external, None);
		},

		Other => panic!("expected WriteFile, got {Other:?}"),
	}
}

use crate::IPC::CommandRuntime::Slice;
