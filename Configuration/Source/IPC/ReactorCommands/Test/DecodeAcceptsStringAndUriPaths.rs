//! # LibraryMountain::IPC::ReactorCommands::Test::DecodeAcceptsStringAndUriPaths: typed path decode

#[test]
fn Fn() {

	use serde_json::json;

	use crate::IPC::WindServiceHandlers::Shared::Utilities::Path::PathExtraction::Fn::Fn as ExtractPath;

	use super::super::{Command, Decode};

	let Wires = [
		Store::Foundation::Vocabulary::IPC::File_Exists,

		Store::Foundation::Vocabulary::IPC::File_Read_File,

		Store::Foundation::Vocabulary::IPC::File_Readdir,

		Store::Foundation::Vocabulary::IPC::File_Realpath,

		Store::Foundation::Vocabulary::IPC::File_Stat,

		Store::Foundation::Vocabulary::IPC::File_Write_File,
	];

	for Wire in Wires {
		let Plain = "/tmp/land reactor/decode plain.txt";

		// The trailing content argument is only read by `file:writeFile`;
		// the read-only wires ignore extra positional arguments just as their
		// handlers do.
		let WithContent =
			|Resource:serde_json::Value| vec![Resource, json!("body")];

		let Decoded = Decode::Fn::Fn(Wire, &WithContent(json!(Plain)))
			.unwrap()
			.expect("supported wire decodes");

		assert_eq!(Decoded.path(), ExtractPath(&json!(Plain)).unwrap());

		assert_eq!(Decoded.wire(), Wire);

		assert_eq!(Decoded.descriptor().wire, Wire);

		let FsPath = if cfg!(windows) {
			"C:\\land\\decode fs.txt"
		} else {
			"/tmp/land/decode fs.txt"
		};

		let FsArgument = json!({ "fsPath":FsPath, "scheme":"file" });

		let Decoded = Decode::Fn::Fn(Wire, &WithContent(FsArgument.clone()))
			.unwrap()
			.expect("URI fsPath decodes");

		assert_eq!(Decoded.path(), ExtractPath(&FsArgument).unwrap());

		assert_eq!(Decoded.path(), FsPath);

		let UriPath = if cfg!(windows) {
			"/C:/land/decode uri.txt"
		} else {
			"/tmp/land/decode%20uri.txt"
		};

		let UriArgument = json!({ "path":UriPath, "scheme":"file" });

		let Decoded = Decode::Fn::Fn(Wire, &WithContent(UriArgument.clone()))
			.unwrap()
			.expect("URI path decodes");

		assert_eq!(Decoded.path(), ExtractPath(&UriArgument).unwrap());
	}

	let Exists = Decode::Fn::Fn(
		Store::Foundation::Vocabulary::IPC::File_Exists,

		&[json!("/tmp/a")],
	)
	.unwrap()
	.unwrap();

	let Read = Decode::Fn::Fn(
		Store::Foundation::Vocabulary::IPC::File_Read_File,

		&[json!("/tmp/a")],
	)
	.unwrap()
	.unwrap();

	let Stat = Decode::Fn::Fn(
		Store::Foundation::Vocabulary::IPC::File_Stat,

		&[json!("/tmp/a")],
	)
	.unwrap()
	.unwrap();

	let ReadDir = Decode::Fn::Fn(
		Store::Foundation::Vocabulary::IPC::File_Readdir,

		&[json!("/tmp/a")],
	)
	.unwrap()
	.unwrap();

	let Realpath = Decode::Fn::Fn(
		Store::Foundation::Vocabulary::IPC::File_Realpath,

		&[json!("/tmp/a")],
	)
	.unwrap()
	.unwrap();

	let WriteFile = Decode::Fn::Fn(
		Store::Foundation::Vocabulary::IPC::File_Write_File,

		&[json!("/tmp/a"), json!("body")],
	)
	.unwrap()
	.unwrap();

	assert!(matches!(Exists, Command::Enum::Exists { .. }));

	assert!(matches!(Read, Command::Enum::ReadFile { .. }));

	assert!(matches!(Stat, Command::Enum::Stat { .. }));

	assert!(matches!(ReadDir, Command::Enum::ReadDir { .. }));

	assert!(matches!(Realpath, Command::Enum::Realpath { .. }));

	assert!(matches!(WriteFile, Command::Enum::WriteFile { .. }));

	assert_eq!(Exists.wire(), Store::Foundation::Vocabulary::IPC::File_Exists);

	assert_eq!(Read.wire(), Store::Foundation::Vocabulary::IPC::File_Read_File);

	assert_eq!(Stat.descriptor().channel, Common::IPC::Channel::Enum::FileStat);

	assert_eq!(
		ReadDir.descriptor().channel,

		Common::IPC::Channel::Enum::FileReaddir
	);

	assert_eq!(
		Realpath.wire(),

		Store::Foundation::Vocabulary::IPC::File_Realpath
	);

	assert_eq!(
		Realpath.descriptor().channel,

		Common::IPC::Channel::Enum::FileRealpath
	);

	assert_eq!(
		WriteFile.wire(),

		Store::Foundation::Vocabulary::IPC::File_Write_File
	);

	assert_eq!(
		WriteFile.descriptor().channel,

		Common::IPC::Channel::Enum::FileWriteFile
	);
}
