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

	assert_eq!(Descriptors.len(), 3);

	let Expected = [
		(
			Store::Foundation::Vocabulary::IPC::File_Read_File,
			Channel::FileReadFile,
			"file:readFile",
		),
		(
			Store::Foundation::Vocabulary::IPC::File_Stat,
			Channel::FileStat,
			"file:stat",
		),
		(
			Store::Foundation::Vocabulary::IPC::File_Readdir,
			Channel::FileReaddir,
			"file:readdir",
		),
	];

	for (Descriptor, (Wire, ChannelVariant, WireText)) in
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

		assert_eq!(Descriptor.result, ResultKind::Enum::Json);

		assert_eq!(Descriptor.cancel, CancelPolicy::Enum::None);

		assert_eq!(Descriptor.feature_gate, Some("ReactorCommands"));

		assert!(!Descriptor.target.is_empty());

		assert!(!Descriptor.result_layout.is_empty());

		assert_eq!(Descriptor.args.len(), 1);

		assert_eq!(Descriptor.args[0].kind, ArgKind::Enum::Path);

		assert_eq!(Descriptor.args[0].source, ArgSource::Enum::Positional(0));

		assert!(Descriptor.args[0].required);

		let Found =
			Find::Fn(Descriptor.wire).expect("descriptor found by wire");

		assert!(std::ptr::eq(Found, Descriptor));
	}

	// Channel::Priority classifies readFile/stat High and readdir Normal.
	assert_eq!(Descriptors[0].lane, Lane::Enum::High);

	assert_eq!(Descriptors[1].lane, Lane::Enum::High);

	assert_eq!(Descriptors[2].lane, Lane::Enum::Normal);

	assert!(Find::Fn("file:writeFile").is_none());
}
