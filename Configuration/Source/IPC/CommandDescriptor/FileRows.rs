//! # LibraryMountain::IPC::CommandDescriptor::FileRows: generated file command rows
//!
//! ## Contract
//!
//! - `ROWS` is the generated whole projection of the twelve `file:*` `Common::IPC::Descriptor` `CommandSpec` rows in
//!   strict ascending wire order (the order of `Channel::AsStr()`), so
//!   `All::File::Fn()` emits the table `Find::Fn` binary-searches.
//! - A generated row carries only the irreducible per-command policy: the
//!   Common channel variant, declared argument specs, result layout, handler
//!   target, capability id, runtime context and routing contract. `wire`,
//!   `lane`, `result`, `feature_gate`, `fallback` and `cancel` are derived from
//!   `Common::IPC::Channel` and the slice gate by `Expand::Row_Of`.
//! - `MUST NOT` be edited by hand; `Maintain Codegen Sync` projects these rows
//!   from `Common::IPC::Descriptor::Table` (emitter registration tracked by
//!   task-348). Seven Descriptor `ResultLayout` strings truncated at escaped
//!   quotes and the single flattened `Field` argument source are held at their
//!   authored values until the Descriptor table is repaired.
//!
//! ## Limits
//!
//! - Order, wire uniqueness, non-empty metadata, argument-shape invariants and
//!   the capability naming policy are const-evaluated by `Expand::Valid`; the
//!   runtime behavior of the named handlers is not proven here.

use Reactor::Routing::Contract::Contract;

use super::{ArgKind, ArgSource, ArgSpec, Context, Row};

/// The generated rows, in strict ascending wire order.
pub const ROWS: &[Row::CommandDescriptorRow] = &[
	// Generated from Common::IPC::Descriptor::Table by Maintain Codegen Sync; do not edit rows by hand.
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::FileCloneFile,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "source path",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::Path,

				required: true,
			},
			ArgSpec::ArgumentSpec {
				name: "target path",

				source: ArgSource::ArgumentSource::Positional(1),

				kind: ArgKind::ArgumentKind::Path,

				required: true,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileCloneNative::Fn",

		capability: "file.clone",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::FileCopy,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "source path",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::Path,

				required: true,
			},
			ArgSpec::ArgumentSpec {
				name: "target path",

				source: ArgSource::ArgumentSource::Positional(1),

				kind: ArgKind::ArgumentKind::Path,

				required: true,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileCloneNative::Fn",

		capability: "file.copy",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::FileDelete,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "file path",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::Path,

				required: true,
			},
			ArgSpec::ArgumentSpec {
				name: "recursive",

				source: ArgSource::ArgumentSource::Field { index: 1, key: "recursive" },

				kind: ArgKind::ArgumentKind::Bool,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileDeleteNative::Fn",

		capability: "file.delete",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::FileExists,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "file path",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::Path,

				required: true,
			},
		],

		result_layout: "boolean",

		target: "IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileExistsNative::Fn",

		capability: "file.exists",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::FileMkdir,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "directory path",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::Path,

				required: true,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileMkdirNative::Fn",

		capability: "file.mkdir",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::FileMove,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "source path",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::Path,

				required: true,
			},
			ArgSpec::ArgumentSpec {
				name: "target path",

				source: ArgSource::ArgumentSource::Positional(1),

				kind: ArgKind::ArgumentKind::Path,

				required: true,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileRenameNative::Fn",

		capability: "file.move",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::FileReadFile,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "file path",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::Path,

				required: true,
			},
		],

		result_layout: "{ \"buffer\": base64 string }",

		target: "IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileReadNative::Fn",

		capability: "file.read",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::FileReaddir,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "directory path",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::Path,

				required: true,
			},
		],

		result_layout: "[[name: string, fileType: 1|2|64]]",

		target: "IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileReaddirNative::Fn",

		capability: "file.readdir",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::FileRealpath,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "path",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::Path,

				required: true,
			},
		],

		result_layout: "{ \"$mid\": 1, \"scheme\": \"file\", \"authority\": string, \"path\": string, \"query\": \"\", \"fragment\": \"\" }",

		target: "IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileRealpath::Fn",

		capability: "file.realpath",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::FileRename,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "source path",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::Path,

				required: true,
			},
			ArgSpec::ArgumentSpec {
				name: "target path",

				source: ArgSource::ArgumentSource::Positional(1),

				kind: ArgKind::ArgumentKind::Path,

				required: true,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileRenameNative::Fn",

		capability: "file.rename",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::FileStat,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "file path",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::Path,

				required: true,
			},
		],

		result_layout: "{ \"ctime\": number, \"mtime\": number, \"size\": number, \"type\": 1|2 }",

		target: "IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileStatNative::Fn",

		capability: "file.stat",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::FileWriteFile,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "file path",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::Path,

				required: true,
			},
			ArgSpec::ArgumentSpec {
				name: "file content",

				source: ArgSource::ArgumentSource::Positional(1),

				kind: ArgKind::ArgumentKind::Content,

				required: true,
			},
		],

		result_layout: "{ \"ctime\": number, \"mtime\": number, \"size\": number, \"type\": 1|2 }",

		target: "IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileWriteNative::Fn",

		capability: "file.write",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::Request(),
	},
];