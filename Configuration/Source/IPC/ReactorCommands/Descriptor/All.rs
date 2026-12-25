//! # LibraryMountain::IPC::ReactorCommands::Descriptor::All: static command descriptor table
//!
//! ## Contract
//!
//! - `Fn() -> &'static [CommandDescriptor::Struct]` returns the three
//!   descriptors for `file:readFile`, `file:stat` and `file:readdir`.
//! - Each descriptor's `lane` is derived from `channel.Priority()` so the
//!   metadata cannot drift from `Common::IPC::Channel::Priority`.
//!
//! ## Limits
//!
//! - Built once on first access and immutable afterwards.

/// The three hot read-only file command descriptors.
pub fn Fn() -> &'static [CommandDescriptor::Struct] {
	static DESCRIPTORS:LazyLock<Vec<CommandDescriptor::Struct>> = LazyLock::new(
		|| {
			vec![
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::File_Read_File,

					channel:Common::IPC::Channel::Enum::FileReadFile,

					args:&[ArgSpec::Struct {
						name:"file path",

						source:ArgSource::Enum::Positional(0),

						kind:ArgKind::Enum::Path,

						required:true,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"{ \"buffer\": base64 string }",

					lane:Common::IPC::Channel::Enum::FileReadFile
						.Priority()
						.into(),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileReadNative::Fn",

					feature_gate:Some("ReactorCommands"),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::File_Stat,

					channel:Common::IPC::Channel::Enum::FileStat,

					args:&[ArgSpec::Struct {
						name:"file path",

						source:ArgSource::Enum::Positional(0),

						kind:ArgKind::Enum::Path,

						required:true,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"{ \"ctime\": number, \"mtime\": number, \"size\": number, \"type\": 1|2 }",

					lane:Common::IPC::Channel::Enum::FileStat.Priority().into(),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileStatNative::Fn",

					feature_gate:Some("ReactorCommands"),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::File_Readdir,

					channel:Common::IPC::Channel::Enum::FileReaddir,

					args:&[ArgSpec::Struct {
						name:"directory path",

						source:ArgSource::Enum::Positional(0),

						kind:ArgKind::Enum::Path,

						required:true,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"[[name: string, fileType: 1|2|64]]",

					lane:Common::IPC::Channel::Enum::FileReaddir
						.Priority()
						.into(),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileReaddirNative::Fn",

					feature_gate:Some("ReactorCommands"),
				},
			]
		},
	);

	DESCRIPTORS.as_slice()
}

use std::sync::LazyLock;

use super::{
	ArgKind,
	ArgSource,
	ArgSpec,
	CancelPolicy,
	CommandDescriptor,
	ResultKind,
};
