//! # LibraryMountain::IPC::ReactorCommands::Test::DecodeAcceptsStringAndUriPaths: typed path decode

#[test]
fn Fn() {
	use serde_json::json;

	use crate::IPC::WindServiceHandlers::Shared::Utilities::Path::PathExtraction::Fn::Fn as ExtractPath;

	use super::super::{Command, Decode};

	let Wires = [
		Store::Foundation::Vocabulary::IPC::File_Read_File,
		Store::Foundation::Vocabulary::IPC::File_Stat,
		Store::Foundation::Vocabulary::IPC::File_Readdir,
	];

	for Wire in Wires {
		let Plain = "/tmp/land reactor/decode plain.txt";

		let Decoded = Decode::Fn::Fn(Wire, &[json!(Plain)])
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

		let Decoded = Decode::Fn::Fn(Wire, &[FsArgument.clone()])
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

		let Decoded = Decode::Fn::Fn(Wire, &[UriArgument.clone()])
			.unwrap()
			.expect("URI path decodes");

		assert_eq!(Decoded.path(), ExtractPath(&UriArgument).unwrap());
	}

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

	assert!(matches!(Read, Command::Enum::ReadFile { .. }));

	assert!(matches!(Stat, Command::Enum::Stat { .. }));

	assert!(matches!(ReadDir, Command::Enum::ReadDir { .. }));

	assert_eq!(Read.wire(), Store::Foundation::Vocabulary::IPC::File_Read_File);

	assert_eq!(Stat.descriptor().channel, Common::IPC::Channel::Enum::FileStat);

	assert_eq!(
		ReadDir.descriptor().channel,
		Common::IPC::Channel::Enum::FileReaddir
	);
}
