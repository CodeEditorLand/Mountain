//! # LibraryMountain::IPC::CommandRuntime::Decode::Fn: decode a wire and arguments into a typed command
//!
//! ## Contract
//!
//! - `Fn::<S>(wire, arguments)` is the slice-parameterised entry: it delegates
//!   to `S::Decode`, the private slice decoder `File` (12 `file:*` rows) or
//!   `Domain` (158 non-file rows). `Ok(None)` means the wire is not in the
//!   slice's descriptor table.
//! - `File(wire, arguments)` looks up the descriptor in the file slice table
//!   and validates every declared argument in descriptor order; path and string
//!   arguments are collected in declaration order (`source` then `target` for
//!   the two-path commands), `Content` decodes to bytes and an optional `Bool`
//!   flag decodes to `false` when absent or non-boolean.
//! - `Domain(wire, arguments)` first offers the wire to `Decode::Remaining` (56
//!   rows whose handlers own their coercers and error strings); a
//!   `Some(command)` result is validated under `ReactorCodecs` and returned,
//!   `None` continues to the descriptor-driven match of the remaining 99 rows.
//!   Named, polymorphic slots decode through the shared `DecodeArg` and are
//!   defaulted exactly as the native handlers read them (`PayloadOf` ->
//!   `Value::Null`, `TextOf` -> `""`, `U64Of` -> `0`, `FlagOf` -> `false`,
//!   `F64Of` -> `0.0`, `ActionsOf` -> `[]`, `ArrayOf` -> `[]`, `BoolOrTrueOf`
//!   -> `true` unless boolean, and the handler-error `RequiredTextOf` /
//!   `RequiredIDOf`).
//! - Under `ReactorCodecs`, after the manual decode succeeds the raw arguments
//!   are validated by `Decode::Validate::Fn` (the schema-derived descriptor
//!   codec in decode-compatible mode); a codec failure is returned as
//!   `Err(CodecError::to_string())` and no command is produced. Manual decode
//!   errors are returned unchanged before validation runs, and without
//!   `ReactorCodecs` no validation call is compiled.
//!
//! ## Limits
//!
//! - Only the channel variants in each slice's descriptor table are mapped to
//!   typed commands; any other channel returns `Ok(None)`.
//! - The domain decoder reports malformed declared arguments with its own typed
//!   strings (`Missing <name>`, `Argument <name> must be a <kind>`) except for
//!   terminal ids, working-copy URIs and the `Remaining` rows, which reproduce
//!   the handler's own error strings.

/// Decodes `Wire` and `Arguments` into the typed command of slice `S`.
///
/// # Errors
///
/// Returns `Err(String)` when a required argument is missing or an argument
/// fails validation; returns `Ok(None)` when the wire is not one of slice `S`'s
/// descriptor-backed commands.
pub fn Fn<S: Slice::Trait>(
	Wire: &str,

	Arguments: &[Value],
) -> Result<Option<S::Command>, String> {
	S::Decode(Wire, Arguments)
}

#[cfg(feature = "ReactorCommands")]
pub(in crate::IPC::CommandRuntime) fn File(
	Wire: &str,

	Arguments: &[Value],
) -> Result<Option<Command::File::Enum>, String> {
	let Some(Descriptor) = Slice::Enum::File.Find(Wire) else {
		return Ok(None);
	};

	let mut Texts: Vec<String> = Vec::new();

	let mut Content: Option<Vec<u8>> = None;

	let mut Flag: Option<bool> = None;

	for Spec in Descriptor.args {
		let Raw = Argument::Fn(Spec, Arguments);

		let Some(Raw) = Raw else {
			if Spec.required {
				return Err(format!("Missing {}", Spec.name));
			}

			continue;
		};

		match DecodeArg::Fn(Spec, Raw)? {
			DecodedValue::Enum::Text(Decoded) => {
				if Spec.kind == ArgKind::ArgumentKind::Path
					|| Spec.kind == ArgKind::ArgumentKind::String
				{
					Texts.push(Decoded);
				}
			},

			DecodedValue::Enum::Bytes(Decoded) => {
				Content = Some(Decoded);
			},

			DecodedValue::Enum::Bool(Decoded) => {
				Flag = Some(Decoded);
			},

			DecodedValue::Enum::JSON(_) | DecodedValue::Enum::Number(_) => {},
		}
	}

	let mut Texts = Texts.into_iter();

	let Path = Texts.next().unwrap_or_default();

	let Target = Texts.next().unwrap_or_default();

	let Decoded = match Descriptor.channel {
		Channel::Enum::FileReadFile => {
			Some(Command::File::ReadFile { path: Path })
		},

		Channel::Enum::FileStat => Some(Command::File::Stat { path: Path }),

		Channel::Enum::FileReaddir => {
			Some(Command::File::ReadDir { path: Path })
		},

		Channel::Enum::FileExists => Some(Command::File::Exists { path: Path }),

		Channel::Enum::FileRealpath => {
			Some(Command::File::Realpath { path: Path })
		},

		Channel::Enum::FileWriteFile => {
			Some(Command::File::WriteFile {
				path: Path,

				content: Content.unwrap_or_default(),

				external: Arguments
					.first()
					.and_then(|Argument| Argument.get("external"))
					.and_then(Value::as_str)
					.map(str::to_string),
			})
		},

		Channel::Enum::FileDelete => {
			Some(Command::File::Delete {
				path: Path,

				recursive: Flag.unwrap_or(false),
			})
		},

		Channel::Enum::FileRename => {
			Some(Command::File::Rename { source: Path, target: Target })
		},

		Channel::Enum::FileMove => {
			Some(Command::File::Move { source: Path, target: Target })
		},

		Channel::Enum::FileMkdir => Some(Command::File::Mkdir { path: Path }),

		Channel::Enum::FileCopy => {
			Some(Command::File::Copy { source: Path, target: Target })
		},

		Channel::Enum::FileCloneFile => {
			Some(Command::File::CloneFile { source: Path, target: Target })
		},

		_ => None,
	};

	let Some(Decoded) = Decoded else {
		return Ok(None);
	};

	#[cfg(feature = "ReactorCodecs")]
	super::Validate::Fn(Wire, Arguments).map_err(|Error| Error.to_string())?;

	Ok(Some(Decoded))
}

#[cfg(feature = "ReactorDomainCommands")]
pub(in crate::IPC::CommandRuntime) fn Domain(
	Wire: &str,

	Arguments: &[Value],
) -> Result<Option<Command::Domain::Enum>, String> {
	if let Some(Decoded) = super::Remaining::Decode(Wire, Arguments)? {
		#[cfg(feature = "ReactorCodecs")]
		super::Validate::Fn(Wire, Arguments)
			.map_err(|Error| Error.to_string())?;

		return Ok(Some(Decoded));
	}

	let Some(Descriptor) = Slice::Enum::Domain.Find(Wire) else {
		return Ok(None);
	};

	let mut Values: Vec<DecodedValue::Enum> = Vec::new();

	for Spec in Descriptor.args {
		let Raw = Argument::Fn(Spec, Arguments);

		let Some(Raw) = Raw else {
			if Spec.required {
				return Err(format!("Missing {}", Spec.name));
			}

			continue;
		};

		Values.push(DecodeArg::Fn(Spec, Raw)?);
	}

	let mut Values = Values.into_iter();

	let Decoded = match Descriptor.channel {
		Channel::Enum::CommandsGetAll => Some(Command::Domain::CommandsGetAll),

		Channel::Enum::CommandsGetCommands => {
			Some(Command::Domain::CommandsGetCommands)
		},

		Channel::Enum::ConfigurationGet => {
			Some(Command::Domain::ConfigurationGet {
				key: PayloadOf(Values.next()),
			})
		},

		Channel::Enum::ConfigurationGetValue => {
			Some(Command::Domain::ConfigurationGetValue {
				key: PayloadOf(Values.next()),
			})
		},

		Channel::Enum::ConfigurationInspect => {
			Some(Command::Domain::ConfigurationInspect {
				key: PayloadOf(Values.next()),

				overrides: PayloadOf(Values.next()),
			})
		},

		Channel::Enum::ConfigurationLookup => {
			Some(Command::Domain::ConfigurationLookup {
				key: PayloadOf(Values.next()),
			})
		},

		Channel::Enum::ConfigurationOnDidChange => {
			Some(Command::Domain::ConfigurationOnDidChange)
		},

		Channel::Enum::ConfigurationUpdate => {
			Some(Command::Domain::ConfigurationUpdate {
				key: TextOf(Values.next()),

				value: PayloadOf(Values.next()),
			})
		},

		Channel::Enum::ConfigurationUpdateValue => {
			Some(Command::Domain::ConfigurationUpdateValue {
				key: TextOf(Values.next()),

				value: PayloadOf(Values.next()),
			})
		},

		Channel::Enum::DebugAddBreakpoints => {
			Some(Command::Domain::DebugAddBreakpoints {
				breakpoints: ArrayOf(Values.next()),
			})
		},

		Channel::Enum::DebugGetBreakpoints => {
			Some(Command::Domain::DebugGetBreakpoints)
		},

		Channel::Enum::DebugRemoveBreakpoints => {
			Some(Command::Domain::DebugRemoveBreakpoints {
				breakpoints: ArrayOf(Values.next()),
			})
		},

		Channel::Enum::EnvironmentGet => {
			Some(Command::Domain::EnvironmentGet { key: TextOf(Values.next()) })
		},

		Channel::Enum::LocalPTYAcknowledgeDataEvent => {
			Some(Command::Domain::LocalPTYAcknowledgeDataEvent)
		},

		Channel::Enum::LocalPTYCreateProcess => {
			Some(Command::Domain::LocalPTYCreateProcess {
				arguments: Arguments.to_vec(),
			})
		},

		Channel::Enum::LocalPTYDispose => {
			Some(Command::Domain::LocalPTYDispose {
				terminal_id: RequiredIDOf(
					Values.next(),
					"terminal:dispose requires terminal_id as first argument",
				)?,
			})
		},

		Channel::Enum::LocalPTYGetBackendOS => {
			Some(Command::Domain::LocalPTYGetBackendOS)
		},

		Channel::Enum::LocalPTYGetDefaultSystemShell => {
			Some(Command::Domain::LocalPTYGetDefaultSystemShell)
		},

		Channel::Enum::LocalPTYGetEnvironment => {
			Some(Command::Domain::LocalPTYGetEnvironment)
		},

		Channel::Enum::LocalPTYGetLatency => {
			Some(Command::Domain::LocalPTYGetLatency)
		},

		Channel::Enum::LocalPTYGetPerformanceMarks => {
			Some(Command::Domain::LocalPTYGetPerformanceMarks)
		},

		Channel::Enum::LocalPTYGetProfiles => {
			Some(Command::Domain::LocalPTYGetProfiles)
		},

		Channel::Enum::LocalPTYGetTerminalLayoutInfo => {
			Some(Command::Domain::LocalPTYGetTerminalLayoutInfo)
		},

		Channel::Enum::LocalPTYInput => {
			Some(Command::Domain::LocalPTYInput {
				terminal_id: RequiredIDOf(
					Values.next(),
					"terminal:sendText requires terminal_id as first argument",
				)?,

				text: TextOf(Values.next()),
			})
		},

		Channel::Enum::LocalPTYListProcesses => {
			Some(Command::Domain::LocalPTYListProcesses)
		},

		Channel::Enum::LocalPTYOrphanQuestionReply => {
			Some(Command::Domain::LocalPTYOrphanQuestionReply)
		},

		Channel::Enum::LocalPTYProcessBinary => {
			Some(Command::Domain::LocalPTYProcessBinary {
				terminal_id: RequiredIDOf(
					Values.next(),
					"terminal:sendText requires terminal_id as first argument",
				)?,

				text: TextOf(Values.next()),
			})
		},

		Channel::Enum::LocalPTYReduceConnectionGraceTime => {
			Some(Command::Domain::LocalPTYReduceConnectionGraceTime)
		},

		Channel::Enum::LocalPTYResize => {
			Some(Command::Domain::LocalPTYResize {
				arguments: Arguments.to_vec(),
			})
		},

		Channel::Enum::LocalPTYSerializeTerminalState => {
			Some(Command::Domain::LocalPTYSerializeTerminalState)
		},

		Channel::Enum::LocalPTYSetTerminalLayoutInfo => {
			Some(Command::Domain::LocalPTYSetTerminalLayoutInfo {
				payload: PayloadOf(Values.next()),
			})
		},

		Channel::Enum::LocalPTYShutdown => {
			Some(Command::Domain::LocalPTYShutdown {
				terminal_id: RequiredIDOf(
					Values.next(),
					"terminal:dispose requires terminal_id as first argument",
				)?,
			})
		},

		Channel::Enum::LocalPTYSpawn => {
			Some(Command::Domain::LocalPTYSpawn {
				options: PayloadOf(Values.next()),
			})
		},

		Channel::Enum::LocalPTYUpdateIcon => {
			Some(Command::Domain::LocalPTYUpdateIcon)
		},

		Channel::Enum::LocalPTYUpdateTitle => {
			Some(Command::Domain::LocalPTYUpdateTitle)
		},

		Channel::Enum::LocalPTYWrite => {
			Some(Command::Domain::LocalPTYWrite {
				terminal_id: RequiredIDOf(
					Values.next(),
					"terminal:sendText requires terminal_id as first argument",
				)?,

				text: TextOf(Values.next()),
			})
		},

		Channel::Enum::NotificationEndProgress => {
			Some(Command::Domain::NotificationEndProgress {
				id: TextOf(Values.next()),
			})
		},

		Channel::Enum::NotificationShow => {
			Some(Command::Domain::NotificationShow {
				message: TextOf(Values.next()),

				severity: TextOr(Values.next(), "info"),

				actions: ActionsOf(Values.next()),
			})
		},

		Channel::Enum::NotificationShowProgress => {
			Some(Command::Domain::NotificationShowProgress {
				title: TextOf(Values.next()),

				cancellable: FlagOf(Values.next()),
			})
		},

		Channel::Enum::NotificationUpdateProgress => {
			Some(Command::Domain::NotificationUpdateProgress {
				id: TextOf(Values.next()),

				increment: F64Of(Values.next()),

				message: TextOf(Values.next()),
			})
		},

		Channel::Enum::OutputAppendLine => {
			Some(Command::Domain::OutputAppendLine {
				channel: TextOf(Values.next()),

				text: TextOf(Values.next()),
			})
		},

		Channel::Enum::OutputClear => {
			Some(Command::Domain::OutputClear {
				channel: TextOf(Values.next()),
			})
		},

		Channel::Enum::OutputCreate => {
			Some(Command::Domain::OutputCreate {
				channel: TextOr(Values.next(), "Output"),
			})
		},

		Channel::Enum::OutputDispose => {
			Some(Command::Domain::OutputDispose {
				channel: TextOf(Values.next()),
			})
		},

		Channel::Enum::OutputReplace => {
			Some(Command::Domain::OutputReplace {
				channel: TextOf(Values.next()),

				text: TextOf(Values.next()),
			})
		},

		Channel::Enum::OutputShow => {
			Some(Command::Domain::OutputShow { channel: TextOf(Values.next()) })
		},

		Channel::Enum::ProgressBegin => {
			Some(Command::Domain::ProgressBegin {
				location: TextOr(Values.next(), "notification"),

				title: TextOf(Values.next()),

				cancellable: FlagOf(Values.next()),
			})
		},

		Channel::Enum::ProgressEnd => {
			Some(Command::Domain::ProgressEnd { id: TextOf(Values.next()) })
		},

		Channel::Enum::SCMGetSourceControls => {
			Some(Command::Domain::SCMGetSourceControls)
		},

		Channel::Enum::SCMSetActiveProvider => {
			Some(Command::Domain::SCMSetActiveProvider {
				handle: U64Of(Values.next()),
			})
		},

		Channel::Enum::SearchCancel => {
			Some(Command::Domain::SearchCancel {
				search_id: PayloadOf(Values.next()),
			})
		},

		Channel::Enum::SearchClearCache => {
			Some(Command::Domain::SearchClearCache)
		},

		Channel::Enum::SearchFileSearch => {
			Some(Command::Domain::SearchFileSearch {
				arguments: Arguments.to_vec(),
			})
		},

		Channel::Enum::SearchFindFiles => {
			Some(Command::Domain::SearchFindFiles {
				arguments: Arguments.to_vec(),
			})
		},

		Channel::Enum::SearchFindInFiles => {
			Some(Command::Domain::SearchFindInFiles {
				arguments: Arguments.to_vec(),
			})
		},

		Channel::Enum::SearchOnDidChangeResult => {
			Some(Command::Domain::SearchOnDidChangeResult)
		},

		Channel::Enum::SearchSearchFile => {
			Some(Command::Domain::SearchSearchFile {
				arguments: Arguments.to_vec(),
			})
		},

		Channel::Enum::SearchSearchText => {
			Some(Command::Domain::SearchSearchText {
				arguments: Arguments.to_vec(),
			})
		},

		Channel::Enum::SearchTextSearch => {
			Some(Command::Domain::SearchTextSearch {
				arguments: Arguments.to_vec(),
			})
		},

		Channel::Enum::StorageClose => Some(Command::Domain::StorageClose),

		Channel::Enum::StorageDelete => {
			Some(Command::Domain::StorageDelete { key: TextOf(Values.next()) })
		},

		Channel::Enum::StorageGet => {
			Some(Command::Domain::StorageGet { key: TextOf(Values.next()) })
		},

		Channel::Enum::StorageGetItems => {
			Some(Command::Domain::StorageGetItems {
				request: PayloadOf(Values.next()),
			})
		},

		Channel::Enum::StorageIsUsed => {
			Some(Command::Domain::StorageIsUsed {
				request: PayloadOf(Values.next()),
			})
		},

		Channel::Enum::StorageKeys => Some(Command::Domain::StorageKeys),

		Channel::Enum::StorageLogStorage => {
			Some(Command::Domain::StorageLogStorage {
				payload: PayloadOf(Values.next()),
			})
		},

		Channel::Enum::StorageOnDidChangeItems => {
			Some(Command::Domain::StorageOnDidChangeItems {
				payload: PayloadOf(Values.next()),
			})
		},

		Channel::Enum::StorageOptimize => {
			Some(Command::Domain::StorageOptimize)
		},

		Channel::Enum::StorageSet => {
			Some(Command::Domain::StorageSet {
				key: TextOf(Values.next()),

				value: PayloadOf(Values.next()),
			})
		},

		Channel::Enum::StorageUpdateItems => {
			Some(Command::Domain::StorageUpdateItems {
				request: PayloadOf(Values.next()),
			})
		},

		Channel::Enum::ProcessGetArch => Some(Command::Domain::ProcessGetArch),

		Channel::Enum::ProcessGetCPUInfo => {
			Some(Command::Domain::ProcessGetCPUInfo)
		},

		Channel::Enum::ProcessGetExecPath => {
			Some(Command::Domain::ProcessGetExecPath)
		},

		Channel::Enum::ProcessGetMemoryInfo => {
			Some(Command::Domain::ProcessGetMemoryInfo)
		},

		Channel::Enum::ProcessGetPID => Some(Command::Domain::ProcessGetPID),

		Channel::Enum::ProcessGetPlatform => {
			Some(Command::Domain::ProcessGetPlatform)
		},

		Channel::Enum::TerminalCreate => {
			Some(Command::Domain::TerminalCreate {
				options: PayloadOf(Values.next()),
			})
		},

		Channel::Enum::TerminalDispose => {
			Some(Command::Domain::TerminalDispose {
				terminal_id: RequiredIDOf(
					Values.next(),
					"terminal:dispose requires terminal_id as first argument",
				)?,
			})
		},

		Channel::Enum::TerminalHide => {
			Some(Command::Domain::TerminalHide {
				terminal_id: U64Of(Values.next()),
			})
		},

		Channel::Enum::TerminalSendText => {
			Some(Command::Domain::TerminalSendText {
				terminal_id: RequiredIDOf(
					Values.next(),
					"terminal:sendText requires terminal_id as first argument",
				)?,

				text: TextOf(Values.next()),
			})
		},

		Channel::Enum::TerminalShow => {
			Some(Command::Domain::TerminalShow {
				terminal_id: U64Of(Values.next()),

				preserve_focus: FlagOf(Values.next()),
			})
		},

		Channel::Enum::ThemesGetActive => {
			Some(Command::Domain::ThemesGetActive)
		},

		Channel::Enum::ThemesList => Some(Command::Domain::ThemesList),

		Channel::Enum::WindowGetActiveWindowCount => {
			Some(Command::Domain::WindowGetActiveWindowCount)
		},

		Channel::Enum::WindowSetTitle => {
			Some(Command::Domain::WindowSetTitle {
				title: TextOf(Values.next()),
			})
		},

		Channel::Enum::WorkbenchGetConfiguration => {
			Some(Command::Domain::WorkbenchGetConfiguration)
		},

		Channel::Enum::WorkingCopyGetAllDirty => {
			Some(Command::Domain::WorkingCopyGetAllDirty)
		},

		Channel::Enum::WorkingCopyGetDirtyCount => {
			Some(Command::Domain::WorkingCopyGetDirtyCount)
		},

		Channel::Enum::WorkingCopyIsDirty => {
			Some(Command::Domain::WorkingCopyIsDirty {
				uri: RequiredTextOf(
					Values.next(),
					"workingCopy:isDirty requires uri",
				)?,
			})
		},

		Channel::Enum::WorkingCopySetDirty => {
			Some(Command::Domain::WorkingCopySetDirty {
				uri: RequiredTextOf(
					Values.next(),
					"workingCopy:setDirty requires uri",
				)?,

				dirty: BoolOrTrueOf(Values.next()),
			})
		},

		Channel::Enum::WorkSpacesAddFolder => {
			Some(Command::Domain::WorkspacesAddFolder {
				uri: TextOf(Values.next()),

				name: PayloadOf(Values.next()),
			})
		},

		Channel::Enum::WorkSpacesAddWorkSpaceFolders => {
			Some(Command::Domain::WorkspacesAddWorkSpaceFolders {
				uri: TextOf(Values.next()),

				name: PayloadOf(Values.next()),
			})
		},

		Channel::Enum::WorkSpacesGetDirtyWorkSpaces => {
			Some(Command::Domain::WorkspacesGetDirtyWorkspaces)
		},

		Channel::Enum::WorkSpacesGetFolders => {
			Some(Command::Domain::WorkspacesGetFolders)
		},

		Channel::Enum::WorkSpacesGetName => {
			Some(Command::Domain::WorkspacesGetName)
		},

		Channel::Enum::WorkSpacesGetRecentlyOpened => {
			Some(Command::Domain::WorkspacesGetRecentlyOpened)
		},

		Channel::Enum::WorkspacesGetWorkSpaceName => {
			Some(Command::Domain::WorkspacesGetWorkSpaceName)
		},

		Channel::Enum::WorkSpacesGetWorkSpace => {
			Some(Command::Domain::WorkspacesGetWorkspace)
		},

		Channel::Enum::WorkSpacesGetWorkSpaceFolders => {
			Some(Command::Domain::WorkspacesGetWorkspaceFolders)
		},

		Channel::Enum::WorkSpacesGetWorkSpaceIdentifier => {
			Some(Command::Domain::WorkspacesGetWorkspaceIdentifier)
		},

		Channel::Enum::WorkSpacesRemoveFolder => {
			Some(Command::Domain::WorkspacesRemoveFolder {
				uri: TextOf(Values.next()),
			})
		},

		Channel::Enum::WorkSpacesRemoveWorkSpaceFolders => {
			Some(Command::Domain::WorkspacesRemoveWorkSpaceFolders {
				uri: TextOf(Values.next()),
			})
		},

		_ => None,
	};

	let Some(Decoded) = Decoded else {
		return Ok(None);
	};

	#[cfg(feature = "ReactorCodecs")]
	super::Validate::Fn(Wire, Arguments).map_err(|Error| Error.to_string())?;

	Ok(Some(Decoded))
}

/// The decoded optional JSON payload, or `Value::Null` when absent.
#[cfg(feature = "ReactorDomainCommands")]
fn PayloadOf(Decoded: Option<DecodedValue::Enum>) -> Value {
	match Decoded {
		Some(DecodedValue::Enum::JSON(Payload)) => Payload,

		_ => Value::Null,
	}
}

/// The decoded text, or the empty string when absent.
#[cfg(feature = "ReactorDomainCommands")]
fn TextOf(Decoded: Option<DecodedValue::Enum>) -> String { TextOr(Decoded, "") }

/// The decoded text, or `Default` when absent.
#[cfg(feature = "ReactorDomainCommands")]
fn TextOr(Decoded: Option<DecodedValue::Enum>, Default: &str) -> String {
	match Decoded {
		Some(DecodedValue::Enum::Text(Text)) => Text,

		_ => Default.to_string(),
	}
}

/// The decoded unsigned integer, or `0` when absent or not representable.
#[cfg(feature = "ReactorDomainCommands")]
fn U64Of(Decoded: Option<DecodedValue::Enum>) -> u64 {
	match Decoded {
		Some(DecodedValue::Enum::Number(Number)) => {
			Number.as_u64().unwrap_or(0)
		},

		_ => 0,
	}
}

/// The decoded boolean flag, or `false` when absent.
#[cfg(feature = "ReactorDomainCommands")]
fn FlagOf(Decoded: Option<DecodedValue::Enum>) -> bool {
	match Decoded {
		Some(DecodedValue::Enum::Bool(Flag)) => Flag,

		_ => false,
	}
}

/// The decoded floating-point number, or `0.0` when absent or not a number.
#[cfg(feature = "ReactorDomainCommands")]
fn F64Of(Decoded: Option<DecodedValue::Enum>) -> f64 {
	match Decoded {
		Some(DecodedValue::Enum::Number(Number)) => {
			Number.as_f64().unwrap_or(0.0)
		},

		_ => 0.0,
	}
}

/// The decoded notification actions: absent or `null` becomes `[]`, every
/// other JSON value is carried verbatim like the handler's `ArgVal`.
#[cfg(feature = "ReactorDomainCommands")]
fn ActionsOf(Decoded: Option<DecodedValue::Enum>) -> Value {
	match Decoded {
		Some(DecodedValue::Enum::JSON(Payload)) if !Payload.is_null() => {
			Payload
		},

		_ => Value::Array(Vec::new()),
	}
}

/// The decoded breakpoint list: absent, `null` or a non-array becomes `[]`,
/// matching the router's `as_array().cloned().unwrap_or_default()`.
#[cfg(feature = "ReactorDomainCommands")]
fn ArrayOf(Decoded: Option<DecodedValue::Enum>) -> Value {
	match Decoded {
		Some(DecodedValue::Enum::JSON(Payload)) if Payload.is_array() => {
			Payload
		},

		_ => Value::Array(Vec::new()),
	}
}

/// The decoded boolean flag, or `true` unless the value is a JSON boolean,
/// matching the handler's `ArgBoolTrue`.
#[cfg(feature = "ReactorDomainCommands")]
fn BoolOrTrueOf(Decoded: Option<DecodedValue::Enum>) -> bool {
	match Decoded {
		Some(DecodedValue::Enum::JSON(Value::Bool(Flag))) => Flag,

		_ => true,
	}
}

/// The required text, or the handler's own error when the argument is absent
/// or not decoded as text.
#[cfg(feature = "ReactorDomainCommands")]
fn RequiredTextOf(
	Decoded: Option<DecodedValue::Enum>,

	Error: &'static str,
) -> Result<String, String> {
	match Decoded {
		Some(DecodedValue::Enum::Text(Text)) => Ok(Text),

		_ => Err(Error.to_string()),
	}
}

/// The required terminal id, or the handler's own missing-id error when the
/// argument is absent or not a `u64`.
#[cfg(feature = "ReactorDomainCommands")]
fn RequiredIDOf(
	Decoded: Option<DecodedValue::Enum>,

	Error: &'static str,
) -> Result<u64, String> {
	match Decoded {
		Some(DecodedValue::Enum::Number(Number)) => {
			Number.as_u64().ok_or_else(|| Error.to_string())
		},

		_ => Err(Error.to_string()),
	}
}

use serde_json::Value;
use Common::IPC::Channel;

use crate::IPC::CommandDescriptor::ArgKind;
use super::{
	super::{Command, Slice},
	Argument,
	DecodeArg,
	DecodedValue,
};
