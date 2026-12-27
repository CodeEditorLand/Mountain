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
//! - A `static` slice evaluated at compile time; no runtime initialization or
//!   allocation.
//! - Rows MUST stay sorted by `wire`; `DescriptorsMatchChannels` asserts strict
//!   ascending order and a duplicate wire would break lookup.
//! - The managed binary wires `file:readBinary` and `file:writeBinary` are not
//!   listed because their handlers need `RunTime.Environment`'s `Reader` /
//!   `Writer`; `file:renameFileAtomic` has no vocabulary constant here.

/// The twelve descriptor-backed file command rows, sorted by wire.
const ROWS:&[CommandDescriptor::Struct] = &[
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

		lane:Lane::Enum::From_Priority(
			Common::IPC::Channel::Enum::FileCloneFile,
		),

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

		lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::FileCopy),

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

				source:ArgSource::Enum::Field { index:1, key:"recursive" },

				kind:ArgKind::Enum::Bool,

				required:false,
			},
		],

		result:ResultKind::Enum::Json,

		result_layout:"null",

		lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::FileDelete),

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

		lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::FileExists),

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

		lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::FileMkdir),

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

		lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::FileMove),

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

		lane:Lane::Enum::From_Priority(
			Common::IPC::Channel::Enum::FileReadFile,
		),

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

		lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::FileReaddir),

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

		lane:Lane::Enum::From_Priority(
			Common::IPC::Channel::Enum::FileRealpath,
		),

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

		lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::FileRename),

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

		lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::FileStat),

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

		lane:Lane::Enum::From_Priority(
			Common::IPC::Channel::Enum::FileWriteFile,
		),

		cancel:CancelPolicy::Enum::None,

		target:"IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileWriteNative::Fn",

		feature_gate:Some("ReactorCommands"),

		capability:Capability::new("file.write"),

		fallback:Fallback::Legacy,
	},
];

/// Whether `Left` is byte-wise less than `Right`, the same order as
/// `str::cmp` for UTF-8 text.
const fn Bytes_Less(Left:&str, Right:&str) -> bool {
	let Left = Left.as_bytes();

	let Right = Right.as_bytes();

	let Shared = match Left.len() < Right.len() {
		true => Left.len(),

		false => Right.len(),
	};

	let mut Index = 0;

	while Index < Shared {
		if Left[Index] != Right[Index] {
			return Left[Index] < Right[Index];
		}

		Index += 1;
	}

	Left.len() < Right.len()
}

/// Whether `Left` and `Right` are byte-identical.
const fn Bytes_Equal(Left:&str, Right:&str) -> bool {
	let Left = Left.as_bytes();

	let Right = Right.as_bytes();

	if Left.len() != Right.len() {
		return false;
	}

	let mut Index = 0;

	while Index < Left.len() {
		if Left[Index] != Right[Index] {
			return false;
		}

		Index += 1;
	}

	true
}

/// Whether both lanes are the same variant.
const fn Same_Lane(Left:Lane::Enum, Right:Lane::Enum) -> bool {
	matches!(
		(Left, Right),
		(Lane::Enum::High, Lane::Enum::High)
			| (Lane::Enum::Normal, Lane::Enum::Normal)
			| (Lane::Enum::Low, Lane::Enum::Low)
	)
}

/// Compile-time invariants of the static descriptor table.
///
/// - `wire` equals the `Common::IPC::Channel` wire of the row's `channel`
///   variant, so a descriptor cannot name a different wire than the channel it
///   is derived from.
/// - `lane` equals `Lane::From_Priority(channel.Priority())`, so a row cannot
///   hard-code a lane that drifts from the Echo scheduler priority.
/// - Rows are in strict ascending `wire` order, so `Find::Fn`'s binary search
///   is sound (strict order also rules out duplicate wires).
const fn Valid(Descriptors:&[CommandDescriptor::Struct]) -> bool {
	let mut Index = 0;

	while Index < Descriptors.len() {
		let Row = &Descriptors[Index];

		if !Bytes_Equal(Row.wire, Row.channel.AsStr()) {
			return false;
		}

		if !Same_Lane(
			Row.lane,
			Lane::Enum::From_Priority(Row.channel.Priority()),
		) {
			return false;
		}

		if Index > 0 && !Bytes_Less(Descriptors[Index - 1].wire, Row.wire) {
			return false;
		}

		Index += 1;
	}

	true
}

/// The table invariants are checked by const evaluation: a mis-sorted row, a
/// wire/channel mismatch or a hard-coded lane is a compile error, not a test
/// failure.
const _:() = assert!(Valid(ROWS));

/// The static descriptor slice returned by `Fn()`.
pub static DESCRIPTORS:&[CommandDescriptor::Struct] = ROWS;

/// The descriptor table, sorted by wire.
pub fn Fn() -> &'static [CommandDescriptor::Struct] { DESCRIPTORS }

use Reactor::Capability::{Capability, Fallback};

use super::{
	ArgKind,
	ArgSource,
	ArgSpec,
	CancelPolicy,
	CommandDescriptor,
	Lane,
	ResultKind,
};
