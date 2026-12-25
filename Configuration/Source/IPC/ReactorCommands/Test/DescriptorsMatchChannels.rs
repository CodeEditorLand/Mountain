//! # LibraryMountain::IPC::ReactorCommands::Test::DescriptorsMatchChannels: descriptor table agrees with Common channels

#[test]
fn Fn() {
	use std::str::FromStr;

	use Common::IPC::Channel::Enum as Channel;

	use super::super::Descriptor::{
		All,
		ArgKind,
		ArgSource,
		CancelPolicy,
		Find,
		Lane,
		ResultKind,
	};

	let Descriptors = All::Fn();

	assert_eq!(Descriptors.len(), 6);

	// The table MUST be strictly sorted by wire so `Find::Fn` can
	// binary-search.
	for Pair in Descriptors.windows(2) {
		assert!(
			Pair[0].wire < Pair[1].wire,
			"descriptor table not sorted: {} then {}",
			Pair[0].wire,
			Pair[1].wire
		);
	}

	let Expected = [
		(
			Store::Foundation::Vocabulary::IPC::File_Exists,
			Channel::FileExists,
			"file:exists",
			"IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileExistsNative::Fn",
			Lane::Enum::High,
		),
		(
			Store::Foundation::Vocabulary::IPC::File_Read_File,
			Channel::FileReadFile,
			"file:readFile",
			"IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileReadNative::Fn",
			Lane::Enum::High,
		),
		(
			Store::Foundation::Vocabulary::IPC::File_Readdir,
			Channel::FileReaddir,
			"file:readdir",
			"IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileReaddirNative::Fn",
			Lane::Enum::Normal,
		),
		(
			Store::Foundation::Vocabulary::IPC::File_Realpath,
			Channel::FileRealpath,
			"file:realpath",
			"IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileRealpath::Fn",
			Lane::Enum::Normal,
		),
		(
			Store::Foundation::Vocabulary::IPC::File_Stat,
			Channel::FileStat,
			"file:stat",
			"IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileStatNative::Fn",
			Lane::Enum::High,
		),
		(
			Store::Foundation::Vocabulary::IPC::File_Write_File,
			Channel::FileWriteFile,
			"file:writeFile",
			"IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileWriteNative::Fn",
			Lane::Enum::High,
		),
	];

	for (Descriptor, (Wire, ChannelVariant, WireText, Target, ExpectedLane)) in
		Descriptors.iter().zip(Expected.iter())
	{
		assert_eq!(Descriptor.wire, *Wire);

		assert_eq!(Descriptor.wire, *WireText);

		assert_eq!(Descriptor.channel, *ChannelVariant);

		assert_eq!(
			Channel::from_str(Descriptor.wire).unwrap(),
			Descriptor.channel
		);

		assert_eq!(Descriptor.channel.AsStr(), Descriptor.wire);

		assert_eq!(
			Descriptor.lane,
			Lane::Enum::from(Descriptor.channel.Priority())
		);

		assert_eq!(Descriptor.lane, *ExpectedLane);

		assert_eq!(Descriptor.result, ResultKind::Enum::Json);

		assert_eq!(Descriptor.cancel, CancelPolicy::Enum::None);

		assert_eq!(Descriptor.feature_gate, Some("ReactorCommands"));

		assert_eq!(Descriptor.target, *Target);

		assert!(!Descriptor.result_layout.is_empty());

		assert_eq!(
			Descriptor.args.len(),
			if Descriptor.channel == Channel::FileWriteFile { 2 } else { 1 }
		);

		assert_eq!(Descriptor.args[0].kind, ArgKind::Enum::Path);

		assert_eq!(Descriptor.args[0].source, ArgSource::Enum::Positional(0));

		assert!(Descriptor.args[0].required);

		assert_eq!(
			Descriptor.args[0].name,
			match Descriptor.channel {
				Channel::FileReaddir => "directory path",

				Channel::FileRealpath => "path",

				_ => "file path",
			}
		);

		if Descriptor.channel == Channel::FileWriteFile {
			assert_eq!(Descriptor.args[1].name, "file content");

			assert_eq!(Descriptor.args[1].kind, ArgKind::Enum::Content);

			assert_eq!(
				Descriptor.args[1].source,
				ArgSource::Enum::Positional(1)
			);

			assert!(Descriptor.args[1].required);
		}

		let Found =
			Find::Fn(Descriptor.wire).expect("descriptor found by wire");

		assert!(std::ptr::eq(Found, Descriptor));
	}

	// Channel::Priority classifies exists/readFile/stat/writeFile High and
	// readdir/realpath Normal.
	assert_eq!(Descriptors[0].lane, Lane::Enum::High);

	assert_eq!(Descriptors[1].lane, Lane::Enum::High);

	assert_eq!(Descriptors[2].lane, Lane::Enum::Normal);

	assert_eq!(Descriptors[3].lane, Lane::Enum::Normal);

	assert_eq!(Descriptors[4].lane, Lane::Enum::High);

	assert_eq!(Descriptors[5].lane, Lane::Enum::High);

	// Wires still served by the default dispatcher are not registered here.
	for Unsupported in [
		"file:write",
		"file:read",
		"file:delete",
		"file:rename",
		"file:move",
		"file:mkdir",
		"file:copy",
		"file:cloneFile",
		"file:readBinary",
		"file:writeBinary",
		"file:renameFileAtomic",
	] {
		assert!(
			Find::Fn(Unsupported).is_none(),
			"{Unsupported} must stay on the default dispatcher"
		);
	}
}
