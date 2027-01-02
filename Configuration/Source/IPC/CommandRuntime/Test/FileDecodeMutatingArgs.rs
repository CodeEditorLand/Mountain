//! # LibraryMountain::IPC::CommandRuntime::Test::FileDecodeMutatingArgs: typed decode for the mutating file wires

#[test]
fn Fn() {
	use serde_json::json;

	use crate::IPC::WindServiceHandlers::Shared::Utilities::Path::PathExtraction::Fn::Fn as ExtractPath;

	use super::super::{Command, Decode};

	let Invalid =
		"File path must be a string or URI object with path/fsPath field";

	let Dir = "/tmp/land reactor/mutating dir";

	let Source = "/tmp/land reactor/source.txt";

	let Target = "/tmp/land reactor/target.txt";

	let ExpectedDir = ExtractPath(&json!(Dir)).unwrap();

	let ExpectedSource = ExtractPath(&json!(Source)).unwrap();

	let ExpectedTarget = ExtractPath(&json!(Target)).unwrap();

	// Delete decodes the optional `arguments[1].recursive` bool with the
	// handler's `Flagged` + `Default` semantics: only a boolean `true` is true.
	let DeleteWire = Store::Foundation::Vocabulary::IPC::File::Delete::Const;

	for (Arguments, Expected) in [
		(vec![json!(Dir)], false),
		(vec![json!(Dir), json!({ "recursive":true })], true),
		(vec![json!(Dir), json!({ "recursive":false })], false),
		(vec![json!(Dir), json!({ "recursive":"yes" })], false),
		(vec![json!(Dir), json!("not-an-object")], false),
		(vec![json!(Dir), json!(42)], false),
	] {
		let Decoded = Decode::Fn::Fn::<Slice::File>(DeleteWire, &Arguments)
			.unwrap()
			.unwrap();

		assert_eq!(Decoded.wire(), DeleteWire);

		assert_eq!(Decoded.path(), ExpectedDir);

		match Decoded {
			Command::File::Delete { path, recursive } => {
				assert_eq!(path, ExpectedDir);

				assert_eq!(recursive, Expected);
			},

			Other => panic!("expected Delete, got {Other:?}"),
		}
	}

	// The two-path mutating wires decode source and target in declaration
	// order.
	let Two_Path = [
		(Store::Foundation::Vocabulary::IPC::File::Rename::Const, "rename"),
		(Store::Foundation::Vocabulary::IPC::File::Move::Const, "move"),
		(Store::Foundation::Vocabulary::IPC::File::Copy::Const, "copy"),
		(
			Store::Foundation::Vocabulary::IPC::File::Clone_File::Const,
			"cloneFile",
		),
	];

	for (Wire, Label) in Two_Path {
		let Arguments = vec![json!(Source), json!(Target)];

		let Decoded =
			Decode::Fn::Fn::<Slice::File>(Wire, &Arguments).unwrap().unwrap();

		assert_eq!(Decoded.wire(), Wire, "{Label}");

		assert_eq!(Decoded.path(), ExpectedSource, "{Label}");

		match Decoded {
			Command::File::Rename { source, target } => {
				assert_eq!(Label, "rename");

				assert_eq!(source, ExpectedSource);

				assert_eq!(target, ExpectedTarget);
			},

			Command::File::Move { source, target } => {
				assert_eq!(Label, "move");

				assert_eq!(source, ExpectedSource);

				assert_eq!(target, ExpectedTarget);
			},

			Command::File::Copy { source, target } => {
				assert_eq!(Label, "copy");

				assert_eq!(source, ExpectedSource);

				assert_eq!(target, ExpectedTarget);
			},

			Command::File::CloneFile { source, target } => {
				assert_eq!(Label, "cloneFile");

				assert_eq!(source, ExpectedSource);

				assert_eq!(target, ExpectedTarget);
			},

			Other => {
				panic!("expected two-path command for {Label}, got {Other:?}")
			},
		}

		// URI object inputs decode through PathExtraction without a second
		// normalisation pass.
		let URIArguments = vec![
			json!({ "scheme":"file", "fsPath":Source }),
			json!({ "scheme":"file", "fsPath":Target }),
		];

		assert_eq!(
			Decode::Fn::Fn::<Slice::File>(Wire, &URIArguments)
				.unwrap()
				.unwrap()
				.path(),
			Source,
			"{Label} URI"
		);
	}

	// Mkdir decodes its directory path.
	let MkdirWire = Store::Foundation::Vocabulary::IPC::File::Mkdir::Const;

	let Decoded = Decode::Fn::Fn::<Slice::File>(MkdirWire, &[json!(Dir)])
		.unwrap()
		.unwrap();

	assert_eq!(Decoded.wire(), MkdirWire);

	assert_eq!(Decoded.path(), ExpectedDir);

	match Decoded {
		Command::File::Mkdir { path } => assert_eq!(path, ExpectedDir),

		Other => panic!("expected Mkdir, got {Other:?}"),
	}

	// Missing-argument error strings match the native handlers.
	assert_eq!(
		Decode::Fn::Fn::<Slice::File>(DeleteWire, &[]).unwrap_err(),
		"Missing file path"
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::File>(MkdirWire, &[]).unwrap_err(),
		"Missing directory path"
	);

	for (Wire, Label) in Two_Path {
		assert_eq!(
			Decode::Fn::Fn::<Slice::File>(Wire, &[]).unwrap_err(),
			"Missing source path",
			"{Label}"
		);

		assert_eq!(
			Decode::Fn::Fn::<Slice::File>(Wire, &[json!(Source)]).unwrap_err(),
			"Missing target path",
			"{Label}"
		);

		assert_eq!(
			Decode::Fn::Fn::<Slice::File>(Wire, &[json!(42), json!(Target)])
				.unwrap_err(),
			Invalid,
			"{Label} source"
		);

		assert_eq!(
			Decode::Fn::Fn::<Slice::File>(Wire, &[json!(Source), json!(42)])
				.unwrap_err(),
			Invalid,
			"{Label} target"
		);
	}

	assert_eq!(
		Decode::Fn::Fn::<Slice::File>(DeleteWire, &[json!(42)]).unwrap_err(),
		Invalid
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::File>(MkdirWire, &[json!(42)]).unwrap_err(),
		Invalid
	);
}

use crate::IPC::CommandRuntime::Slice;
