//! # LibraryMountain::IPC::ReactorDomainCommands::Descriptor::Rows: authored non-file command rows
//!
//! ## Contract
//!
//! - `ROWS` MUST hold one `Row::Struct` per descriptor-backed non-file command
//!   in strict ascending wire order (the order of `Channel::AsStr()`), so
//!   `Expand::All` emits the table `Find::Fn` binary-searches.
//! - A row authors only the irreducible per-command policy: the Common channel
//!   variant, declared argument specs, result layout, handler target,
//!   capability id, runtime context and routing contract. `wire`, `lane`,
//!   `result`, `feature_gate`, `fallback` and `cancel` are derived from
//!   `Common::IPC::Channel` by `Expand::Row_Of`.
//! - `MUST NOT` be reordered or edited to add a derived column; add the policy
//!   to `Row::Struct`/`Expand` instead.
//!
//! ## Limits
//!
//! - Order, wire uniqueness, non-empty metadata, argument-shape invariants and
//!   the capability naming policy are const-evaluated by `Expand::Valid`; the
//!   runtime behavior of the named handlers is not proven here.

use Reactor::Routing::Contract;

use super::{ArgKind, ArgSource, ArgSpec, Context, Row};

/// The authored rows, in strict ascending wire order.
pub const ROWS:&[Row::Struct] = &[
	Row::Struct {

		channel:Common::IPC::Channel::Enum::CommandsExecute,

		args:&[ArgSpec::Struct {
			name:"command_id",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::String,

			required:true,
		}],

		result_layout:"command result JSON (the executed command's return value)",

		target:"IPC::WindServiceHandlers::Dispatch::Commands::Execute::Fn",

		capability:"commands.execute",

		context:Context::Enum::Runtime,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::CommandsExecuteCommand,

		args:&[ArgSpec::Struct {
			name:"command_id",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::String,

			required:true,
		}],

		result_layout:"command result JSON (the executed command's return value)",

		target:"IPC::WindServiceHandlers::Dispatch::Commands::Execute::Fn",

		capability:"commands.executeCommand",

		context:Context::Enum::Runtime,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::CommandsGetAll,

		args:&[],

		result_layout:"string[] of registered command identifiers",

		target:"IPC::WindServiceHandlers::Dispatch::Commands::GetAll::Fn",

		capability:"commands.getAll",

		context:Context::Enum::Runtime,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::CommandsGetCommands,

		args:&[],

		result_layout:"string[] of registered command identifiers",

		target:"IPC::WindServiceHandlers::Dispatch::Commands::GetAll::Fn",

		capability:"commands.getCommands",

		context:Context::Enum::Runtime,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::ConfigurationGet,

		args:&[ArgSpec::Struct {
			name:"configuration key",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::JSON,

			required:false,
		}],

		result_layout:"JSON configuration value (whole configuration when key is absent/null)",

		target:"IPC::WindServiceHandlers::Editor::Configuration::Get::Fn",

		capability:"configuration.get",

		context:Context::Enum::Runtime,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::ConfigurationGetValue,

		args:&[ArgSpec::Struct {
			name:"configuration key",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::JSON,

			required:false,
		}],

		result_layout:"JSON configuration value (whole configuration when key is absent/null)",

		target:"IPC::WindServiceHandlers::Editor::Configuration::Get::Fn",

		capability:"configuration.getValue",

		context:Context::Enum::Runtime,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::ConfigurationInspect,

		args:&[
			ArgSpec::Struct {
				name:"configuration key",

				source:ArgSource::Enum::Positional(0),

				kind:ArgKind::Enum::JSON,

				required:false,
			},

			ArgSpec::Struct {
				name:"overrides",

				source:ArgSource::Enum::Positional(1),

				kind:ArgKind::Enum::JSON,

				required:false,
			},
		],

		result_layout:"{ value, defaultValue, userValue, workspaceValue, workspaceFolderValue, memoryValue }",

		target:"IPC::WindServiceHandlers::Editor::Configuration::Router::route::Fn",

		capability:"configuration.inspect",

		context:Context::Enum::RuntimeAndHandle,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::ConfigurationLookup,

		args:&[ArgSpec::Struct {
			name:"configuration key",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::JSON,

			required:false,
		}],

		result_layout:"JSON configuration value (whole configuration when key is absent/null)",

		target:"IPC::WindServiceHandlers::Editor::Configuration::Get::Fn",

		capability:"configuration.lookup",

		context:Context::Enum::Runtime,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::ConfigurationOnDidChange,

		args:&[],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Editor::Configuration::Router::route::Fn",

		capability:"configuration.onDidChange",

		context:Context::Enum::Detached,

		contract:Contract::Event(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::ConfigurationUpdate,

		args:&[
			ArgSpec::Struct {
				name:"configuration key",

				source:ArgSource::Enum::Positional(0),

				kind:ArgKind::Enum::String,

				required:true,
			},

			ArgSpec::Struct {
				name:"configuration value",

				source:ArgSource::Enum::Positional(1),

				kind:ArgKind::Enum::JSON,

				required:true,
			},
		],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Editor::Configuration::Update::Fn",

		capability:"configuration.update",

		context:Context::Enum::Runtime,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::ConfigurationUpdateValue,

		args:&[
			ArgSpec::Struct {
				name:"configuration key",

				source:ArgSource::Enum::Positional(0),

				kind:ArgKind::Enum::String,

				required:true,
			},

			ArgSpec::Struct {
				name:"configuration value",

				source:ArgSource::Enum::Positional(1),

				kind:ArgKind::Enum::JSON,

				required:true,
			},
		],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Editor::Configuration::Update::Fn",

		capability:"configuration.updateValue",

		context:Context::Enum::Runtime,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::DebugAddBreakpoints,

		args:&[ArgSpec::Struct {
			name:"breakpoints",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::JSON,

			required:false,
		}],

		result_layout:"null (or the empty-list acknowledgement when no breakpoint is given)",

		target:"IPC::WindServiceHandlers::SourceControl::Debug::route::Fn",

		capability:"debug.addBreakpoints",

		context:Context::Enum::Runtime,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::DebugAsDebugSourceURI,

		args:&[
			ArgSpec::Struct {
				name:"source",

				source:ArgSource::Enum::Positional(0),

				kind:ArgKind::Enum::JSON,

				required:false,
			},

			ArgSpec::Struct {
				name:"session",

				source:ArgSource::Enum::Positional(1),

				kind:ArgKind::Enum::JSON,

				required:false,
			},
		],

		result_layout:"string file: URI, debug:sourceReference URI or null",

		target:"IPC::WindServiceHandlers::SourceControl::Debug::route::Fn",

		capability:"debug.asDebugSourceUri",

		context:Context::Enum::Detached,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::DebugGetBreakpoints,

		args:&[],

		result_layout:"JSON array of stored breakpoints",

		target:"IPC::WindServiceHandlers::SourceControl::Debug::route::Fn",

		capability:"debug.getBreakpoints",

		context:Context::Enum::Runtime,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::DebugRemoveBreakpoints,

		args:&[ArgSpec::Struct {
			name:"breakpoints",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::JSON,

			required:false,
		}],

		result_layout:"null (or the empty-list acknowledgement when no breakpoint is given)",

		target:"IPC::WindServiceHandlers::SourceControl::Debug::route::Fn",

		capability:"debug.removeBreakpoints",

		context:Context::Enum::Runtime,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::DecorationsClear,

		args:&[ArgSpec::Struct {
			name:"uri",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::String,

			required:true,
		}],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Editor::UI::Decorations::DecorationsClear::Fn",

		capability:"decorations.clear",

		context:Context::Enum::Runtime,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::DecorationsGetMany,

		args:&[ArgSpec::Struct {
			name:"uris",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::JSON,

			required:false,
		}],

		result_layout:"object mapping cached decoration URI to its decoration JSON",

		target:"IPC::WindServiceHandlers::Editor::UI::Decorations::DecorationsGetMany::Fn",

		capability:"decorations.getMany",

		context:Context::Enum::Runtime,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::DecorationsSet,

		args:&[
			ArgSpec::Struct {
				name:"uri",

				source:ArgSource::Enum::Positional(0),

				kind:ArgKind::Enum::String,

				required:true,
			},

			ArgSpec::Struct {
				name:"decoration",

				source:ArgSource::Enum::Positional(1),

				kind:ArgKind::Enum::JSON,

				required:false,
			},
		],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Editor::UI::Decorations::DecorationsSet::Fn",

		capability:"decorations.set",

		context:Context::Enum::Runtime,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::EnvironmentGet,

		args:&[ArgSpec::Struct {
			name:"environment key",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::String,

			required:true,
		}],

		result_layout:"string",

		target:"IPC::WindServiceHandlers::Editor::Configuration::EnvironmentGet::Fn",

		capability:"environment.get",

		context:Context::Enum::Detached,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::GitCancel,

		args:&[ArgSpec::Struct {
			name:"operationId",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::JSON,

			required:false,
		}],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::SourceControl::Git::Router::route",

		capability:"git.cancel",

		context:Context::Enum::RuntimeAndHandle,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::GitCheckout,

		args:&[
			ArgSpec::Struct {
				name:"operationId",

				source:ArgSource::Enum::Positional(0),

				kind:ArgKind::Enum::JSON,

				required:false,
			},

			ArgSpec::Struct {
				name:"repoPath",

				source:ArgSource::Enum::Positional(1),

				kind:ArgKind::Enum::JSON,

				required:false,
			},

			ArgSpec::Struct {
				name:"treeish",

				source:ArgSource::Enum::Positional(2),

				kind:ArgKind::Enum::JSON,

				required:false,
			},

			ArgSpec::Struct {
				name:"detached",

				source:ArgSource::Enum::Positional(3),

				kind:ArgKind::Enum::JSON,

				required:false,
			},
		],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::SourceControl::Git::Router::route",

		capability:"git.checkout",

		context:Context::Enum::RuntimeAndHandle,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::GitClone,

		args:&[
			ArgSpec::Struct {
				name:"operationId",

				source:ArgSource::Enum::Positional(0),

				kind:ArgKind::Enum::JSON,

				required:false,
			},

			ArgSpec::Struct {
				name:"cloneURL",

				source:ArgSource::Enum::Positional(1),

				kind:ArgKind::Enum::JSON,

				required:false,
			},

			ArgSpec::Struct {
				name:"targetPath",

				source:ArgSource::Enum::Positional(2),

				kind:ArgKind::Enum::JSON,

				required:false,
			},

			ArgSpec::Struct {
				name:"branch",

				source:ArgSource::Enum::Positional(3),

				kind:ArgKind::Enum::JSON,

				required:false,
			},
		],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::SourceControl::Git::Router::route",

		capability:"git.clone",

		context:Context::Enum::RuntimeAndHandle,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::GitExec,

		args:&[
			ArgSpec::Struct {
				name:"request or argv",

				source:ArgSource::Enum::Positional(0),

				kind:ArgKind::Enum::JSON,

				required:false,
			},

			ArgSpec::Struct {
				name:"cwd",

				source:ArgSource::Enum::Positional(1),

				kind:ArgKind::Enum::JSON,

				required:false,
			},
		],

		result_layout:"{ exitCode, stdout, stderr }",

		target:"IPC::WindServiceHandlers::SourceControl::Git::Router::route",

		capability:"git.exec",

		context:Context::Enum::RuntimeAndHandle,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::GitFetch,

		args:&[
			ArgSpec::Struct {
				name:"operationId",

				source:ArgSource::Enum::Positional(0),

				kind:ArgKind::Enum::JSON,

				required:false,
			},

			ArgSpec::Struct {
				name:"repoPath",

				source:ArgSource::Enum::Positional(1),

				kind:ArgKind::Enum::JSON,

				required:false,
			},
		],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::SourceControl::Git::Router::route",

		capability:"git.fetch",

		context:Context::Enum::RuntimeAndHandle,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::GitIsAvailable,

		args:&[],

		result_layout:"boolean",

		target:"IPC::WindServiceHandlers::SourceControl::Git::Router::route",

		capability:"git.isAvailable",

		context:Context::Enum::RuntimeAndHandle,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::GitPull,

		args:&[
			ArgSpec::Struct {
				name:"operationId",

				source:ArgSource::Enum::Positional(0),

				kind:ArgKind::Enum::JSON,

				required:false,
			},

			ArgSpec::Struct {
				name:"repoPath",

				source:ArgSource::Enum::Positional(1),

				kind:ArgKind::Enum::JSON,

				required:false,
			},
		],

		result_layout:"boolean (whether HEAD changed)",

		target:"IPC::WindServiceHandlers::SourceControl::Git::Router::route",

		capability:"git.pull",

		context:Context::Enum::RuntimeAndHandle,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::GitPush,

		args:&[
			ArgSpec::Struct {
				name:"operationId",

				source:ArgSource::Enum::Positional(0),

				kind:ArgKind::Enum::JSON,

				required:false,
			},

			ArgSpec::Struct {
				name:"repoPath",

				source:ArgSource::Enum::Positional(1),

				kind:ArgKind::Enum::JSON,

				required:false,
			},

			ArgSpec::Struct {
				name:"arguments",

				source:ArgSource::Enum::Positional(2),

				kind:ArgKind::Enum::JSON,

				required:false,
			},
		],

		result_layout:"true",

		target:"IPC::WindServiceHandlers::SourceControl::Git::Router::route",

		capability:"git.push",

		context:Context::Enum::RuntimeAndHandle,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::GitRevListCount,

		args:&[
			ArgSpec::Struct {
				name:"repoPath",

				source:ArgSource::Enum::Positional(0),

				kind:ArgKind::Enum::JSON,

				required:false,
			},

			ArgSpec::Struct {
				name:"fromRef",

				source:ArgSource::Enum::Positional(1),

				kind:ArgKind::Enum::JSON,

				required:false,
			},

			ArgSpec::Struct {
				name:"toRef",

				source:ArgSource::Enum::Positional(2),

				kind:ArgKind::Enum::JSON,

				required:false,
			},
		],

		result_layout:"number (commit count)",

		target:"IPC::WindServiceHandlers::SourceControl::Git::Router::route",

		capability:"git.revListCount",

		context:Context::Enum::RuntimeAndHandle,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::GitRevParse,

		args:&[
			ArgSpec::Struct {
				name:"repoPath",

				source:ArgSource::Enum::Positional(0),

				kind:ArgKind::Enum::JSON,

				required:false,
			},

			ArgSpec::Struct {
				name:"reference",

				source:ArgSource::Enum::Positional(1),

				kind:ArgKind::Enum::JSON,

				required:false,
			},
		],

		result_layout:"string (resolved commit hash)",

		target:"IPC::WindServiceHandlers::SourceControl::Git::Router::route",

		capability:"git.revParse",

		context:Context::Enum::RuntimeAndHandle,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::KeybindingAdd,

		args:&[
			ArgSpec::Struct {
				name:"commandID",

				source:ArgSource::Enum::Positional(0),

				kind:ArgKind::Enum::String,

				required:true,
			},

			ArgSpec::Struct {
				name:"keybinding",

				source:ArgSource::Enum::Positional(1),

				kind:ArgKind::Enum::String,

				required:true,
			},

			ArgSpec::Struct {
				name:"when",

				source:ArgSource::Enum::Positional(2),

				kind:ArgKind::Enum::JSON,

				required:false,
			},
		],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Editor::UI::Keybinding::KeybindingAdd::Fn",

		capability:"keybinding.add",

		context:Context::Enum::Runtime,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::KeybindingEvaluateWhen,

		args:&[
			ArgSpec::Struct {
				name:"when clause",

				source:ArgSource::Enum::Positional(0),

				kind:ArgKind::Enum::JSON,

				required:false,
			},

			ArgSpec::Struct {
				name:"context",

				source:ArgSource::Enum::Positional(1),

				kind:ArgKind::Enum::JSON,

				required:false,
			},
		],

		result_layout:"boolean",

		target:"IPC::WindServiceHandlers::Editor::UI::Keybinding::KeybindingEvaluateWhen::Fn",

		capability:"keybinding.evaluateWhen",

		context:Context::Enum::Runtime,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::KeybindingGetAll,

		args:&[],

		result_layout:"array of dynamic keybinding entries [{ CommandID, Keybinding, When, Source? }]",

		target:"IPC::WindServiceHandlers::Editor::UI::Keybinding::KeybindingGetAll::Fn",

		capability:"keybinding.getAll",

		context:Context::Enum::Runtime,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::KeybindingLookup,

		args:&[ArgSpec::Struct {
			name:"commandID",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::String,

			required:true,
		}],

		result_layout:"string (stored key expression) or null",

		target:"IPC::WindServiceHandlers::Editor::UI::Keybinding::KeybindingLookup::Fn",

		capability:"keybinding.lookup",

		context:Context::Enum::Runtime,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::KeybindingRemove,

		args:&[ArgSpec::Struct {
			name:"commandID",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::String,

			required:true,
		}],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Editor::UI::Keybinding::KeybindingRemove::Fn",

		capability:"keybinding.remove",

		context:Context::Enum::Runtime,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::KeybindingResolve,

		args:&[
			ArgSpec::Struct {
				name:"key expression",

				source:ArgSource::Enum::Positional(0),

				kind:ArgKind::Enum::String,

				required:true,
			},

			ArgSpec::Struct {
				name:"context",

				source:ArgSource::Enum::Positional(1),

				kind:ArgKind::Enum::JSON,

				required:false,
			},
		],

		result_layout:"winning keybinding rule JSON or null",

		target:"IPC::WindServiceHandlers::Editor::UI::Keybinding::KeybindingResolve::Fn::Fn",

		capability:"keybinding.resolve",

		context:Context::Enum::Runtime,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYAcceptDetachInstanceReply,

		args:&[],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Acknowledge::Fn",

		capability:"localPty.acceptDetachInstanceReply",

		context:Context::Enum::Detached,

		contract:Contract::Notification(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYAcknowledgeDataEvent,

		args:&[],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability:"localPty.acknowledgeDataEvent",

		context:Context::Enum::Detached,

		contract:Contract::Notification(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYAttachToProcess,

		args:&[ArgSpec::Struct {
			name:"terminal id or options",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::JSON,

			required:false,
		}],

		result_layout:"{ id, pid } or null",

		target:"IPC::WindServiceHandlers::Native::Terminal::LocalPTY::AttachToProcess::Fn",

		capability:"localPty.attachToProcess",

		context:Context::Enum::Runtime,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYClearBuffer,

		args:&[ArgSpec::Struct {
			name:"terminal_id",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::JSON,

			required:false,
		}],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Clear_Buffer::Fn",

		capability:"localPty.clearBuffer",

		context:Context::Enum::Detached,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYCreateProcess,

		args:&[ArgSpec::Struct {
			name:"create options or positional arguments",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::JSON,

			required:false,
		}],

		result_layout:"number (bare positive terminal id)",

		target:"IPC::WindServiceHandlers::Native::Terminal::LocalPTY::LocalPTYCreateProcess::Fn",

		capability:"localPty.createProcess",

		context:Context::Enum::Runtime,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYDetachFromProcess,

		args:&[ArgSpec::Struct {
			name:"terminal id or options",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::JSON,

			required:false,
		}],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Native::Terminal::LocalPTY::DetachFromProcess::Fn",

		capability:"localPty.detachFromProcess",

		context:Context::Enum::Runtime,

		contract:Contract::Notification(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYDispose,

		args:&[ArgSpec::Struct {
			name:"terminal_id",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::Number,

			required:false,
		}],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Native::Terminal::Session::TerminalDispose::Fn",

		capability:"localPty.dispose",

		context:Context::Enum::Runtime,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYFreePortKillProcess,

		args:&[ArgSpec::Struct {
			name:"port",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::JSON,

			required:false,
		}],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability:"localPty.freePortKillProcess",

		context:Context::Enum::RuntimeAndHandle,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYGetBackendOS,

		args:&[],

		result_layout:"number: 1 = macOS, 2 = Linux, 3 = Windows",

		target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability:"localPty.getBackendOS",

		context:Context::Enum::Detached,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYGetCWD,

		args:&[ArgSpec::Struct {
			name:"terminal_id",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::JSON,

			required:false,
		}],

		result_layout:"string current working directory (live lsof on Unix, recorded cwd fallback) or null",

		target:"IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Get_CWD::Fn",

		capability:"localPty.getCwd",

		context:Context::Enum::Runtime,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYGetDefaultSystemShell,

		args:&[],

		result_layout:"string (default shell path)",

		target:"IPC::WindServiceHandlers::Native::Terminal::LocalPTY::LocalPTYGetDefaultShell::Fn",

		capability:"localPty.getDefaultSystemShell",

		context:Context::Enum::Detached,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYGetEnvironment,

		args:&[],

		result_layout:"object mapping environment variable names to values",

		target:"IPC::WindServiceHandlers::Native::Terminal::LocalPTY::LocalPTYGetEnvironment::Fn",

		capability:"localPty.getEnvironment",

		context:Context::Enum::Detached,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYGetInitialCWD,

		args:&[ArgSpec::Struct {
			name:"terminal_id",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::JSON,

			required:false,
		}],

		result_layout:"string recorded working directory or null",

		target:"IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Get_Initial_CWD::Fn",

		capability:"localPty.getInitialCwd",

		context:Context::Enum::Runtime,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYGetLatency,

		args:&[],

		result_layout:"array (always [])",

		target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability:"localPty.getLatency",

		context:Context::Enum::Detached,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYGetPerformanceMarks,

		args:&[],

		result_layout:"array (always [])",

		target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability:"localPty.getPerformanceMarks",

		context:Context::Enum::Detached,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYGetProfiles,

		args:&[],

		result_layout:"array of ITerminalProfile { profileName, path, args, env, icon, isDefault }",

		target:"IPC::WindServiceHandlers::Native::Terminal::LocalPTY::LocalPTYGetProfiles::Fn",

		capability:"localPty.getProfiles",

		context:Context::Enum::Detached,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYGetRevivedPTYNewID,

		args:&[
			ArgSpec::Struct {
				name:"workspace id",

				source:ArgSource::Enum::Positional(0),

				kind:ArgKind::Enum::JSON,

				required:false,
			},

			ArgSpec::Struct {
				name:"old terminal id",

				source:ArgSource::Enum::Positional(1),

				kind:ArgKind::Enum::JSON,

				required:false,
			},
		],

		result_layout:"number (new terminal id)",

		target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability:"localPty.getRevivedPtyNewId",

		context:Context::Enum::RuntimeAndHandle,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYGetTerminalLayoutInfo,

		args:&[],

		result_layout:"stored terminal layout JSON, or null when absent/unreadable",

		target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability:"localPty.getTerminalLayoutInfo",

		context:Context::Enum::Runtime,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYGetWSLPath,

		args:&[],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Acknowledge::Fn",

		capability:"localPty.getWslPath",

		context:Context::Enum::Detached,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYInput,

		args:&[
			ArgSpec::Struct {
				name:"terminal_id",

				source:ArgSource::Enum::Positional(0),

				kind:ArgKind::Enum::Number,

				required:false,
			},

			ArgSpec::Struct {
				name:"text",

				source:ArgSource::Enum::Positional(1),

				kind:ArgKind::Enum::String,

				required:false,
			},
		],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Native::Terminal::Session::TerminalSendText::Fn",

		capability:"localPty.input",

		context:Context::Enum::Runtime,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYInstallAutoReply,

		args:&[
			ArgSpec::Struct {
				name:"auto-reply rule or match",

				source:ArgSource::Enum::Positional(0),

				kind:ArgKind::Enum::JSON,

				required:false,
			},

			ArgSpec::Struct {
				name:"reply",

				source:ArgSource::Enum::Positional(1),

				kind:ArgKind::Enum::JSON,

				required:false,
			},

			ArgSpec::Struct {
				name:"useCustomAnswer",

				source:ArgSource::Enum::Positional(2),

				kind:ArgKind::Enum::JSON,

				required:false,
			},
		],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability:"localPty.installAutoReply",

		context:Context::Enum::RuntimeAndHandle,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYListProcesses,

		args:&[],

		result_layout:"array of IProcessDetails",

		target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability:"localPty.listProcesses",

		context:Context::Enum::Runtime,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYOrphanQuestionReply,

		args:&[],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability:"localPty.orphanQuestionReply",

		context:Context::Enum::Detached,

		contract:Contract::Notification(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYProcessBinary,

		args:&[
			ArgSpec::Struct {
				name:"terminal_id",

				source:ArgSource::Enum::Positional(0),

				kind:ArgKind::Enum::Number,

				required:false,
			},

			ArgSpec::Struct {
				name:"text",

				source:ArgSource::Enum::Positional(1),

				kind:ArgKind::Enum::String,

				required:false,
			},
		],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Native::Terminal::Session::TerminalSendText::Fn",

		capability:"localPty.processBinary",

		context:Context::Enum::Runtime,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYReduceConnectionGraceTime,

		args:&[],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability:"localPty.reduceConnectionGraceTime",

		context:Context::Enum::Detached,

		contract:Contract::Notification(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYRefreshProperty,

		args:&[
			ArgSpec::Struct {
				name:"terminal_id",

				source:ArgSource::Enum::Positional(0),

				kind:ArgKind::Enum::JSON,

				required:false,
			},

			ArgSpec::Struct {
				name:"property_id",

				source:ArgSource::Enum::Positional(1),

				kind:ArgKind::Enum::JSON,

				required:false,
			},
		],

		result_layout:"string cwd (property 0), number pid (property 1) or null",

		target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability:"localPty.refreshProperty",

		context:Context::Enum::RuntimeAndHandle,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYRequestDetachInstance,

		args:&[],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Acknowledge::Fn",

		capability:"localPty.requestDetachInstance",

		context:Context::Enum::Detached,

		contract:Contract::Notification(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYResize,

		args:&[
			ArgSpec::Struct {
				name:"terminal id or options",

				source:ArgSource::Enum::Positional(0),

				kind:ArgKind::Enum::JSON,

				required:false,
			},

			ArgSpec::Struct {
				name:"columns",

				source:ArgSource::Enum::Positional(1),

				kind:ArgKind::Enum::JSON,

				required:false,
			},

			ArgSpec::Struct {
				name:"rows",

				source:ArgSource::Enum::Positional(2),

				kind:ArgKind::Enum::JSON,

				required:false,
			},
		],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Native::Terminal::LocalPTY::LocalPTYResize::Fn",

		capability:"localPty.resize",

		context:Context::Enum::Runtime,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYReviveTerminalProcesses,

		args:&[
			ArgSpec::Struct {
				name:"states",

				source:ArgSource::Enum::Positional(0),

				kind:ArgKind::Enum::JSON,

				required:false,
			},

			ArgSpec::Struct {
				name:"dateTimeFormatLocale",

				source:ArgSource::Enum::Positional(1),

				kind:ArgKind::Enum::JSON,

				required:false,
			},
		],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability:"localPty.reviveTerminalProcesses",

		context:Context::Enum::RuntimeAndHandle,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYSendSignal,

		args:&[
			ArgSpec::Struct {
				name:"terminal_id",

				source:ArgSource::Enum::Positional(0),

				kind:ArgKind::Enum::JSON,

				required:false,
			},

			ArgSpec::Struct {
				name:"signal",

				source:ArgSource::Enum::Positional(1),

				kind:ArgKind::Enum::JSON,

				required:false,
			},
		],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Send_Signal::Fn",

		capability:"localPty.sendSignal",

		context:Context::Enum::Runtime,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYSerializeTerminalState,

		args:&[],

		result_layout:"array of ISerializedTerminalState",

		target:"IPC::WindServiceHandlers::Native::Terminal::Session::SerializeTerminalState::Fn",

		capability:"localPty.serializeTerminalState",

		context:Context::Enum::Runtime,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYSetActive,

		args:&[ArgSpec::Struct {
			name:"terminal_id",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::JSON,

			required:false,
		}],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability:"localPty.setActive",

		context:Context::Enum::RuntimeAndHandle,

		contract:Contract::Notification(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYSetCWD,

		args:&[
			ArgSpec::Struct {
				name:"terminal_id",

				source:ArgSource::Enum::Positional(0),

				kind:ArgKind::Enum::JSON,

				required:false,
			},

			ArgSpec::Struct {
				name:"cwd",

				source:ArgSource::Enum::Positional(1),

				kind:ArgKind::Enum::JSON,

				required:false,
			},
		],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability:"localPty.setCwd",

		context:Context::Enum::RuntimeAndHandle,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYSetInteracted,

		args:&[ArgSpec::Struct {
			name:"payload",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::JSON,

			required:false,
		}],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability:"localPty.setInteracted",

		context:Context::Enum::RuntimeAndHandle,

		contract:Contract::Notification(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYSetNextCommandID,

		args:&[],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Acknowledge::Fn",

		capability:"localPty.setNextCommandId",

		context:Context::Enum::Detached,

		contract:Contract::Notification(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYSetParentWindow,

		args:&[],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Acknowledge::Fn",

		capability:"localPty.setParentWindow",

		context:Context::Enum::Detached,

		contract:Contract::Notification(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYSetShellIntegrationActive,

		args:&[ArgSpec::Struct {
			name:"terminal_id",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::JSON,

			required:false,
		}],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability:"localPty.setShellIntegrationActive",

		context:Context::Enum::RuntimeAndHandle,

		contract:Contract::Notification(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYSetTerminalLayoutInfo,

		args:&[ArgSpec::Struct {
			name:"layout payload",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::JSON,

			required:false,
		}],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability:"localPty.setTerminalLayoutInfo",

		context:Context::Enum::Runtime,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYSetUnicodeVersion,

		args:&[],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Acknowledge::Fn",

		capability:"localPty.setUnicodeVersion",

		context:Context::Enum::Detached,

		contract:Contract::Notification(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYShellExecutionEnd,

		args:&[ArgSpec::Struct {
			name:"payload",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::JSON,

			required:false,
		}],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability:"localPty.shellExecutionEnd",

		context:Context::Enum::RuntimeAndHandle,

		contract:Contract::Notification(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYShellExecutionStart,

		args:&[ArgSpec::Struct {
			name:"payload",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::JSON,

			required:false,
		}],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability:"localPty.shellExecutionStart",

		context:Context::Enum::RuntimeAndHandle,

		contract:Contract::Notification(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYShutdown,

		args:&[ArgSpec::Struct {
			name:"terminal_id",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::Number,

			required:false,
		}],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Native::Terminal::Session::TerminalDispose::Fn",

		capability:"localPty.shutdown",

		context:Context::Enum::Runtime,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYShutdownAll,

		args:&[],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Shutdown_All::Fn",

		capability:"localPty.shutdownAll",

		context:Context::Enum::Runtime,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYSpawn,

		args:&[ArgSpec::Struct {
			name:"options",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::JSON,

			required:false,
		}],

		result_layout:"provider terminal response JSON { id, name, pid }",

		target:"IPC::WindServiceHandlers::Native::Terminal::Session::TerminalCreate::Fn",

		capability:"localPty.spawn",

		context:Context::Enum::Runtime,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYStart,

		args:&[ArgSpec::Struct {
			name:"terminal_id",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::JSON,

			required:false,
		}],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability:"localPty.start",

		context:Context::Enum::RuntimeAndHandle,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYUninstallAllAutoReplies,

		args:&[],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability:"localPty.uninstallAllAutoReplies",

		context:Context::Enum::RuntimeAndHandle,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYUpdateIcon,

		args:&[],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability:"localPty.updateIcon",

		context:Context::Enum::Detached,

		contract:Contract::Notification(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYUpdateProperty,

		args:&[
			ArgSpec::Struct {
				name:"terminal_id",

				source:ArgSource::Enum::Positional(0),

				kind:ArgKind::Enum::JSON,

				required:false,
			},

			ArgSpec::Struct {
				name:"property_id",

				source:ArgSource::Enum::Positional(1),

				kind:ArgKind::Enum::JSON,

				required:false,
			},

			ArgSpec::Struct {
				name:"value",

				source:ArgSource::Enum::Positional(2),

				kind:ArgKind::Enum::JSON,

				required:false,
			},
		],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability:"localPty.updateProperty",

		context:Context::Enum::RuntimeAndHandle,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYUpdateTitle,

		args:&[],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

		capability:"localPty.updateTitle",

		context:Context::Enum::Detached,

		contract:Contract::Notification(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::LocalPTYWrite,

		args:&[
			ArgSpec::Struct {
				name:"terminal_id",

				source:ArgSource::Enum::Positional(0),

				kind:ArgKind::Enum::Number,

				required:false,
			},

			ArgSpec::Struct {
				name:"text",

				source:ArgSource::Enum::Positional(1),

				kind:ArgKind::Enum::String,

				required:false,
			},
		],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Native::Terminal::Session::TerminalSendText::Fn",

		capability:"localPty.write",

		context:Context::Enum::Runtime,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::NotificationEndProgress,

		args:&[ArgSpec::Struct {
			name:"id",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::String,

			required:false,
		}],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Editor::UI::Notification::NotificationEndProgress::Fn",

		capability:"notification.endProgress",

		context:Context::Enum::ApplicationHandle,

		contract:Contract::Notification(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::NotificationShow,

		args:&[
			ArgSpec::Struct {
				name:"message",

				source:ArgSource::Enum::Positional(0),

				kind:ArgKind::Enum::String,

				required:false,
			},

			ArgSpec::Struct {
				name:"severity",

				source:ArgSource::Enum::Positional(1),

				kind:ArgKind::Enum::String,

				required:false,
			},

			ArgSpec::Struct {
				name:"actions",

				source:ArgSource::Enum::Positional(2),

				kind:ArgKind::Enum::JSON,

				required:false,
			},
		],

		result_layout:"minted notification id string",

		target:"IPC::WindServiceHandlers::Editor::UI::Notification::NotificationShow::Fn",

		capability:"notification.show",

		context:Context::Enum::ApplicationHandle,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::NotificationShowProgress,

		args:&[
			ArgSpec::Struct {
				name:"title",

				source:ArgSource::Enum::Positional(0),

				kind:ArgKind::Enum::String,

				required:false,
			},

			ArgSpec::Struct {
				name:"cancellable",

				source:ArgSource::Enum::Positional(1),

				kind:ArgKind::Enum::Bool,

				required:false,
			},
		],

		result_layout:"minted progress id string",

		target:"IPC::WindServiceHandlers::Editor::UI::Notification::NotificationShowProgress::Fn",

		capability:"notification.showProgress",

		context:Context::Enum::ApplicationHandle,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::NotificationUpdateProgress,

		args:&[
			ArgSpec::Struct {
				name:"id",

				source:ArgSource::Enum::Positional(0),

				kind:ArgKind::Enum::String,

				required:false,
			},

			ArgSpec::Struct {
				name:"increment",

				source:ArgSource::Enum::Positional(1),

				kind:ArgKind::Enum::Number,

				required:false,
			},

			ArgSpec::Struct {
				name:"message",

				source:ArgSource::Enum::Positional(2),

				kind:ArgKind::Enum::String,

				required:false,
			},
		],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Editor::UI::Notification::NotificationUpdateProgress::Fn",

		capability:"notification.updateProgress",

		context:Context::Enum::ApplicationHandle,

		contract:Contract::Notification(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::OutputAppendLine,

		args:&[
			ArgSpec::Struct {
				name:"channel",

				source:ArgSource::Enum::Positional(0),

				kind:ArgKind::Enum::String,

				required:false,
			},

			ArgSpec::Struct {
				name:"text",

				source:ArgSource::Enum::Positional(1),

				kind:ArgKind::Enum::String,

				required:false,
			},
		],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Editor::Output::OutputAppendLine::Fn",

		capability:"output.appendLine",

		context:Context::Enum::ApplicationHandle,

		contract:Contract::Notification(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::OutputClear,

		args:&[ArgSpec::Struct {
			name:"channel",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::String,

			required:false,
		}],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Editor::Output::OutputClear::Fn",

		capability:"output.clear",

		context:Context::Enum::ApplicationHandle,

		contract:Contract::Notification(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::OutputCreate,

		args:&[ArgSpec::Struct {
			name:"channel",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::String,

			required:false,
		}],

		result_layout:"{ channelName: string }",

		target:"IPC::WindServiceHandlers::Editor::Output::OutputCreate::Fn",

		capability:"output.create",

		context:Context::Enum::ApplicationHandle,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::OutputDispose,

		args:&[ArgSpec::Struct {
			name:"channel",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::String,

			required:false,
		}],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Editor::Output::OutputDispose::Fn",

		capability:"output.dispose",

		context:Context::Enum::ApplicationHandle,

		contract:Contract::Notification(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::OutputReplace,

		args:&[
			ArgSpec::Struct {
				name:"channel",

				source:ArgSource::Enum::Positional(0),

				kind:ArgKind::Enum::String,

				required:false,
			},

			ArgSpec::Struct {
				name:"text",

				source:ArgSource::Enum::Positional(1),

				kind:ArgKind::Enum::String,

				required:false,
			},
		],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Editor::Output::OutputReplace::Fn",

		capability:"output.replace",

		context:Context::Enum::ApplicationHandle,

		contract:Contract::Notification(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::OutputShow,

		args:&[ArgSpec::Struct {
			name:"channel",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::String,

			required:false,
		}],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Editor::Output::OutputShow::Fn",

		capability:"output.show",

		context:Context::Enum::ApplicationHandle,

		contract:Contract::Notification(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::ProcessGetArch,

		args:&[],

		result_layout:"string: \"x64\" | \"arm64\" | \"ia32\"",

		target:"IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Fn",

		capability:"process.getArch",

		context:Context::Enum::Detached,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::ProcessGetCPUInfo,

		args:&[],

		result_layout:"single-entry os.cpus() array [{ model, speed, times: { user, nice, sys, idle, irq } }]",

		target:"IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Fn",

		capability:"process.getCpuInfo",

		context:Context::Enum::Detached,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::ProcessGetExecPath,

		args:&[],

		result_layout:"string (current executable path, empty when unavailable)",

		target:"IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Fn",

		capability:"process.getExecPath",

		context:Context::Enum::Detached,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::ProcessGetMemoryInfo,

		args:&[],

		result_layout:"{ workingSetSize, peakWorkingSetSize, privateBytes, sharedBytes } in kilobytes",

		target:"IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Fn",

		capability:"process.getMemoryInfo",

		context:Context::Enum::Detached,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::ProcessGetPID,

		args:&[],

		result_layout:"number (current process id)",

		target:"IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Fn",

		capability:"process.getPid",

		context:Context::Enum::Detached,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::ProcessGetPlatform,

		args:&[],

		result_layout:"string: \"win32\" | \"darwin\" | \"linux\"",

		target:"IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Fn",

		capability:"process.getPlatform",

		context:Context::Enum::Detached,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::ProgressBegin,

		args:&[
			ArgSpec::Struct {
				name:"location",

				source:ArgSource::Enum::Positional(0),

				kind:ArgKind::Enum::String,

				required:false,
			},

			ArgSpec::Struct {
				name:"title",

				source:ArgSource::Enum::Positional(1),

				kind:ArgKind::Enum::String,

				required:false,
			},

			ArgSpec::Struct {
				name:"cancellable",

				source:ArgSource::Enum::Positional(2),

				kind:ArgKind::Enum::Bool,

				required:false,
			},
		],

		result_layout:"minted progress id string",

		target:"IPC::WindServiceHandlers::Editor::UI::Progress::ProgressBegin::Fn",

		capability:"progress.begin",

		context:Context::Enum::ApplicationHandle,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::ProgressEnd,

		args:&[ArgSpec::Struct {
			name:"id",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::String,

			required:false,
		}],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Editor::UI::Progress::ProgressEnd::Fn",

		capability:"progress.end",

		context:Context::Enum::ApplicationHandle,

		contract:Contract::Notification(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::SCMGetSourceControls,

		args:&[],

		result_layout:"JSON array of registered SCM providers",

		target:"IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Fn",

		capability:"scm.getSourceControls",

		context:Context::Enum::Runtime,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::SCMSetActiveProvider,

		args:&[ArgSpec::Struct {
			name:"handle",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::Number,

			required:false,
		}],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Fn",

		capability:"scm.setActiveProvider",

		context:Context::Enum::Runtime,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::SearchCancel,

		args:&[ArgSpec::Struct {
			name:"search id",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::JSON,

			required:false,
		}],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Editor::Search::SearchRouter::route",

		capability:"search.cancel",

		context:Context::Enum::Runtime,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::SearchClearCache,

		args:&[],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Editor::Search::SearchRouter::route",

		capability:"search.clearCache",

		context:Context::Enum::Detached,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::SearchFileSearch,

		args:&[ArgSpec::Struct {
			name:"include pattern",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::JSON,

			required:true,
		}],

		result_layout:"string[] of matching URIs",

		target:"IPC::WindServiceHandlers::Editor::Search::FindFiles::Fn",

		capability:"search.fileSearch",

		context:Context::Enum::Runtime,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::SearchFindFiles,

		args:&[ArgSpec::Struct {
			name:"include pattern",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::JSON,

			required:true,
		}],

		result_layout:"string[] of matching URIs",

		target:"IPC::WindServiceHandlers::Editor::Search::FindFiles::Fn",

		capability:"search.findFiles",

		context:Context::Enum::Runtime,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::SearchFindInFiles,

		args:&[ArgSpec::Struct {
			name:"query or pattern",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::JSON,

			required:true,
		}],

		result_layout:"search result JSON (provider shape), or [] when cancelled",

		target:"IPC::WindServiceHandlers::Editor::Search::FindInFiles::Fn::Fn",

		capability:"search.findInFiles",

		context:Context::Enum::Runtime,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::SearchOnDidChangeResult,

		args:&[],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Editor::Search::SearchRouter::route",

		capability:"search.onDidChangeResult",

		context:Context::Enum::Detached,

		contract:Contract::Event(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::SearchSearchFile,

		args:&[ArgSpec::Struct {
			name:"include pattern",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::JSON,

			required:true,
		}],

		result_layout:"string[] of matching URIs",

		target:"IPC::WindServiceHandlers::Editor::Search::FindFiles::Fn",

		capability:"search.searchFile",

		context:Context::Enum::Runtime,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::SearchSearchText,

		args:&[ArgSpec::Struct {
			name:"query or pattern",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::JSON,

			required:true,
		}],

		result_layout:"search result JSON (provider shape), or [] when cancelled",

		target:"IPC::WindServiceHandlers::Editor::Search::FindInFiles::Fn::Fn",

		capability:"search.searchText",

		context:Context::Enum::Runtime,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::SearchTextSearch,

		args:&[ArgSpec::Struct {
			name:"query or pattern",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::JSON,

			required:true,
		}],

		result_layout:"search result JSON (provider shape), or [] when cancelled",

		target:"IPC::WindServiceHandlers::Editor::Search::FindInFiles::Fn::Fn",

		capability:"search.textSearch",

		context:Context::Enum::Runtime,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::StorageClose,

		args:&[],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Editor::Storage::Router::route",

		capability:"storage.close",

		context:Context::Enum::Detached,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::StorageDelete,

		args:&[ArgSpec::Struct {
			name:"storage key",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::String,

			required:true,
		}],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Editor::Storage::StorageDelete::Fn",

		capability:"storage.delete",

		context:Context::Enum::Runtime,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::StorageGet,

		args:&[ArgSpec::Struct {
			name:"storage key",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::String,

			required:true,
		}],

		result_layout:"JSON value or null when the key is missing",

		target:"IPC::WindServiceHandlers::Editor::Storage::StorageGet::Fn",

		capability:"storage.get",

		context:Context::Enum::Runtime,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::StorageGetItems,

		args:&[ArgSpec::Struct {
			name:"request",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::JSON,

			required:false,
		}],

		result_layout:"array of [key, value] tuples",

		target:"IPC::WindServiceHandlers::Editor::Storage::StorageGetItems::Fn",

		capability:"storage.getItems",

		context:Context::Enum::Runtime,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::StorageIsUsed,

		args:&[ArgSpec::Struct {
			name:"request",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::JSON,

			required:false,
		}],

		result_layout:"boolean",

		target:"IPC::WindServiceHandlers::Editor::Storage::StorageIsUsed::Fn::Fn",

		capability:"storage.isUsed",

		context:Context::Enum::Runtime,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::StorageKeys,

		args:&[],

		result_layout:"string[] of global storage keys",

		target:"IPC::WindServiceHandlers::Editor::Storage::StorageKeys::Fn",

		capability:"storage.keys",

		context:Context::Enum::Runtime,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::StorageLogStorage,

		args:&[ArgSpec::Struct {
			name:"payload",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::JSON,

			required:false,
		}],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Editor::Storage::Router::route",

		capability:"storage.logStorage",

		context:Context::Enum::Detached,

		contract:Contract::Notification(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::StorageOnDidChangeItems,

		args:&[ArgSpec::Struct {
			name:"payload",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::JSON,

			required:false,
		}],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Editor::Storage::Router::route",

		capability:"storage.onDidChangeItems",

		context:Context::Enum::Detached,

		contract:Contract::Event(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::StorageOptimize,

		args:&[],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Editor::Storage::Router::route",

		capability:"storage.optimize",

		context:Context::Enum::RuntimeAndHandle,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::StorageSet,

		args:&[
			ArgSpec::Struct {
				name:"storage key",

				source:ArgSource::Enum::Positional(0),

				kind:ArgKind::Enum::String,

				required:true,
			},

			ArgSpec::Struct {
				name:"storage value",

				source:ArgSource::Enum::Positional(1),

				kind:ArgKind::Enum::JSON,

				required:true,
			},
		],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Editor::Storage::StorageSet::Fn",

		capability:"storage.set",

		context:Context::Enum::Runtime,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::StorageUpdateItems,

		args:&[ArgSpec::Struct {
			name:"request",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::JSON,

			required:false,
		}],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Editor::Storage::StorageUpdateItems::Fn",

		capability:"storage.updateItems",

		context:Context::Enum::Runtime,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::TasksExecuteTask,

		args:&[ArgSpec::Struct {
			name:"task",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::JSON,

			required:false,
		}],

		result_layout:"task execution JSON (local spawn result or provider response)",

		target:"Track::Effect::CreateEffectForRequest::Task::RouteCommand::Fn",

		capability:"tasks.executeTask",

		context:Context::Enum::Runtime,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::TasksGetTaskExecution,

		args:&[ArgSpec::Struct {
			name:"request",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::JSON,

			required:false,
		}],

		result_layout:"stored task execution JSON, or null",

		target:"Track::Effect::CreateEffectForRequest::Task::RouteCommand::Fn",

		capability:"tasks.getTaskExecution",

		context:Context::Enum::Runtime,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::TasksGetTasks,

		args:&[ArgSpec::Struct {
			name:"filter",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::JSON,

			required:false,
		}],

		result_layout:"task[] from the registered task providers (stable `_id` per task)",

		target:"Track::Effect::CreateEffectForRequest::Task::RouteCommand::Fn",

		capability:"tasks.getTasks",

		context:Context::Enum::Runtime,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::TerminalCreate,

		args:&[ArgSpec::Struct {
			name:"options",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::JSON,

			required:false,
		}],

		result_layout:"provider terminal response JSON",

		target:"IPC::WindServiceHandlers::Native::Terminal::Session::TerminalCreate::Fn",

		capability:"terminal.create",

		context:Context::Enum::Runtime,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::TerminalDispose,

		args:&[ArgSpec::Struct {
			name:"terminal_id",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::Number,

			required:false,
		}],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Native::Terminal::Session::TerminalDispose::Fn",

		capability:"terminal.dispose",

		context:Context::Enum::Runtime,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::TerminalHide,

		args:&[ArgSpec::Struct {
			name:"terminal_id",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::Number,

			required:false,
		}],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Native::Terminal::Session::TerminalHide::Fn",

		capability:"terminal.hide",

		context:Context::Enum::Runtime,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::TerminalSendText,

		args:&[
			ArgSpec::Struct {
				name:"terminal_id",

				source:ArgSource::Enum::Positional(0),

				kind:ArgKind::Enum::Number,

				required:false,
			},

			ArgSpec::Struct {
				name:"text",

				source:ArgSource::Enum::Positional(1),

				kind:ArgKind::Enum::String,

				required:false,
			},
		],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Native::Terminal::Session::TerminalSendText::Fn",

		capability:"terminal.sendText",

		context:Context::Enum::Runtime,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::TerminalShow,

		args:&[
			ArgSpec::Struct {
				name:"terminal_id",

				source:ArgSource::Enum::Positional(0),

				kind:ArgKind::Enum::Number,

				required:false,
			},

			ArgSpec::Struct {
				name:"preserve_focus",

				source:ArgSource::Enum::Positional(1),

				kind:ArgKind::Enum::Bool,

				required:false,
			},
		],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Native::Terminal::Session::TerminalShow::Fn",

		capability:"terminal.show",

		context:Context::Enum::Runtime,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::ThemesGetActive,

		args:&[],

		result_layout:"{ id, kind, label, semanticHighlighting, type }",

		target:"IPC::WindServiceHandlers::Editor::UI::Themes::ThemesGetActive::Fn",

		capability:"themes.getActive",

		context:Context::Enum::Runtime,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::ThemesList,

		args:&[],

		result_layout:"array of built-in theme entries [{ id, label, kind }]",

		target:"IPC::WindServiceHandlers::Editor::UI::Themes::ThemesList::Fn",

		capability:"themes.list",

		context:Context::Enum::Runtime,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::ThemesSet,

		args:&[ArgSpec::Struct {
			name:"themeID",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::String,

			required:true,
		}],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Editor::UI::Themes::ThemesSet::Fn",

		capability:"themes.set",

		context:Context::Enum::Runtime,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::WindowGetActiveWindowCount,

		args:&[],

		result_layout:"number (always 1)",

		target:"IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Fn",

		capability:"window.getActiveWindowCount",

		context:Context::Enum::Detached,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::WindowSetTitle,

		args:&[ArgSpec::Struct {
			name:"title",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::String,

			required:false,
		}],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Fn",

		capability:"window.setTitle",

		context:Context::Enum::ApplicationHandle,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::WorkbenchGetConfiguration,

		args:&[],

		result_layout:"merged workbench configuration JSON",

		target:"IPC::WindServiceHandlers::Editor::Configuration::Workbench::Fn",

		capability:"workbench.getConfiguration",

		context:Context::Enum::Runtime,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::WorkingCopyGetAllDirty,

		args:&[],

		result_layout:"string[] of dirty working-copy URIs",

		target:"IPC::WindServiceHandlers::Editor::UI::WorkingCopy::WorkingCopyGetAllDirty::Fn",

		capability:"workingCopy.getAllDirty",

		context:Context::Enum::Runtime,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::WorkingCopyGetDirtyCount,

		args:&[],

		result_layout:"number of dirty working copies",

		target:"IPC::WindServiceHandlers::Editor::UI::WorkingCopy::WorkingCopyGetDirtyCount::Fn",

		capability:"workingCopy.getDirtyCount",

		context:Context::Enum::Runtime,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::WorkingCopyIsDirty,

		args:&[ArgSpec::Struct {
			name:"uri",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::String,

			required:false,
		}],

		result_layout:"boolean (true when the URI is marked dirty)",

		target:"IPC::WindServiceHandlers::Editor::UI::WorkingCopy::WorkingCopyIsDirty::Fn",

		capability:"workingCopy.isDirty",

		context:Context::Enum::Runtime,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::WorkingCopySetDirty,

		args:&[
			ArgSpec::Struct {
				name:"uri",

				source:ArgSource::Enum::Positional(0),

				kind:ArgKind::Enum::String,

				required:false,
			},

			ArgSpec::Struct {
				name:"dirty",

				source:ArgSource::Enum::Positional(1),

				kind:ArgKind::Enum::JSON,

				required:false,
			},
		],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Editor::UI::WorkingCopy::WorkingCopySetDirty::Fn",

		capability:"workingCopy.setDirty",

		context:Context::Enum::Runtime,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::WorkSpacesAddFolder,

		args:&[
			ArgSpec::Struct {
				name:"folder uri",

				source:ArgSource::Enum::Positional(0),

				kind:ArgKind::Enum::String,

				required:true,
			},

			ArgSpec::Struct {
				name:"folder name",

				source:ArgSource::Enum::Positional(1),

				kind:ArgKind::Enum::JSON,

				required:false,
			},
		],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Editor::UI::Workspaces::WorkSpacesAddFolder::Fn",

		capability:"workspaces.addFolder",

		context:Context::Enum::Runtime,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::WorkSpacesAddRecentlyOpened,

		args:&[ArgSpec::Struct {
			name:"entries",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::JSON,

			required:false,
		}],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Editor::Workspaces::WorkSpacesRouter::route",

		capability:"workspaces.addRecentlyOpened",

		context:Context::Enum::RuntimeAndHandle,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::WorkSpacesAddWorkSpaceFolders,

		args:&[
			ArgSpec::Struct {
				name:"folder uri",

				source:ArgSource::Enum::Positional(0),

				kind:ArgKind::Enum::String,

				required:true,
			},

			ArgSpec::Struct {
				name:"folder name",

				source:ArgSource::Enum::Positional(1),

				kind:ArgKind::Enum::JSON,

				required:false,
			},
		],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Editor::UI::Workspaces::WorkSpacesAddFolder::Fn",

		capability:"workspaces.addWorkSpaceFolders",

		context:Context::Enum::Runtime,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::WorkSpacesClearRecentlyOpened,

		args:&[],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Editor::Workspaces::WorkSpacesRouter::route",

		capability:"workspaces.clearRecentlyOpened",

		context:Context::Enum::RuntimeAndHandle,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::WorkSpacesCreateUntitledWorkSpace,

		args:&[],

		result_layout:"{ configPath, id }",

		target:"IPC::WindServiceHandlers::Editor::Workspaces::WorkSpacesRouter::route",

		capability:"workspaces.createUntitledWorkspace",

		context:Context::Enum::RuntimeAndHandle,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::WorkSpacesDeleteUntitledWorkSpace,

		args:&[ArgSpec::Struct {
			name:"target",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::JSON,

			required:false,
		}],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Editor::Workspaces::WorkSpacesRouter::route",

		capability:"workspaces.deleteUntitledWorkspace",

		context:Context::Enum::RuntimeAndHandle,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::WorkSpacesEnterWorkSpace,

		args:&[ArgSpec::Struct {
			name:"target",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::JSON,

			required:false,
		}],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Editor::Workspaces::WorkSpacesRouter::route",

		capability:"workspaces.enterWorkspace",

		context:Context::Enum::RuntimeAndHandle,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::WorkSpacesGetDirtyWorkSpaces,

		args:&[],

		result_layout:"string[] of dirty working-copy URIs",

		target:"IPC::WindServiceHandlers::Editor::Workspaces::WorkSpacesRouter::route",

		capability:"workspaces.getDirtyWorkspaces",

		context:Context::Enum::RuntimeAndHandle,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::WorkSpacesGetFolders,

		args:&[],

		result_layout:"[ { index, name, uri }, ... ]",

		target:"IPC::WindServiceHandlers::Editor::UI::Workspaces::WorkSpacesGetFolders::Fn",

		capability:"workspaces.getFolders",

		context:Context::Enum::Runtime,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::WorkSpacesGetName,

		args:&[],

		result_layout:"string or null when there is no folder",

		target:"IPC::WindServiceHandlers::Editor::UI::Workspaces::WorkSpacesGetName::Fn",

		capability:"workspaces.getName",

		context:Context::Enum::Runtime,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::WorkSpacesGetRecentlyOpened,

		args:&[],

		result_layout:"{ \"files\": array, \"workspaces\": array }",

		target:"IPC::WindServiceHandlers::Shared::Utilities::Path::RecentlyOpened::Read::Fn",

		capability:"workspaces.getRecentlyOpened",

		context:Context::Enum::Detached,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::WorkspacesGetWorkSpaceName,

		args:&[],

		result_layout:"string label of the first workspace folder (empty string when none)",

		target:"IPC::WindServiceHandlers::Workspace::Navigation::Label::LabelGetWorkSpace::Fn",

		capability:"workspaces.getWorkSpaceName",

		context:Context::Enum::Runtime,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::WorkSpacesGetWorkSpace,

		args:&[],

		result_layout:"[ { index, name, uri }, ... ]",

		target:"IPC::WindServiceHandlers::Editor::UI::Workspaces::WorkSpacesGetFolders::Fn",

		capability:"workspaces.getWorkspace",

		context:Context::Enum::Runtime,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::WorkSpacesGetWorkSpaceFolders,

		args:&[],

		result_layout:"[ { index, name, uri }, ... ]",

		target:"IPC::WindServiceHandlers::Editor::UI::Workspaces::WorkSpacesGetFolders::Fn",

		capability:"workspaces.getWorkspaceFolders",

		context:Context::Enum::Runtime,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::WorkSpacesGetWorkSpaceIdentifier,

		args:&[],

		result_layout:"{ id, configPath, uri } or null when there is no folder",

		target:"IPC::WindServiceHandlers::Editor::Workspaces::WorkSpacesRouter::route",

		capability:"workspaces.getWorkspaceIdentifier",

		context:Context::Enum::RuntimeAndHandle,

		contract:Contract::ReadOnlyRequest(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::WorkSpacesRemoveFolder,

		args:&[ArgSpec::Struct {
			name:"folder uri",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::String,

			required:true,
		}],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Editor::UI::Workspaces::WorkSpacesRemoveFolder::Fn",

		capability:"workspaces.removeFolder",

		context:Context::Enum::Runtime,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::WorkSpacesRemoveRecentlyOpened,

		args:&[ArgSpec::Struct {
			name:"uri",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::JSON,

			required:false,
		}],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Editor::Workspaces::WorkSpacesRouter::route",

		capability:"workspaces.removeRecentlyOpened",

		context:Context::Enum::RuntimeAndHandle,

		contract:Contract::Request(),
	},

	Row::Struct {

		channel:Common::IPC::Channel::Enum::WorkSpacesRemoveWorkSpaceFolders,

		args:&[ArgSpec::Struct {
			name:"folder uri",

			source:ArgSource::Enum::Positional(0),

			kind:ArgKind::Enum::String,

			required:true,
		}],

		result_layout:"null",

		target:"IPC::WindServiceHandlers::Editor::UI::Workspaces::WorkSpacesRemoveFolder::Fn",

		capability:"workspaces.removeWorkSpaceFolders",

		context:Context::Enum::Runtime,

		contract:Contract::Request(),
	},
];
