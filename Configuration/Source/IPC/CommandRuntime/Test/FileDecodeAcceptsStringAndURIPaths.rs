//! # LibraryMountain::IPC::CommandRuntime::Test::FileDecodeAcceptsStringAndURIPaths: typed path decode

#[test]
fn Fn() {
	use serde_json::json;

	use crate::IPC::WindServiceHandlers::Shared::Utilities::Path::PathExtraction::Fn::Fn as ExtractPath;

	use super::super::{Command, Decode};

	for Wire in [
		Store::Foundation::Vocabulary::IPC::File::Exists::Const,
		Store::Foundation::Vocabulary::IPC::File::Read_File::Const,
		Store::Foundation::Vocabulary::IPC::File::Readdir::Const,
		Store::Foundation::Vocabulary::IPC::File::Realpath::Const,
		Store::Foundation::Vocabulary::IPC::File::Stat::Const,
		Store::Foundation::Vocabulary::IPC::File::Write_File::Const,
	] {
		let Plain = "/tmp/land reactor/decode plain.txt";

		// The trailing content argument is only read by `file:writeFile`;
		// the read-only wires ignore extra positional arguments just as their
		// handlers do.
		let WithContent =
			|Resource: serde_json::Value| vec![Resource, json!("body")];

		let Decoded =
			Decode::Fn::Fn::<Slice::File>(Wire, &WithContent(json!(Plain)))
				.unwrap()
				.expect("supported wire decodes");

		assert_eq!(Decoded.path(), ExtractPath(&json!(Plain)).unwrap());

		assert_eq!(Decoded.wire(), Wire);

		assert_eq!(Decoded.descriptor().wire, Wire);

		let FSPath = if cfg!(windows) {
			"C:\\land\\decode fs.txt"
		} else {
			"/tmp/land/decode fs.txt"
		};

		let FSArgument = json!({ "fsPath":FSPath, "scheme":"file" });

		let Decoded = Decode::Fn::Fn::<Slice::File>(
			Wire,
			&WithContent(FSArgument.clone()),
		)
		.unwrap()
		.expect("URI fsPath decodes");

		assert_eq!(Decoded.path(), ExtractPath(&FSArgument).unwrap());

		assert_eq!(Decoded.path(), FSPath);

		let URIArgument = json!({ "path":(if cfg!(windows) {
			"/C:/land/decode uri.txt"
		} else {
			"/tmp/land/decode%20uri.txt"
		}), "scheme":"file" });

		assert_eq!(
			Decode::Fn::Fn::<Slice::File>(
				Wire,
				&WithContent(URIArgument.clone())
			)
			.unwrap()
			.expect("URI path decodes")
			.path(),
			ExtractPath(&URIArgument).unwrap()
		);
	}

	let Exists = Decode::Fn::Fn::<Slice::File>(
		Store::Foundation::Vocabulary::IPC::File::Exists::Const,
		&[json!("/tmp/a")],
	)
	.unwrap()
	.unwrap();

	let Read = Decode::Fn::Fn::<Slice::File>(
		Store::Foundation::Vocabulary::IPC::File::Read_File::Const,
		&[json!("/tmp/a")],
	)
	.unwrap()
	.unwrap();

	let Stat = Decode::Fn::Fn::<Slice::File>(
		Store::Foundation::Vocabulary::IPC::File::Stat::Const,
		&[json!("/tmp/a")],
	)
	.unwrap()
	.unwrap();

	let ReadDir = Decode::Fn::Fn::<Slice::File>(
		Store::Foundation::Vocabulary::IPC::File::Readdir::Const,
		&[json!("/tmp/a")],
	)
	.unwrap()
	.unwrap();

	let Realpath = Decode::Fn::Fn::<Slice::File>(
		Store::Foundation::Vocabulary::IPC::File::Realpath::Const,
		&[json!("/tmp/a")],
	)
	.unwrap()
	.unwrap();

	let WriteFile = Decode::Fn::Fn::<Slice::File>(
		Store::Foundation::Vocabulary::IPC::File::Write_File::Const,
		&[json!("/tmp/a"), json!("body")],
	)
	.unwrap()
	.unwrap();

	assert!(matches!(Exists, Command::File::Exists { .. }));

	assert!(matches!(Read, Command::File::ReadFile { .. }));

	assert!(matches!(Stat, Command::File::Stat { .. }));

	assert!(matches!(ReadDir, Command::File::ReadDir { .. }));

	assert!(matches!(Realpath, Command::File::Realpath { .. }));

	assert!(matches!(WriteFile, Command::File::WriteFile { .. }));

	assert_eq!(
		Exists.wire(),
		Store::Foundation::Vocabulary::IPC::File::Exists::Const
	);

	assert_eq!(
		Read.wire(),
		Store::Foundation::Vocabulary::IPC::File::Read_File::Const
	);

	assert_eq!(Stat.descriptor().channel, Common::IPC::Channel::Enum::FileStat);

	assert_eq!(
		ReadDir.descriptor().channel,
		Common::IPC::Channel::Enum::FileReaddir
	);

	assert_eq!(
		Realpath.wire(),
		Store::Foundation::Vocabulary::IPC::File::Realpath::Const
	);

	assert_eq!(
		Realpath.descriptor().channel,
		Common::IPC::Channel::Enum::FileRealpath
	);

	assert_eq!(
		WriteFile.wire(),
		Store::Foundation::Vocabulary::IPC::File::Write_File::Const
	);

	assert_eq!(
		WriteFile.descriptor().channel,
		Common::IPC::Channel::Enum::FileWriteFile
	);
}

use crate::IPC::CommandRuntime::Slice;
