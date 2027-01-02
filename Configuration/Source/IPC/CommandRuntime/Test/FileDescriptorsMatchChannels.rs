//! # LibraryMountain::IPC::CommandRuntime::Test::FileDescriptorsMatchChannels: descriptor table agrees with Common channels
//!
//! ## Contract
//!
//! - The test derives every expected column from canonical facts or descriptor
//!   invariants instead of mirroring the table: `wire` from `channel.AsStr()`,
//!   `lane` from `channel.Priority()`, fixed policy from the table constants,
//!   and authored policy by comparing the expanded descriptor with the
//!   `Rows::ROWS` source row it came from.
//! - Strict ascending wire order, unique channels/wires, capability naming
//!   policy and argument-shape invariants are asserted for every row.
//! - Argument-shape assertions below pin the decode contract (names, sources,
//!   kinds, required flags) of the authored rows.

#[test]
fn Fn() {
	use std::str::FromStr;

	use Common::IPC::Channel::Enum as Channel;

	use crate::IPC::CommandDescriptor::{
		All::File as All,
		ArgKind,
		ArgSource,
		CancelPolicy,
		Expand,
		FileRows as Rows,
		Find,
		Lane,
		ResultKind,
	};

	let Descriptors = All::Fn();

	// One expanded descriptor per authored source row.
	assert_eq!(Descriptors.len(), Rows::ROWS.len());

	assert_eq!(Descriptors.len(), Expand::FILE_ROW_COUNT);

	assert_eq!(Expand::File_All().len(), Descriptors.len());

	// Every authored row satisfies the same const-evaluated invariants the
	// table's compile-time assertion checks.
	assert!(Expand::Valid(Rows::ROWS, true));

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

	let mut Seen_Wires = BBTreeSet::new();

	let mut Seen_Channels = BBTreeSet::new();

	for (Descriptor, Source) in Descriptors.iter().zip(Rows::ROWS.iter()) {
		// The expansion is a pure projection of the authored row.
		assert_eq!(Descriptor.channel, Source.channel);

		assert_eq!(Descriptor.args.len(), Source.args.len());

		assert_eq!(Descriptor.result_layout, Source.result_layout);

		assert_eq!(Descriptor.target, Source.target);

		assert_eq!(
			Descriptor.capability,
			Reactor::Capability::Capability::Capability::new(Source.capability)
		);

		// Derived wire and lane agree with the canonical channel table.
		assert_eq!(Descriptor.wire, Descriptor.channel.AsStr());

		assert_eq!(Descriptor.wire, Source.channel.AsStr());

		assert_eq!(
			Channel::from_str(Descriptor.wire).unwrap(),
			Descriptor.channel
		);

		assert_eq!(
			Descriptor.lane,
			Lane::ReactorDescriptorLaneEnum::from(
				Descriptor.channel.Priority()
			)
		);

		assert_eq!(
			Descriptor.lane,
			Lane::ReactorDescriptorLaneEnum::From_Priority(
				Descriptor.channel.Priority()
			)
		);

		// Fixed table policy is derived, never authored per row.
		assert_eq!(
			Descriptor.result,
			ResultKind::ReactorDescriptorResultKind::JSON
		);

		assert_eq!(
			Descriptor.cancel,
			CancelPolicy::ReactorDescriptorCancelPolicy::None
		);

		assert_eq!(Descriptor.feature_gate, Some(All::FEATURE_GATE));

		assert_eq!(Descriptor.feature_gate, Some("ReactorCommands"));

		assert_eq!(Descriptor.fallback, Reactor::Capability::Fallback::Fallback::Legacy);

		// Authored metadata is non-empty and follows the capability policy.
		assert!(!Descriptor.target.is_empty());

		assert!(!Descriptor.result_layout.is_empty());

		assert!(Expand::Capability_Valid_File(
			Descriptor.channel,
			Descriptor.capability.as_str()
		));

		// Wires and channels are unique, and every wire resolves to this row.
		assert!(
			Seen_Wires.insert(Descriptor.wire),
			"duplicate wire {}",
			Descriptor.wire
		);

		assert!(
			Seen_Channels.insert(Descriptor.channel.Name()),
			"duplicate channel {}",
			Descriptor.channel.Name()
		);

		assert!(std::ptr::eq(
			Find::Fn(Descriptor.wire).expect("descriptor found by wire"),
			Descriptor
		));
	}

	for Descriptor in Descriptors {
		let Two_Path = matches!(
			Descriptor.channel,
			Channel::FileCloneFile
				| Channel::FileCopy
				| Channel::FileMove
				| Channel::FileRename
		);

		assert_eq!(
			Descriptor.args.len(),
			if Two_Path
				|| Descriptor.channel == Channel::FileWriteFile
				|| Descriptor.channel == Channel::FileDelete
			{
				2
			} else {
				1
			}
		);

		assert_eq!(Descriptor.args[0].kind, ArgKind::ArgumentKind::Path);

		assert_eq!(
			Descriptor.args[0].source,
			ArgSource::ArgumentSource::Positional(0)
		);

		assert!(Descriptor.args[0].required);

		assert_eq!(
			Descriptor.args[0].name,
			match Descriptor.channel {
				Channel::FileReaddir | Channel::FileMkdir => "directory path",

				Channel::FileRealpath => "path",

				Channel::FileCloneFile
				| Channel::FileCopy
				| Channel::FileMove
				| Channel::FileRename => "source path",

				_ => "file path",
			}
		);

		if Two_Path {
			assert_eq!(Descriptor.args[1].name, "target path");

			assert_eq!(Descriptor.args[1].kind, ArgKind::ArgumentKind::Path);

			assert_eq!(
				Descriptor.args[1].source,
				ArgSource::ArgumentSource::Positional(1)
			);

			assert!(Descriptor.args[1].required);
		}

		if Descriptor.channel == Channel::FileWriteFile {
			assert_eq!(Descriptor.args[1].name, "file content");

			assert_eq!(Descriptor.args[1].kind, ArgKind::ArgumentKind::Content);

			assert_eq!(
				Descriptor.args[1].source,
				ArgSource::ArgumentSource::Positional(1)
			);

			assert!(Descriptor.args[1].required);
		}

		if Descriptor.channel == Channel::FileDelete {
			assert_eq!(Descriptor.args[1].name, "recursive");

			assert_eq!(Descriptor.args[1].kind, ArgKind::ArgumentKind::Bool);

			assert_eq!(
				Descriptor.args[1].source,
				ArgSource::ArgumentSource::Field { index: 1, key: "recursive" }
			);

			assert!(!Descriptor.args[1].required);
		}
	}

	// Wires still served by the default dispatcher are not registered here.
	for Unsupported in [
		"file:write",
		"file:read",
		"file:readBinary",
		"file:writeBinary",
		"file:renameFileAtomic",
		"file:open",
		"file:close",
	] {
		assert!(
			Find::Fn(Unsupported).is_none(),
			"{Unsupported} must stay on the default dispatcher"
		);
	}
}

/// The file capability policy accepts the dotted wire and the three documented
/// verb shortenings, and rejects every other spelling.
#[test]
fn Capability_Policy_Matches_File_Wires() {
	use Common::IPC::Channel::Enum as Channel;

	use crate::IPC::CommandDescriptor::Expand;

	for Channel in [
		Channel::FileCloneFile,
		Channel::FileCopy,
		Channel::FileDelete,
		Channel::FileExists,
		Channel::FileMkdir,
		Channel::FileMove,
		Channel::FileReadFile,
		Channel::FileReaddir,
		Channel::FileRealpath,
		Channel::FileRename,
		Channel::FileStat,
		Channel::FileWriteFile,
	] {
		let Wire = Channel.AsStr();

		assert!(
			Expand::Capability_Valid_File(Channel, &Wire.replace(':', ".")),
			"{Wire} accepts its dotted wire as capability"
		);

		assert!(
			!Expand::Capability_Valid_File(Channel, "bogus.capability"),
			"{Wire} rejects an unrelated capability"
		);
	}

	assert!(Expand::Capability_Valid_File(
		Channel::FileCloneFile,
		"file.clone"
	));

	assert!(Expand::Capability_Valid_File(Channel::FileReadFile, "file.read"));

	assert!(Expand::Capability_Valid_File(
		Channel::FileWriteFile,
		"file.write"
	));

	assert!(!Expand::Capability_Valid_File(
		Channel::FileCloneFile,
		"file.cloneFile"
	));

	assert!(!Expand::Capability_Valid_File(Channel::FileCopy, "file.copyFile"));

	assert!(!Expand::Capability_Valid_File(
		Channel::FileReadFile,
		"file.readFile"
	));

	assert!(!Expand::Capability_Valid_File(
		Channel::FileWriteFile,
		"file.writeFile"
	));

	assert!(!Expand::Capability_Valid_File(Channel::FileDelete, "file.remove"));
}

use bbtree::unsync::BBTreeSet;

use crate::IPC::CommandRuntime::Slice;