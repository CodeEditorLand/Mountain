//! # LibraryMountain::IPC::CommandDescriptor::DomainRows: generated non-file command rows
//!
//! ## Contract
//!
//! - `ROWS` is the generated whole projection of the non-file `Common::IPC::Descriptor` `CommandSpec` rows in
//!   strict ascending wire order (the order of `Channel::AsStr()`), so
//!   `All::Domain::Fn()` emits the table `Find::Fn` binary-searches.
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
		channel: Common::IPC::Channel::Enum::CommandsExecute,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "command_id",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::String,

				required: true,
			},
		],

		result_layout: "command result JSON (the executed command's return value)",

		target: "IPC::WindServiceHandlers::Dispatch::Commands::Execute::Fn",

		capability: "commands.execute",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::CommandsExecuteCommand,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "command_id",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::String,

				required: true,
			},
		],

		result_layout: "command result JSON (the executed command's return value)",

		target: "IPC::WindServiceHandlers::Dispatch::Commands::Execute::Fn",

		capability: "commands.executeCommand",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::CommandsGetAll,

		args: &[],

		result_layout: "string[] of registered command identifiers",

		target: "IPC::WindServiceHandlers::Dispatch::Commands::GetAll::Fn",

		capability: "commands.getAll",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::CommandsGetCommands,

		args: &[],

		result_layout: "string[] of registered command identifiers",

		target: "IPC::WindServiceHandlers::Dispatch::Commands::GetAll::Fn",

		capability: "commands.getCommands",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::ConfigurationGet,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "configuration key",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "JSON configuration value (whole configuration when key is absent/null)",

		target: "IPC::WindServiceHandlers::Editor::Configuration::Get::Fn",

		capability: "configuration.get",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::ConfigurationGetValue,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "configuration key",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "JSON configuration value (whole configuration when key is absent/null)",

		target: "IPC::WindServiceHandlers::Editor::Configuration::Get::Fn",

		capability: "configuration.getValue",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::ConfigurationInspect,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "configuration key",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
			ArgSpec::ArgumentSpec {
				name: "overrides",

				source: ArgSource::ArgumentSource::Positional(1),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "{ value, defaultValue, userValue, workspaceValue, workspaceFolderValue, memoryValue }",

		target: "IPC::WindServiceHandlers::Editor::Configuration::Router::route::Fn",

		capability: "configuration.inspect",

		context: Context::CommandDescriptorContext::RuntimeAndHandle,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::ConfigurationLookup,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "configuration key",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "JSON configuration value (whole configuration when key is absent/null)",

		target: "IPC::WindServiceHandlers::Editor::Configuration::Get::Fn",

		capability: "configuration.lookup",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::ConfigurationOnDidChange,

		args: &[],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Editor::Configuration::Router::route::Fn",

		capability: "configuration.onDidChange",

		context: Context::CommandDescriptorContext::Detached,

		contract: Contract::Event(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::ConfigurationUpdate,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "configuration key",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::String,

				required: true,
			},
			ArgSpec::ArgumentSpec {
				name: "configuration value",

				source: ArgSource::ArgumentSource::Positional(1),

				kind: ArgKind::ArgumentKind::JSON,

				required: true,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Editor::Configuration::Update::Fn",

		capability: "configuration.update",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::ConfigurationUpdateValue,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "configuration key",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::String,

				required: true,
			},
			ArgSpec::ArgumentSpec {
				name: "configuration value",

				source: ArgSource::ArgumentSource::Positional(1),

				kind: ArgKind::ArgumentKind::JSON,

				required: true,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Editor::Configuration::Update::Fn",

		capability: "configuration.updateValue",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::DebugAddBreakpoints,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "breakpoints",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "null (or the empty-list acknowledgement when no breakpoint is given)",

		target: "IPC::WindServiceHandlers::SourceControl::Debug::route::Fn",

		capability: "debug.addBreakpoints",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::DebugAsDebugSourceURI,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "source",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
			ArgSpec::ArgumentSpec {
				name: "session",

				source: ArgSource::ArgumentSource::Positional(1),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "string file: URI, debug:sourceReference URI or null",

		target: "IPC::WindServiceHandlers::SourceControl::Debug::route::Fn",

		capability: "debug.asDebugSourceUri",

		context: Context::CommandDescriptorContext::Detached,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::DebugGetBreakpoints,

		args: &[],

		result_layout: "JSON array of stored breakpoints",

		target: "IPC::WindServiceHandlers::SourceControl::Debug::route::Fn",

		capability: "debug.getBreakpoints",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::DebugRemoveBreakpoints,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "breakpoints",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "null (or the empty-list acknowledgement when no breakpoint is given)",

		target: "IPC::WindServiceHandlers::SourceControl::Debug::route::Fn",

		capability: "debug.removeBreakpoints",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::DecorationsClear,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "uri",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::String,

				required: true,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Editor::UI::Decorations::DecorationsClear::Fn",

		capability: "decorations.clear",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::DecorationsGetMany,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "uris",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "object mapping cached decoration URI to its decoration JSON",

		target: "IPC::WindServiceHandlers::Editor::UI::Decorations::DecorationsGetMany::Fn",

		capability: "decorations.getMany",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::DecorationsSet,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "uri",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::String,

				required: true,
			},
			ArgSpec::ArgumentSpec {
				name: "decoration",

				source: ArgSource::ArgumentSource::Positional(1),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Editor::UI::Decorations::DecorationsSet::Fn",

		capability: "decorations.set",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::EnvironmentGet,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "environment key",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::String,

				required: true,
			},
		],

		result_layout: "string",

		target: "IPC::WindServiceHandlers::Editor::Configuration::EnvironmentGet::Fn",

		capability: "environment.get",

		context: Context::CommandDescriptorContext::Detached,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::GitCancel,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "operationId",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::SourceControl::Git::Router::route",

		capability: "git.cancel",

		context: Context::CommandDescriptorContext::RuntimeAndHandle,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::GitCheckout,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "operationId",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
			ArgSpec::ArgumentSpec {
				name: "repoPath",

				source: ArgSource::ArgumentSource::Positional(1),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
			ArgSpec::ArgumentSpec {
				name: "treeish",

				source: ArgSource::ArgumentSource::Positional(2),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
			ArgSpec::ArgumentSpec {
				name: "detached",

				source: ArgSource::ArgumentSource::Positional(3),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::SourceControl::Git::Router::route",

		capability: "git.checkout",

		context: Context::CommandDescriptorContext::RuntimeAndHandle,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::GitClone,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "operationId",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
			ArgSpec::ArgumentSpec {
				name: "cloneURL",

				source: ArgSource::ArgumentSource::Positional(1),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
			ArgSpec::ArgumentSpec {
				name: "targetPath",

				source: ArgSource::ArgumentSource::Positional(2),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
			ArgSpec::ArgumentSpec {
				name: "branch",

				source: ArgSource::ArgumentSource::Positional(3),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::SourceControl::Git::Router::route",

		capability: "git.clone",

		context: Context::CommandDescriptorContext::RuntimeAndHandle,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::GitExec,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "request or argv",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
			ArgSpec::ArgumentSpec {
				name: "cwd",

				source: ArgSource::ArgumentSource::Positional(1),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "{ exitCode, stdout, stderr }",

		target: "IPC::WindServiceHandlers::SourceControl::Git::Router::route",

		capability: "git.exec",

		context: Context::CommandDescriptorContext::RuntimeAndHandle,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::GitFetch,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "operationId",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
			ArgSpec::ArgumentSpec {
				name: "repoPath",

				source: ArgSource::ArgumentSource::Positional(1),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::SourceControl::Git::Router::route",

		capability: "git.fetch",

		context: Context::CommandDescriptorContext::RuntimeAndHandle,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::GitIsAvailable,

		args: &[],

		result_layout: "boolean",

		target: "IPC::WindServiceHandlers::SourceControl::Git::Router::route",

		capability: "git.isAvailable",

		context: Context::CommandDescriptorContext::RuntimeAndHandle,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::GitPull,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "operationId",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
			ArgSpec::ArgumentSpec {
				name: "repoPath",

				source: ArgSource::ArgumentSource::Positional(1),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "boolean (whether HEAD changed)",

		target: "IPC::WindServiceHandlers::SourceControl::Git::Router::route",

		capability: "git.pull",

		context: Context::CommandDescriptorContext::RuntimeAndHandle,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::GitPush,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "operationId",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
			ArgSpec::ArgumentSpec {
				name: "repoPath",

				source: ArgSource::ArgumentSource::Positional(1),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
			ArgSpec::ArgumentSpec {
				name: "arguments",

				source: ArgSource::ArgumentSource::Positional(2),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "true",

		target: "IPC::WindServiceHandlers::SourceControl::Git::Router::route",

		capability: "git.push",

		context: Context::CommandDescriptorContext::RuntimeAndHandle,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::GitRevListCount,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "repoPath",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
			ArgSpec::ArgumentSpec {
				name: "fromRef",

				source: ArgSource::ArgumentSource::Positional(1),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
			ArgSpec::ArgumentSpec {
				name: "toRef",

				source: ArgSource::ArgumentSource::Positional(2),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "number (commit count)",

		target: "IPC::WindServiceHandlers::SourceControl::Git::Router::route",

		capability: "git.revListCount",

		context: Context::CommandDescriptorContext::RuntimeAndHandle,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::GitRevParse,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "repoPath",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
			ArgSpec::ArgumentSpec {
				name: "reference",

				source: ArgSource::ArgumentSource::Positional(1),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "string (resolved commit hash)",

		target: "IPC::WindServiceHandlers::SourceControl::Git::Router::route",

		capability: "git.revParse",

		context: Context::CommandDescriptorContext::RuntimeAndHandle,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::KeybindingAdd,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "commandID",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::String,

				required: true,
			},
			ArgSpec::ArgumentSpec {
				name: "keybinding",

				source: ArgSource::ArgumentSource::Positional(1),

				kind: ArgKind::ArgumentKind::String,

				required: true,
			},
			ArgSpec::ArgumentSpec {
				name: "when",

				source: ArgSource::ArgumentSource::Positional(2),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Editor::UI::Keybinding::KeybindingAdd::Fn",

		capability: "keybinding.add",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::KeybindingEvaluateWhen,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "when clause",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
			ArgSpec::ArgumentSpec {
				name: "context",

				source: ArgSource::ArgumentSource::Positional(1),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "boolean",

		target: "IPC::WindServiceHandlers::Editor::UI::Keybinding::KeybindingEvaluateWhen::Fn",

		capability: "keybinding.evaluateWhen",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::KeybindingGetAll,

		args: &[],

		result_layout: "array of dynamic keybinding entries [{ CommandID, Keybinding, When, Source? }]",

		target: "IPC::WindServiceHandlers::Editor::UI::Keybinding::KeybindingGetAll::Fn",

		capability: "keybinding.getAll",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::KeybindingLookup,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "commandID",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::String,

				required: true,
			},
		],

		result_layout: "string (stored key expression) or null",

		target: "IPC::WindServiceHandlers::Editor::UI::Keybinding::KeybindingLookup::Fn",

		capability: "keybinding.lookup",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::KeybindingRemove,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "commandID",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::String,

				required: true,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Editor::UI::Keybinding::KeybindingRemove::Fn",

		capability: "keybinding.remove",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::KeybindingResolve,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "key expression",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::String,

				required: true,
			},
			ArgSpec::ArgumentSpec {
				name: "context",

				source: ArgSource::ArgumentSource::Positional(1),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "winning keybinding rule JSON or null",

		target: "IPC::WindServiceHandlers::Editor::UI::Keybinding::KeybindingResolve::Fn::Fn",

		capability: "keybinding.resolve",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYAcceptDetachInstanceReply,

		args: &[],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Acknowledge::Fn",

		capability: "localPty.acceptDetachInstanceReply",

		context: Context::CommandDescriptorContext::Detached,

		contract: Contract::Notification(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYAcknowledgeDataEvent,

		args: &[],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability: "localPty.acknowledgeDataEvent",

		context: Context::CommandDescriptorContext::Detached,

		contract: Contract::Notification(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYAttachToProcess,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "terminal id or options",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "{ id, pid } or null",

		target: "IPC::WindServiceHandlers::Native::Terminal::LocalPTY::AttachToProcess::Fn",

		capability: "localPty.attachToProcess",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYClearBuffer,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "terminal_id",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Clear_Buffer::Fn",

		capability: "localPty.clearBuffer",

		context: Context::CommandDescriptorContext::Detached,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYCreateProcess,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "create options or positional arguments",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "number (bare positive terminal id)",

		target: "IPC::WindServiceHandlers::Native::Terminal::LocalPTY::LocalPTYCreateProcess::Fn",

		capability: "localPty.createProcess",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYDetachFromProcess,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "terminal id or options",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Native::Terminal::LocalPTY::DetachFromProcess::Fn",

		capability: "localPty.detachFromProcess",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::Notification(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYDispose,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "terminal_id",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::Number,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Native::Terminal::Session::TerminalDispose::Fn",

		capability: "localPty.dispose",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYFreePortKillProcess,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "port",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability: "localPty.freePortKillProcess",

		context: Context::CommandDescriptorContext::RuntimeAndHandle,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYGetBackendOS,

		args: &[],

		result_layout: "number: 1 = macOS, 2 = Linux, 3 = Windows",

		target: "IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability: "localPty.getBackendOS",

		context: Context::CommandDescriptorContext::Detached,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYGetCWD,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "terminal_id",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "string current working directory (live lsof on Unix, recorded cwd fallback) or null",

		target: "IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Get_CWD::Fn",

		capability: "localPty.getCwd",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYGetDefaultSystemShell,

		args: &[],

		result_layout: "string (default shell path)",

		target: "IPC::WindServiceHandlers::Native::Terminal::LocalPTY::LocalPTYGetDefaultShell::Fn",

		capability: "localPty.getDefaultSystemShell",

		context: Context::CommandDescriptorContext::Detached,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYGetEnvironment,

		args: &[],

		result_layout: "object mapping environment variable names to values",

		target: "IPC::WindServiceHandlers::Native::Terminal::LocalPTY::LocalPTYGetEnvironment::Fn",

		capability: "localPty.getEnvironment",

		context: Context::CommandDescriptorContext::Detached,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYGetInitialCWD,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "terminal_id",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "string recorded working directory or null",

		target: "IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Get_Initial_CWD::Fn",

		capability: "localPty.getInitialCwd",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYGetLatency,

		args: &[],

		result_layout: "array (always [])",

		target: "IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability: "localPty.getLatency",

		context: Context::CommandDescriptorContext::Detached,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYGetPerformanceMarks,

		args: &[],

		result_layout: "array (always [])",

		target: "IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability: "localPty.getPerformanceMarks",

		context: Context::CommandDescriptorContext::Detached,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYGetProfiles,

		args: &[],

		result_layout: "array of ITerminalProfile { profileName, path, args, env, icon, isDefault }",

		target: "IPC::WindServiceHandlers::Native::Terminal::LocalPTY::LocalPTYGetProfiles::Fn",

		capability: "localPty.getProfiles",

		context: Context::CommandDescriptorContext::Detached,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYGetRevivedPTYNewID,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "workspace id",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
			ArgSpec::ArgumentSpec {
				name: "old terminal id",

				source: ArgSource::ArgumentSource::Positional(1),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "number (new terminal id)",

		target: "IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability: "localPty.getRevivedPtyNewId",

		context: Context::CommandDescriptorContext::RuntimeAndHandle,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYGetTerminalLayoutInfo,

		args: &[],

		result_layout: "stored terminal layout JSON, or null when absent/unreadable",

		target: "IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability: "localPty.getTerminalLayoutInfo",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYGetWSLPath,

		args: &[],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Acknowledge::Fn",

		capability: "localPty.getWslPath",

		context: Context::CommandDescriptorContext::Detached,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYInput,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "terminal_id",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::Number,

				required: false,
			},
			ArgSpec::ArgumentSpec {
				name: "text",

				source: ArgSource::ArgumentSource::Positional(1),

				kind: ArgKind::ArgumentKind::String,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Native::Terminal::Session::TerminalSendText::Fn",

		capability: "localPty.input",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYInstallAutoReply,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "auto-reply rule or match",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
			ArgSpec::ArgumentSpec {
				name: "reply",

				source: ArgSource::ArgumentSource::Positional(1),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
			ArgSpec::ArgumentSpec {
				name: "useCustomAnswer",

				source: ArgSource::ArgumentSource::Positional(2),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability: "localPty.installAutoReply",

		context: Context::CommandDescriptorContext::RuntimeAndHandle,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYListProcesses,

		args: &[],

		result_layout: "array of IProcessDetails",

		target: "IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability: "localPty.listProcesses",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYOrphanQuestionReply,

		args: &[],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability: "localPty.orphanQuestionReply",

		context: Context::CommandDescriptorContext::Detached,

		contract: Contract::Notification(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYProcessBinary,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "terminal_id",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::Number,

				required: false,
			},
			ArgSpec::ArgumentSpec {
				name: "text",

				source: ArgSource::ArgumentSource::Positional(1),

				kind: ArgKind::ArgumentKind::String,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Native::Terminal::Session::TerminalSendText::Fn",

		capability: "localPty.processBinary",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYReduceConnectionGraceTime,

		args: &[],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability: "localPty.reduceConnectionGraceTime",

		context: Context::CommandDescriptorContext::Detached,

		contract: Contract::Notification(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYRefreshProperty,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "terminal_id",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
			ArgSpec::ArgumentSpec {
				name: "property_id",

				source: ArgSource::ArgumentSource::Positional(1),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "string cwd (property 0), number pid (property 1) or null",

		target: "IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability: "localPty.refreshProperty",

		context: Context::CommandDescriptorContext::RuntimeAndHandle,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYRequestDetachInstance,

		args: &[],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Acknowledge::Fn",

		capability: "localPty.requestDetachInstance",

		context: Context::CommandDescriptorContext::Detached,

		contract: Contract::Notification(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYResize,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "terminal id or options",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
			ArgSpec::ArgumentSpec {
				name: "columns",

				source: ArgSource::ArgumentSource::Positional(1),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
			ArgSpec::ArgumentSpec {
				name: "rows",

				source: ArgSource::ArgumentSource::Positional(2),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Native::Terminal::LocalPTY::LocalPTYResize::Fn",

		capability: "localPty.resize",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYReviveTerminalProcesses,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "states",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
			ArgSpec::ArgumentSpec {
				name: "dateTimeFormatLocale",

				source: ArgSource::ArgumentSource::Positional(1),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability: "localPty.reviveTerminalProcesses",

		context: Context::CommandDescriptorContext::RuntimeAndHandle,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYSendSignal,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "terminal_id",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
			ArgSpec::ArgumentSpec {
				name: "signal",

				source: ArgSource::ArgumentSource::Positional(1),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Send_Signal::Fn",

		capability: "localPty.sendSignal",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYSerializeTerminalState,

		args: &[],

		result_layout: "array of ISerializedTerminalState",

		target: "IPC::WindServiceHandlers::Native::Terminal::Session::SerializeTerminalState::Fn",

		capability: "localPty.serializeTerminalState",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYSetActive,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "terminal_id",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability: "localPty.setActive",

		context: Context::CommandDescriptorContext::RuntimeAndHandle,

		contract: Contract::Notification(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYSetCWD,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "terminal_id",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
			ArgSpec::ArgumentSpec {
				name: "cwd",

				source: ArgSource::ArgumentSource::Positional(1),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability: "localPty.setCwd",

		context: Context::CommandDescriptorContext::RuntimeAndHandle,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYSetInteracted,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "payload",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability: "localPty.setInteracted",

		context: Context::CommandDescriptorContext::RuntimeAndHandle,

		contract: Contract::Notification(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYSetNextCommandID,

		args: &[],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Acknowledge::Fn",

		capability: "localPty.setNextCommandId",

		context: Context::CommandDescriptorContext::Detached,

		contract: Contract::Notification(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYSetParentWindow,

		args: &[],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Acknowledge::Fn",

		capability: "localPty.setParentWindow",

		context: Context::CommandDescriptorContext::Detached,

		contract: Contract::Notification(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYSetShellIntegrationActive,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "terminal_id",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability: "localPty.setShellIntegrationActive",

		context: Context::CommandDescriptorContext::RuntimeAndHandle,

		contract: Contract::Notification(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYSetTerminalLayoutInfo,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "layout payload",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability: "localPty.setTerminalLayoutInfo",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYSetUnicodeVersion,

		args: &[],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Acknowledge::Fn",

		capability: "localPty.setUnicodeVersion",

		context: Context::CommandDescriptorContext::Detached,

		contract: Contract::Notification(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYShellExecutionEnd,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "payload",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability: "localPty.shellExecutionEnd",

		context: Context::CommandDescriptorContext::RuntimeAndHandle,

		contract: Contract::Notification(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYShellExecutionStart,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "payload",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability: "localPty.shellExecutionStart",

		context: Context::CommandDescriptorContext::RuntimeAndHandle,

		contract: Contract::Notification(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYShutdown,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "terminal_id",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::Number,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Native::Terminal::Session::TerminalDispose::Fn",

		capability: "localPty.shutdown",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYShutdownAll,

		args: &[],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Shutdown_All::Fn",

		capability: "localPty.shutdownAll",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYSpawn,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "options",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "provider terminal response JSON { id, name, pid }",

		target: "IPC::WindServiceHandlers::Native::Terminal::Session::TerminalCreate::Fn",

		capability: "localPty.spawn",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYStart,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "terminal_id",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability: "localPty.start",

		context: Context::CommandDescriptorContext::RuntimeAndHandle,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYUninstallAllAutoReplies,

		args: &[],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability: "localPty.uninstallAllAutoReplies",

		context: Context::CommandDescriptorContext::RuntimeAndHandle,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYUpdateIcon,

		args: &[],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability: "localPty.updateIcon",

		context: Context::CommandDescriptorContext::Detached,

		contract: Contract::Notification(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYUpdateProperty,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "terminal_id",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
			ArgSpec::ArgumentSpec {
				name: "property_id",

				source: ArgSource::ArgumentSource::Positional(1),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
			ArgSpec::ArgumentSpec {
				name: "value",

				source: ArgSource::ArgumentSource::Positional(2),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability: "localPty.updateProperty",

		context: Context::CommandDescriptorContext::RuntimeAndHandle,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYUpdateTitle,

		args: &[],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability: "localPty.updateTitle",

		context: Context::CommandDescriptorContext::Detached,

		contract: Contract::Notification(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::LocalPTYWrite,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "terminal_id",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::Number,

				required: false,
			},
			ArgSpec::ArgumentSpec {
				name: "text",

				source: ArgSource::ArgumentSource::Positional(1),

				kind: ArgKind::ArgumentKind::String,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Native::Terminal::Session::TerminalSendText::Fn",

		capability: "localPty.write",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::NotificationEndProgress,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "id",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::String,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Editor::UI::Notification::NotificationEndProgress::Fn",

		capability: "notification.endProgress",

		context: Context::CommandDescriptorContext::ApplicationHandle,

		contract: Contract::Notification(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::NotificationShow,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "message",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::String,

				required: false,
			},
			ArgSpec::ArgumentSpec {
				name: "severity",

				source: ArgSource::ArgumentSource::Positional(1),

				kind: ArgKind::ArgumentKind::String,

				required: false,
			},
			ArgSpec::ArgumentSpec {
				name: "actions",

				source: ArgSource::ArgumentSource::Positional(2),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "minted notification id string",

		target: "IPC::WindServiceHandlers::Editor::UI::Notification::NotificationShow::Fn",

		capability: "notification.show",

		context: Context::CommandDescriptorContext::ApplicationHandle,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::NotificationShowProgress,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "title",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::String,

				required: false,
			},
			ArgSpec::ArgumentSpec {
				name: "cancellable",

				source: ArgSource::ArgumentSource::Positional(1),

				kind: ArgKind::ArgumentKind::Bool,

				required: false,
			},
		],

		result_layout: "minted progress id string",

		target: "IPC::WindServiceHandlers::Editor::UI::Notification::NotificationShowProgress::Fn",

		capability: "notification.showProgress",

		context: Context::CommandDescriptorContext::ApplicationHandle,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::NotificationUpdateProgress,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "id",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::String,

				required: false,
			},
			ArgSpec::ArgumentSpec {
				name: "increment",

				source: ArgSource::ArgumentSource::Positional(1),

				kind: ArgKind::ArgumentKind::Number,

				required: false,
			},
			ArgSpec::ArgumentSpec {
				name: "message",

				source: ArgSource::ArgumentSource::Positional(2),

				kind: ArgKind::ArgumentKind::String,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Editor::UI::Notification::NotificationUpdateProgress::Fn",

		capability: "notification.updateProgress",

		context: Context::CommandDescriptorContext::ApplicationHandle,

		contract: Contract::Notification(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::OutputAppendLine,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "channel",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::String,

				required: false,
			},
			ArgSpec::ArgumentSpec {
				name: "text",

				source: ArgSource::ArgumentSource::Positional(1),

				kind: ArgKind::ArgumentKind::String,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Editor::Output::OutputAppendLine::Fn",

		capability: "output.appendLine",

		context: Context::CommandDescriptorContext::ApplicationHandle,

		contract: Contract::Notification(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::OutputClear,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "channel",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::String,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Editor::Output::OutputClear::Fn",

		capability: "output.clear",

		context: Context::CommandDescriptorContext::ApplicationHandle,

		contract: Contract::Notification(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::OutputCreate,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "channel",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::String,

				required: false,
			},
		],

		result_layout: "{ channelName: string }",

		target: "IPC::WindServiceHandlers::Editor::Output::OutputCreate::Fn",

		capability: "output.create",

		context: Context::CommandDescriptorContext::ApplicationHandle,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::OutputDispose,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "channel",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::String,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Editor::Output::OutputDispose::Fn",

		capability: "output.dispose",

		context: Context::CommandDescriptorContext::ApplicationHandle,

		contract: Contract::Notification(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::OutputReplace,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "channel",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::String,

				required: false,
			},
			ArgSpec::ArgumentSpec {
				name: "text",

				source: ArgSource::ArgumentSource::Positional(1),

				kind: ArgKind::ArgumentKind::String,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Editor::Output::OutputReplace::Fn",

		capability: "output.replace",

		context: Context::CommandDescriptorContext::ApplicationHandle,

		contract: Contract::Notification(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::OutputShow,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "channel",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::String,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Editor::Output::OutputShow::Fn",

		capability: "output.show",

		context: Context::CommandDescriptorContext::ApplicationHandle,

		contract: Contract::Notification(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::ProcessGetArch,

		args: &[],

		result_layout: "string: \"x64\" | \"arm64\" | \"ia32\"",

		target: "IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Fn::Fn",

		capability: "process.getArch",

		context: Context::CommandDescriptorContext::Detached,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::ProcessGetCPUInfo,

		args: &[],

		result_layout: "single-entry os.cpus() array [{ model, speed, times: { user, nice, sys, idle, irq } }]",

		target: "IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Fn::Fn",

		capability: "process.getCpuInfo",

		context: Context::CommandDescriptorContext::Detached,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::ProcessGetExecPath,

		args: &[],

		result_layout: "string (current executable path, empty when unavailable)",

		target: "IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Fn::Fn",

		capability: "process.getExecPath",

		context: Context::CommandDescriptorContext::Detached,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::ProcessGetMemoryInfo,

		args: &[],

		result_layout: "{ workingSetSize, peakWorkingSetSize, privateBytes, sharedBytes } in kilobytes",

		target: "IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Fn::Fn",

		capability: "process.getMemoryInfo",

		context: Context::CommandDescriptorContext::Detached,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::ProcessGetPID,

		args: &[],

		result_layout: "number (current process id)",

		target: "IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Fn::Fn",

		capability: "process.getPid",

		context: Context::CommandDescriptorContext::Detached,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::ProcessGetPlatform,

		args: &[],

		result_layout: "string: \"win32\" | \"darwin\" | \"linux\"",

		target: "IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Fn::Fn",

		capability: "process.getPlatform",

		context: Context::CommandDescriptorContext::Detached,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::ProgressBegin,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "location",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::String,

				required: false,
			},
			ArgSpec::ArgumentSpec {
				name: "title",

				source: ArgSource::ArgumentSource::Positional(1),

				kind: ArgKind::ArgumentKind::String,

				required: false,
			},
			ArgSpec::ArgumentSpec {
				name: "cancellable",

				source: ArgSource::ArgumentSource::Positional(2),

				kind: ArgKind::ArgumentKind::Bool,

				required: false,
			},
		],

		result_layout: "minted progress id string",

		target: "IPC::WindServiceHandlers::Editor::UI::Progress::ProgressBegin::Fn",

		capability: "progress.begin",

		context: Context::CommandDescriptorContext::ApplicationHandle,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::ProgressEnd,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "id",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::String,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Editor::UI::Progress::ProgressEnd::Fn",

		capability: "progress.end",

		context: Context::CommandDescriptorContext::ApplicationHandle,

		contract: Contract::Notification(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::SCMGetSourceControls,

		args: &[],

		result_layout: "JSON array of registered SCM providers",

		target: "IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Fn::Fn",

		capability: "scm.getSourceControls",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::SCMSetActiveProvider,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "handle",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::Number,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Fn::Fn",

		capability: "scm.setActiveProvider",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::SearchCancel,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "search id",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Editor::Search::SearchRouter::route",

		capability: "search.cancel",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::SearchClearCache,

		args: &[],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Editor::Search::SearchRouter::route",

		capability: "search.clearCache",

		context: Context::CommandDescriptorContext::Detached,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::SearchFileSearch,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "include pattern",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: true,
			},
		],

		result_layout: "string[] of matching URIs",

		target: "IPC::WindServiceHandlers::Editor::Search::FindFiles::Fn",

		capability: "search.fileSearch",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::SearchFindFiles,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "include pattern",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: true,
			},
		],

		result_layout: "string[] of matching URIs",

		target: "IPC::WindServiceHandlers::Editor::Search::FindFiles::Fn",

		capability: "search.findFiles",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::SearchFindInFiles,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "query or pattern",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: true,
			},
		],

		result_layout: "search result JSON (provider shape), or [] when cancelled",

		target: "IPC::WindServiceHandlers::Editor::Search::FindInFiles::Fn::Fn",

		capability: "search.findInFiles",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::SearchOnDidChangeResult,

		args: &[],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Editor::Search::SearchRouter::route",

		capability: "search.onDidChangeResult",

		context: Context::CommandDescriptorContext::Detached,

		contract: Contract::Event(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::SearchSearchFile,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "include pattern",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: true,
			},
		],

		result_layout: "string[] of matching URIs",

		target: "IPC::WindServiceHandlers::Editor::Search::FindFiles::Fn",

		capability: "search.searchFile",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::SearchSearchText,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "query or pattern",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: true,
			},
		],

		result_layout: "search result JSON (provider shape), or [] when cancelled",

		target: "IPC::WindServiceHandlers::Editor::Search::FindInFiles::Fn::Fn",

		capability: "search.searchText",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::SearchTextSearch,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "query or pattern",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: true,
			},
		],

		result_layout: "search result JSON (provider shape), or [] when cancelled",

		target: "IPC::WindServiceHandlers::Editor::Search::FindInFiles::Fn::Fn",

		capability: "search.textSearch",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::StorageClose,

		args: &[],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Editor::Storage::Router::route",

		capability: "storage.close",

		context: Context::CommandDescriptorContext::Detached,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::StorageDelete,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "storage key",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::String,

				required: true,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Editor::Storage::StorageDelete::Fn",

		capability: "storage.delete",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::StorageGet,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "storage key",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::String,

				required: true,
			},
		],

		result_layout: "JSON value or null when the key is missing",

		target: "IPC::WindServiceHandlers::Editor::Storage::StorageGet::Fn",

		capability: "storage.get",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::StorageGetItems,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "request",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "array of [key, value] tuples",

		target: "IPC::WindServiceHandlers::Editor::Storage::StorageGetItems::Fn",

		capability: "storage.getItems",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::StorageIsUsed,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "request",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "boolean",

		target: "IPC::WindServiceHandlers::Editor::Storage::StorageIsUsed::Fn::Fn",

		capability: "storage.isUsed",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::StorageKeys,

		args: &[],

		result_layout: "string[] of global storage keys",

		target: "IPC::WindServiceHandlers::Editor::Storage::StorageKeys::Fn",

		capability: "storage.keys",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::StorageLogStorage,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "payload",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Editor::Storage::Router::route",

		capability: "storage.logStorage",

		context: Context::CommandDescriptorContext::Detached,

		contract: Contract::Notification(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::StorageOnDidChangeItems,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "payload",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Editor::Storage::Router::route",

		capability: "storage.onDidChangeItems",

		context: Context::CommandDescriptorContext::Detached,

		contract: Contract::Event(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::StorageOptimize,

		args: &[],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Editor::Storage::Router::route",

		capability: "storage.optimize",

		context: Context::CommandDescriptorContext::RuntimeAndHandle,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::StorageSet,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "storage key",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::String,

				required: true,
			},
			ArgSpec::ArgumentSpec {
				name: "storage value",

				source: ArgSource::ArgumentSource::Positional(1),

				kind: ArgKind::ArgumentKind::JSON,

				required: true,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Editor::Storage::StorageSet::Fn",

		capability: "storage.set",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::StorageUpdateItems,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "request",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Editor::Storage::StorageUpdateItems::Fn",

		capability: "storage.updateItems",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::TerminalCreate,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "options",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "provider terminal response JSON",

		target: "IPC::WindServiceHandlers::Native::Terminal::Session::TerminalCreate::Fn",

		capability: "terminal.create",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::TerminalDispose,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "terminal_id",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::Number,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Native::Terminal::Session::TerminalDispose::Fn",

		capability: "terminal.dispose",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::TerminalHide,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "terminal_id",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::Number,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Native::Terminal::Session::TerminalHide::Fn",

		capability: "terminal.hide",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::TerminalSendText,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "terminal_id",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::Number,

				required: false,
			},
			ArgSpec::ArgumentSpec {
				name: "text",

				source: ArgSource::ArgumentSource::Positional(1),

				kind: ArgKind::ArgumentKind::String,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Native::Terminal::Session::TerminalSendText::Fn",

		capability: "terminal.sendText",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::TerminalShow,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "terminal_id",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::Number,

				required: false,
			},
			ArgSpec::ArgumentSpec {
				name: "preserve_focus",

				source: ArgSource::ArgumentSource::Positional(1),

				kind: ArgKind::ArgumentKind::Bool,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Native::Terminal::Session::TerminalShow::Fn",

		capability: "terminal.show",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::ThemesGetActive,

		args: &[],

		result_layout: "{ id, kind, label, semanticHighlighting, type }",

		target: "IPC::WindServiceHandlers::Editor::UI::Themes::ThemesGetActive::Fn",

		capability: "themes.getActive",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::ThemesList,

		args: &[],

		result_layout: "array of built-in theme entries [{ id, label, kind }]",

		target: "IPC::WindServiceHandlers::Editor::UI::Themes::ThemesList::Fn",

		capability: "themes.list",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::ThemesSet,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "themeID",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::String,

				required: true,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Editor::UI::Themes::ThemesSet::Fn",

		capability: "themes.set",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::WindowGetActiveWindowCount,

		args: &[],

		result_layout: "number (always 1)",

		target: "IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Fn::Fn",

		capability: "window.getActiveWindowCount",

		context: Context::CommandDescriptorContext::Detached,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::WindowSetTitle,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "title",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::String,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Fn::Fn",

		capability: "window.setTitle",

		context: Context::CommandDescriptorContext::ApplicationHandle,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::WorkbenchGetConfiguration,

		args: &[],

		result_layout: "merged workbench configuration JSON",

		target: "IPC::WindServiceHandlers::Editor::Configuration::Workbench::Fn",

		capability: "workbench.getConfiguration",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::WorkingCopyGetAllDirty,

		args: &[],

		result_layout: "string[] of dirty working-copy URIs",

		target: "IPC::WindServiceHandlers::Editor::UI::WorkingCopy::WorkingCopyGetAllDirty::Fn",

		capability: "workingCopy.getAllDirty",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::WorkingCopyGetDirtyCount,

		args: &[],

		result_layout: "number of dirty working copies",

		target: "IPC::WindServiceHandlers::Editor::UI::WorkingCopy::WorkingCopyGetDirtyCount::Fn",

		capability: "workingCopy.getDirtyCount",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::WorkingCopyIsDirty,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "uri",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::String,

				required: false,
			},
		],

		result_layout: "boolean (true when the URI is marked dirty)",

		target: "IPC::WindServiceHandlers::Editor::UI::WorkingCopy::WorkingCopyIsDirty::Fn",

		capability: "workingCopy.isDirty",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::WorkingCopySetDirty,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "uri",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::String,

				required: false,
			},
			ArgSpec::ArgumentSpec {
				name: "dirty",

				source: ArgSource::ArgumentSource::Positional(1),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Editor::UI::WorkingCopy::WorkingCopySetDirty::Fn",

		capability: "workingCopy.setDirty",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::WorkSpacesAddFolder,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "folder uri",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::String,

				required: true,
			},
			ArgSpec::ArgumentSpec {
				name: "folder name",

				source: ArgSource::ArgumentSource::Positional(1),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Editor::UI::Workspaces::WorkSpacesAddFolder::Fn",

		capability: "workspaces.addFolder",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::WorkSpacesAddRecentlyOpened,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "entries",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Editor::Workspaces::WorkSpacesRouter::route",

		capability: "workspaces.addRecentlyOpened",

		context: Context::CommandDescriptorContext::RuntimeAndHandle,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::WorkSpacesAddWorkSpaceFolders,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "folder uri",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::String,

				required: true,
			},
			ArgSpec::ArgumentSpec {
				name: "folder name",

				source: ArgSource::ArgumentSource::Positional(1),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Editor::UI::Workspaces::WorkSpacesAddFolder::Fn",

		capability: "workspaces.addWorkSpaceFolders",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::WorkSpacesClearRecentlyOpened,

		args: &[],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Editor::Workspaces::WorkSpacesRouter::route",

		capability: "workspaces.clearRecentlyOpened",

		context: Context::CommandDescriptorContext::RuntimeAndHandle,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::WorkSpacesCreateUntitledWorkSpace,

		args: &[],

		result_layout: "{ configPath, id }",

		target: "IPC::WindServiceHandlers::Editor::Workspaces::WorkSpacesRouter::route",

		capability: "workspaces.createUntitledWorkspace",

		context: Context::CommandDescriptorContext::RuntimeAndHandle,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::WorkSpacesDeleteUntitledWorkSpace,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "target",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Editor::Workspaces::WorkSpacesRouter::route",

		capability: "workspaces.deleteUntitledWorkspace",

		context: Context::CommandDescriptorContext::RuntimeAndHandle,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::WorkSpacesEnterWorkSpace,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "target",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Editor::Workspaces::WorkSpacesRouter::route",

		capability: "workspaces.enterWorkspace",

		context: Context::CommandDescriptorContext::RuntimeAndHandle,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::WorkSpacesGetDirtyWorkSpaces,

		args: &[],

		result_layout: "string[] of dirty working-copy URIs",

		target: "IPC::WindServiceHandlers::Editor::Workspaces::WorkSpacesRouter::route",

		capability: "workspaces.getDirtyWorkspaces",

		context: Context::CommandDescriptorContext::RuntimeAndHandle,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::WorkSpacesGetFolders,

		args: &[],

		result_layout: "[ { index, name, uri }, ... ]",

		target: "IPC::WindServiceHandlers::Editor::UI::Workspaces::WorkSpacesGetFolders::Fn",

		capability: "workspaces.getFolders",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::WorkSpacesGetName,

		args: &[],

		result_layout: "string or null when there is no folder",

		target: "IPC::WindServiceHandlers::Editor::UI::Workspaces::WorkSpacesGetName::Fn",

		capability: "workspaces.getName",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::WorkSpacesGetRecentlyOpened,

		args: &[],

		result_layout: "{ \"files\": array, \"workspaces\": array }",

		target: "IPC::WindServiceHandlers::Shared::Utilities::Path::RecentlyOpened::Read::Fn",

		capability: "workspaces.getRecentlyOpened",

		context: Context::CommandDescriptorContext::Detached,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::WorkspacesGetWorkSpaceName,

		args: &[],

		result_layout: "string label of the first workspace folder (empty string when none)",

		target: "IPC::WindServiceHandlers::Workspace::Navigation::Label::LabelGetWorkSpace::Fn",

		capability: "workspaces.getWorkSpaceName",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::WorkSpacesGetWorkSpace,

		args: &[],

		result_layout: "[ { index, name, uri }, ... ]",

		target: "IPC::WindServiceHandlers::Editor::UI::Workspaces::WorkSpacesGetFolders::Fn",

		capability: "workspaces.getWorkspace",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::WorkSpacesGetWorkSpaceFolders,

		args: &[],

		result_layout: "[ { index, name, uri }, ... ]",

		target: "IPC::WindServiceHandlers::Editor::UI::Workspaces::WorkSpacesGetFolders::Fn",

		capability: "workspaces.getWorkspaceFolders",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::WorkSpacesGetWorkSpaceIdentifier,

		args: &[],

		result_layout: "{ id, configPath, uri } or null when there is no folder",

		target: "IPC::WindServiceHandlers::Editor::Workspaces::WorkSpacesRouter::route",

		capability: "workspaces.getWorkspaceIdentifier",

		context: Context::CommandDescriptorContext::RuntimeAndHandle,

		contract: Contract::ReadOnlyRequest(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::WorkSpacesRemoveFolder,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "folder uri",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::String,

				required: true,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Editor::UI::Workspaces::WorkSpacesRemoveFolder::Fn",

		capability: "workspaces.removeFolder",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::WorkSpacesRemoveRecentlyOpened,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "uri",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::JSON,

				required: false,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Editor::Workspaces::WorkSpacesRouter::route",

		capability: "workspaces.removeRecentlyOpened",

		context: Context::CommandDescriptorContext::RuntimeAndHandle,

		contract: Contract::Request(),
	},
	Row::CommandDescriptorRow {
		channel: Common::IPC::Channel::Enum::WorkSpacesRemoveWorkSpaceFolders,

		args: &[
			ArgSpec::ArgumentSpec {
				name: "folder uri",

				source: ArgSource::ArgumentSource::Positional(0),

				kind: ArgKind::ArgumentKind::String,

				required: true,
			},
		],

		result_layout: "null",

		target: "IPC::WindServiceHandlers::Editor::UI::Workspaces::WorkSpacesRemoveFolder::Fn",

		capability: "workspaces.removeWorkSpaceFolders",

		context: Context::CommandDescriptorContext::Runtime,

		contract: Contract::Request(),
	},
];