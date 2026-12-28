//! # LibraryMountain::IPC::ReactorCommands::Descriptor::Rows: authored file command rows
//!
//! ## Contract
//!
//! - `ROWS` MUST hold one `Row::Struct` per descriptor-backed file command in
//!   strict ascending wire order (the order of `Channel::AsStr()`), so
//!   `Expand::All` emits the table `Find::Fn` binary-searches.
//! - A row authors only the irreducible per-command policy: the Common channel
//!   variant, declared argument specs, result layout, handler target and
//!   capability id. `wire`, `lane`, `result`, `feature_gate`, `fallback` and
//!   `cancel` are derived from `Common::IPC::Channel` by `Expand::Row_Of`.
//! - `MUST NOT` be reordered or edited to add a derived column; add the policy
//!   to `Row::Struct`/`Expand` instead.
//!
//! ## Limits
//!
//! - Order, wire uniqueness, non-empty metadata, argument-shape invariants and
//!   the capability naming policy are const-evaluated by `Expand::Valid`; the
//!   runtime behavior of the named handlers is not proven here.

use super::{ArgKind, ArgSource, ArgSpec, Row};

/// The authored rows, in strict ascending wire order.
pub const ROWS:&[Row::Struct] = &[
	Row::Struct {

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

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileCloneNative::Fn",

		capability:"file.clone",
	},

	Row::Struct {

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

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileCloneNative::Fn",

		capability:"file.copy",
	},

	Row::Struct {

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

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileDeleteNative::Fn",

		capability:"file.delete",
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::FileExists,

		args:&[ArgSpec::Struct {
			name:"file path",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::Path,

			required:true,
		}],

		result_layout:"boolean",

		target:"IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileExistsNative::Fn",

		capability:"file.exists",
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::FileMkdir,

		args:&[ArgSpec::Struct {
			name:"directory path",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::Path,

			required:true,
		}],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileMkdirNative::Fn",

		capability:"file.mkdir",
	},

	Row::Struct {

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

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileRenameNative::Fn",

		capability:"file.move",
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::FileReadFile,

		args:&[ArgSpec::Struct {
			name:"file path",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::Path,

			required:true,
		}],

		result_layout:"{ \"buffer\": base64 string }",

		target:"IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileReadNative::Fn",

		capability:"file.read",
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::FileReaddir,

		args:&[ArgSpec::Struct {
			name:"directory path",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::Path,

			required:true,
		}],

		result_layout:"[[name: string, fileType: 1|2|64]]",

		target:"IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileReaddirNative::Fn",

		capability:"file.readdir",
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::FileRealpath,

		args:&[ArgSpec::Struct {
			name:"path",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::Path,

			required:true,
		}],

		result_layout:"{ \"$mid\": 1, \"scheme\": \"file\", \"authority\": string, \"path\": string, \"query\": \"\", \"fragment\": \"\" }",

		target:"IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileRealpath::Fn",

		capability:"file.realpath",
	},

	Row::Struct {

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

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileRenameNative::Fn",

		capability:"file.rename",
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::FileStat,

		args:&[ArgSpec::Struct {
			name:"file path",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::Path,

			required:true,
		}],

		result_layout:"{ \"ctime\": number, \"mtime\": number, \"size\": number, \"type\": 1|2 }",

		target:"IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileStatNative::Fn",

		capability:"file.stat",
	},

	Row::Struct {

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

		result_layout:"{ \"ctime\": number, \"mtime\": number, \"size\": number, \"type\": 1|2 }",

		target:"IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileWriteNative::Fn",

		capability:"file.write",
	},
];
