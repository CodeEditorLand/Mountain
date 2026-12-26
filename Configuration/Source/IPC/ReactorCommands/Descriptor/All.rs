//! # LibraryMountain::IPC::ReactorCommands::Descriptor::All: static command descriptor table
//!
//! ## Contract
//!
//! - `Fn() -> &'static [CommandDescriptor::Struct]` returns the twelve
//!   descriptors for `file:cloneFile`, `file:copy`, `file:delete`,
//!   `file:exists`, `file:mkdir`, `file:move`, `file:readFile`, `file:readdir`,
//!   `file:realpath`, `file:rename`, `file:stat` and `file:writeFile`, in
//!   strict ascending wire order so `Find::Fn` can binary-search the table.
//! - Each descriptor's `lane` is derived from `channel.Priority()` so the
//!   metadata cannot drift from `Common::IPC::Channel::Priority`.
//!
//! ## Limits
//!
//! - Built once on first access and immutable afterwards.
//! - Rows MUST stay sorted by `wire`; `DescriptorsMatchChannels` asserts strict
//!   ascending order and a duplicate wire would break lookup.
//! - The managed binary wires `file:readBinary` and `file:writeBinary` are not
//!   listed because their handlers need `RunTime.Environment`'s `Reader` /
//!   `Writer`; `file:renameFileAtomic` has no vocabulary constant here.

/// The twelve descriptor-backed file command rows, sorted by wire.
pub fn Fn() -> &'static [CommandDescriptor::Struct] {

	static DESCRIPTORS:LazyLock<Vec<CommandDescriptor::Struct>> = LazyLock::new(
		|| {
			vec![
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::File_Clone_File,

					channel:Common::IPC::Channel::Enum::FileCloneFile,

					args:&[
						ArgSpec::Struct {
							name:"source path",

							source:ArgSource::Enum::Positional(0),

							kind:ArgKind::Enum::Path,

							required:true,
						},
						ArgSpec::Struct {
							name:"target path",

							source:ArgSource::Enum::Positional(1),

							kind:ArgKind::Enum::Path,

							required:true,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Common::IPC::Channel::Enum::FileCloneFile
						.Priority()
						.into(),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileCloneNative::Fn",

					feature_gate:Some("ReactorCommands"),

					capability:Capability::new("file.clone"),

					fallback:Fallback::Legacy,
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::File_Copy,

					channel:Common::IPC::Channel::Enum::FileCopy,

					args:&[
						ArgSpec::Struct {
							name:"source path",

							source:ArgSource::Enum::Positional(0),

							kind:ArgKind::Enum::Path,

							required:true,
						},
						ArgSpec::Struct {
							name:"target path",

							source:ArgSource::Enum::Positional(1),

							kind:ArgKind::Enum::Path,

							required:true,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Common::IPC::Channel::Enum::FileCopy.Priority().into(),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileCloneNative::Fn",

					feature_gate:Some("ReactorCommands"),

					capability:Capability::new("file.copy"),

					fallback:Fallback::Legacy,
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::File_Delete,

					channel:Common::IPC::Channel::Enum::FileDelete,

					args:&[
						ArgSpec::Struct {
							name:"file path",

							source:ArgSource::Enum::Positional(0),

							kind:ArgKind::Enum::Path,

							required:true,
						},
						ArgSpec::Struct {
							name:"recursive",

							source:ArgSource::Enum::Field {
								index:1,

								key:"recursive",
							},

							kind:ArgKind::Enum::Bool,

							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Common::IPC::Channel::Enum::FileDelete
						.Priority()
						.into(),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileDeleteNative::Fn",

					feature_gate:Some("ReactorCommands"),

					capability:Capability::new("file.delete"),

					fallback:Fallback::Legacy,
				},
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
					wire:Store::Foundation::Vocabulary::IPC::File_Mkdir,

					channel:Common::IPC::Channel::Enum::FileMkdir,

					args:&[ArgSpec::Struct {
						name:"directory path",

						source:ArgSource::Enum::Positional(0),

						kind:ArgKind::Enum::Path,

						required:true,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Common::IPC::Channel::Enum::FileMkdir
						.Priority()
						.into(),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileMkdirNative::Fn",

					feature_gate:Some("ReactorCommands"),

					capability:Capability::new("file.mkdir"),

					fallback:Fallback::Legacy,
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::File_Move,

					channel:Common::IPC::Channel::Enum::FileMove,

					args:&[
						ArgSpec::Struct {
							name:"source path",

							source:ArgSource::Enum::Positional(0),

							kind:ArgKind::Enum::Path,

							required:true,
						},
						ArgSpec::Struct {
							name:"target path",

							source:ArgSource::Enum::Positional(1),

							kind:ArgKind::Enum::Path,

							required:true,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Common::IPC::Channel::Enum::FileMove.Priority().into(),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileRenameNative::Fn",

					feature_gate:Some("ReactorCommands"),

					capability:Capability::new("file.move"),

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
					wire:Store::Foundation::Vocabulary::IPC::File_Rename,

					channel:Common::IPC::Channel::Enum::FileRename,

					args:&[
						ArgSpec::Struct {
							name:"source path",

							source:ArgSource::Enum::Positional(0),

							kind:ArgKind::Enum::Path,

							required:true,
						},
						ArgSpec::Struct {
							name:"target path",

							source:ArgSource::Enum::Positional(1),

							kind:ArgKind::Enum::Path,

							required:true,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Common::IPC::Channel::Enum::FileRename
						.Priority()
						.into(),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileRenameNative::Fn",

					feature_gate:Some("ReactorCommands"),

					capability:Capability::new("file.rename"),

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
