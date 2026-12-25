//! # LibraryMountain::IPC::ReactorCommands::Descriptor::All: static command descriptor table
//!
//! ## Contract
//!
//! - `Fn() -> &'static [CommandDescriptor::Struct]` returns the six descriptors
//!   for `file:exists`, `file:readFile`, `file:readdir`, `file:realpath`,
//!   `file:stat` and `file:writeFile`, in strict ascending wire order so
//!   `Find::Fn` can binary-search the table.
//! - Each descriptor's `lane` is derived from `channel.Priority()` so the
//!   metadata cannot drift from `Common::IPC::Channel::Priority`.
//!
//! ## Limits
//!
//! - Built once on first access and immutable afterwards.
//! - Rows MUST stay sorted by `wire`; `DescriptorsMatchChannels` asserts strict
//!   ascending order and a duplicate wire would break lookup.

/// The six descriptor-backed file command rows, sorted by wire.
pub fn Fn() -> &'static [CommandDescriptor::Struct] {
	static DESCRIPTORS:LazyLock<Vec<CommandDescriptor::Struct>> = LazyLock::new(
		|| {
			vec![
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::File_Exists,

					channel:Common::IPC::Channel::Enum::FileExists,

					args:&[ArgSpec::Struct {
						name:"file path",

						source:ArgSource::Enum::Positional(0),

						kind:ArgKind::Enum::Path,

						required:true,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"boolean",

					lane:Common::IPC::Channel::Enum::FileExists
						.Priority()
						.into(),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileExistsNative::Fn",

					feature_gate:Some("ReactorCommands"),

					capability:Capability::new("file.exists"),

					fallback:Fallback::Legacy,
				},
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

					capability:Capability::new("file.read"),

					fallback:Fallback::Legacy,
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

					capability:Capability::new("file.readdir"),

					fallback:Fallback::Legacy,
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::File_Realpath,

					channel:Common::IPC::Channel::Enum::FileRealpath,

					args:&[ArgSpec::Struct {
						name:"path",

						source:ArgSource::Enum::Positional(0),

						kind:ArgKind::Enum::Path,

						required:true,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"{ \"$mid\": 1, \"scheme\": \"file\", \"authority\": string, \"path\": string, \"query\": \"\", \"fragment\": \"\" }",

					lane:Common::IPC::Channel::Enum::FileRealpath
						.Priority()
						.into(),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileRealpath::Fn",

					feature_gate:Some("ReactorCommands"),

					capability:Capability::new("file.realpath"),

					fallback:Fallback::Legacy,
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

					capability:Capability::new("file.stat"),

					fallback:Fallback::Legacy,
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::File_Write_File,

					channel:Common::IPC::Channel::Enum::FileWriteFile,

					args:&[
						ArgSpec::Struct {
							name:"file path",

							source:ArgSource::Enum::Positional(0),

							kind:ArgKind::Enum::Path,

							required:true,
						},
						ArgSpec::Struct {
							name:"file content",

							source:ArgSource::Enum::Positional(1),

							kind:ArgKind::Enum::Content,

							required:true,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"{ \"ctime\": number, \"mtime\": number, \"size\": number, \"type\": 1|2 }",

					lane:Common::IPC::Channel::Enum::FileWriteFile
						.Priority()
						.into(),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileWriteNative::Fn",

					feature_gate:Some("ReactorCommands"),

					capability:Capability::new("file.write"),

					fallback:Fallback::Legacy,
				},
			]
		},
	);

	DESCRIPTORS.as_slice()
}

use std::sync::LazyLock;

use Reactor::Capability::{Capability, Fallback};

use super::{
	ArgKind,
	ArgSource,
	ArgSpec,
	CancelPolicy,
	CommandDescriptor,
	ResultKind,
};
