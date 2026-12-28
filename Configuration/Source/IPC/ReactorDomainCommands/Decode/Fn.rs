//! # LibraryMountain::IPC::ReactorDomainCommands::Decode::Fn: decode a wire and arguments into a typed command
//!
//! ## Contract
//!
//! - `Fn(wire, arguments)` first offers the wire to `Remaining::Decode`: a
//!   `Some(command)` result is validated under `ReactorCodecs` and returned, a
//!   `None` result continues to the descriptor-driven match below, and an
//!   `Err(handler string)` is returned unchanged. The remaining 102 rows look
//!   up the descriptor and validate every declared argument in descriptor
//!   order; `Ok(None)` means the wire is unsupported.
//! - The declared arguments are collected in descriptor order; each channel
//!   variant is built from those decoded values:
//!   - the no-argument rows (`ConfigurationOnDidChange`, `SearchClearCache`,
//!     `SearchOnDidChangeResult`, `StorageClose`, `StorageKeys`,
//!     `StorageOptimize`, `WorkbenchGetConfiguration`, `WorkspacesGetFolders`,
//!     `WorkspacesGetWorkspaceFolders`, `WorkspacesGetWorkspace`,
//!     `WorkspacesGetName`, `WorkspacesGetWorkSpaceName`,
//!     `WorkspacesGetWorkspaceIdentifier`, `WorkspacesGetDirtyWorkspaces`,
//!     `WorkspacesGetRecentlyOpened`, the six `ProcessGet*` reads,
//!     `WindowGetActiveWindowCount`, the eleven detached `LocalPTY*` reads and
//!     acks, and `LocalPTYGetTerminalLayoutInfo`, `LocalPTYListProcesses` and
//!     `LocalPTYSerializeTerminalState`, plus `CommandsGetAll`,
//!     `CommandsGetCommands`, `DebugGetBreakpoints`, `SCMGetSourceControls`,
//!     `ThemesGetActive`, `ThemesList`, `WorkingCopyGetAllDirty` and
//!     `WorkingCopyGetDirtyCount`) take no arguments and ignore extras;
//!   - `EnvironmentGet { key }` reads the required string key;
//!   - `ConfigurationGet` / `ConfigurationGetValue` / `ConfigurationLookup`
//!     read the optional JSON key and default it to `Value::Null`;
//!   - `ConfigurationInspect { key, overrides }` reads the optional JSON key
//!     and overrides and defaults each to `Value::Null`;
//!   - `ConfigurationUpdate` / `ConfigurationUpdateValue` read the required
//!     string key and the required JSON value;
//!   - `StorageGet` / `StorageDelete` read the required string key;
//!   - `StorageSet { key, value }` reads the required string key and the
//!     required JSON value;
//!   - `StorageGetItems` / `StorageUpdateItems` / `StorageIsUsed` read the
//!     optional JSON request and default it to `Value::Null`;
//!   - `StorageLogStorage` / `StorageOnDidChangeItems` read the optional JSON
//!     payload and default it to `Value::Null`;
//!   - `WorkspacesAddFolder` / `WorkspacesAddWorkSpaceFolders` read the
//!     required string URI and the optional JSON name;
//!   - `WorkspacesRemoveFolder` / `WorkspacesRemoveWorkSpaceFolders` read the
//!     required string URI;
//!   - `SearchCancel` reads the optional JSON search id and defaults it to
//!     `Value::Null`;
//!   - `SearchFindFiles`, `SearchFileSearch`, `SearchSearchFile`,
//!     `SearchFindInFiles`, `SearchTextSearch` and `SearchSearchText` validate
//!     the required leading JSON slot and carry the full original positional
//!     argument vector verbatim so the native two-shape search handlers keep
//!     their exact acceptance rules.
//!   - `TerminalCreate` and `LocalPTYSpawn` read the optional JSON `options`
//!     (absent or `null` -> `Value::Null`); `LocalPTYSetTerminalLayoutInfo`
//!     reads the optional JSON `payload` the same way;
//!   - `TerminalSendText`, `LocalPTYInput`, `LocalPTYWrite` and
//!     `LocalPTYProcessBinary` read the required `u64` `terminal_id` (absent or
//!     not representable as `u64` -> the handler's `"terminal:sendText requires
//!     terminal_id as first argument"` error) and the optional string `text`
//!     (absent -> `""`);
//!   - `TerminalDispose`, `LocalPTYDispose` and `LocalPTYShutdown` read the
//!     required `u64` `terminal_id` (absent or not representable as `u64` ->
//!     the handler's `"terminal:dispose requires terminal_id as first
//!     argument"` error);
//!   - `TerminalHide` reads the optional `u64` `terminal_id` (absent or not
//!     representable as `u64` -> `0`); `TerminalShow` reads the optional `u64`
//!     `terminal_id` (same default `0`) and the optional bool `preserve_focus`
//!     (absent or non-bool -> `false`);
//!   - `LocalPTYCreateProcess` and `LocalPTYResize` validate the declared
//!     optional JSON slots and carry the full original positional argument
//!     vector verbatim (`arguments`) so the existing handlers keep their exact
//!     normalization and acceptance rules.
//!   - `OutputCreate` reads the optional string `channel` (default `"Output"`);
//!     `OutputAppendLine` / `OutputReplace` read the optional string `channel`
//!     and `text` (default `""`); `OutputClear`, `OutputDispose` and
//!     `OutputShow` read the optional string `channel` (default `""`).
//!   - `NotificationShow` reads the optional strings `message` (default `""`)
//!     and `severity` (default `"info"`) and the optional JSON `actions` (`[]`
//!     when absent or `null`, otherwise verbatim); `NotificationShowProgress`
//!     reads the optional string `title` and bool `cancellable` (default
//!     `false`); `NotificationUpdateProgress` reads the optional strings `id` /
//!     `message` (default `""`) and number `increment` (default `0.0`);
//!     `NotificationEndProgress` reads the optional string `id` (default `""`).
//!   - `ProgressBegin` reads the optional string `location` (default
//!     `"notification"`), optional string `title` and bool `cancellable`
//!     (default `false`); `ProgressEnd` reads the optional string `id`.
//!   - `WindowSetTitle` reads the optional string `title` (default `""`).
//!   - `DebugAddBreakpoints` and `DebugRemoveBreakpoints` read the optional
//!     JSON `breakpoints` value (`[]` when absent, `null` or not an array,
//!     matching the router's `as_array().cloned().unwrap_or_default()`);
//!     `SCMSetActiveProvider` reads the optional number `handle` (default `0`
//!     when absent or not representable as `u64`).
//!   - `WorkingCopyIsDirty` reads the optional string `uri`; a missing URI is
//!     reported with the handler's own `"workingCopy:isDirty requires uri"`
//!     error. `WorkingCopySetDirty` reads the optional string `uri` (same
//!     handler error `"workingCopy:setDirty requires uri"` when missing) and
//!     the optional JSON `dirty` flag, decoded as `true` unless it is a JSON
//!     boolean, matching the handler's `ArgBoolTrue`.
//! - Under `ReactorCodecs`, after the manual typed decode succeeds and a
//!   command has been built — by `Remaining::Decode` for the 59 rows it maps or
//!   by the descriptor-driven match below for the other 102 rows — the raw
//!   arguments are validated by `Decode::Validate::Fn` with the schema-derived
//!   `ReactorCodecs::DescriptorCodec` for the wire in decode-compatible mode
//!   (`Validate_Args_For_Decode`). A codec failure is returned as
//!   `Err(CodecError::to_string())` and no command is produced. Manual decode
//!   errors are returned unchanged before validation runs, and without
//!   `ReactorCodecs` no validation call is compiled.
//!
//! ## Limits
//!
//! - Only the channel variants in the descriptor table are mapped to typed
//!   commands; any other channel returns `Ok(None)`.
//! - Missing required arguments and malformed argument kinds are reported with
//!   this typed decoder's own strings (`Missing <name>`, `Argument <name> must
//!   be a <kind>`); handlers still own validation of the polymorphic JSON slots
//!   (`ConfigurationGet` key, `ConfigurationInspect` key/overrides, storage
//!   request objects, workspace name, search query shapes, the search id,
//!   terminal options/layout payloads and the createProcess/resize argument
//!   vectors). Terminal id arguments are the exception: a missing or non-`u64`
//!   id reproduces the existing handler's own error string. A present argument
//!   of the wrong JSON kind (for example a string id or non-string text) is
//!   refused by this typed decoder even where a native coercer would silently
//!   default it. The same applies to a present non-string `workingCopy` URI
//!   (the decoder answers `Argument uri must be a string` while the handler
//!   would answer its `requires uri` error) and to a present non-number
//!   `notification:updateProgress` increment (the handler would default it to
//!   `0.0`).
//! - Codec validation is a post-decode structural consistency gate over the
//!   declared arguments only. It never rewrites a manual decode error, never
//!   inspects extra trailing arguments, and adds no new rejections for the 161
//!   descriptor-backed domain wires (the 102 match rows plus the 59
//!   `Remaining::Decode` rows): every declared slot is `JSON`, `String`,
//!   `Number` or `Bool`, and the codec shapes equal the manual acceptance rules
//!   (optional booleans accept any value in decode-compatible mode, absent
//!   optional slots are skipped, `JSON` accepts every value including `null`).
//!   The 59 remaining rows declare only `String` and optional `JSON` positional
//!   slots — handler-lenient parameters such as `when`, context objects, URI
//!   arrays, `localPty` ids and signals, the `debug:asDebugSourceUri`
//!   source/session payloads, the wave-8 `git:*`/`tasks:*` payloads and the
//!   wave-9 `localPty` relay / workspace lifecycle payloads are relaxed to
//!   `JSON` — so their codec accepts every argument vector `Remaining::Decode`
//!   accepts. `ReactorCodecs::DescriptorCodec::For` now derives codecs from
//!   every compiled descriptor table: all 161 `ReactorDomainCommands` rows when
//!   `ReactorDomainCommands` is enabled (plus the twelve `ReactorCommands` file
//!   wires when `ReactorCommands` is also enabled). `Decode::Validate`
//!   delegates directly to that central table with no local fallback; see
//!   `Decode::Validate` for the per-kind compatibility argument.

/// Decodes a wire method string and its positional arguments into a typed
/// `Command`, driven by the descriptor table.
///
/// # Errors
///
/// Returns `Err(String)` when a required argument is missing or an argument
/// fails validation; returns `Ok(None)` when the wire is not one of the
/// descriptor-backed commands.
pub fn Fn(
	Wire:&str,

	Arguments:&[Value],
) -> Result<Option<Command::Enum>, String> {

	if let Some(Decoded) = super::super::Remaining::Decode(Wire, Arguments)? {
		#[cfg(feature = "ReactorCodecs")]
		super::Validate::Fn(Wire, Arguments)
			.map_err(|Error| Error.to_string())?;

		return Ok(Some(Decoded));
	}

	let Some(Descriptor) = super::super::Descriptor::Find::Fn(Wire) else {
		return Ok(None);
	};

	let mut Values:Vec<DecodedValue::Enum> = Vec::new();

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
		Channel::Enum::CommandsGetAll => Some(Command::Enum::CommandsGetAll),

		Channel::Enum::CommandsGetCommands => {
			Some(Command::Enum::CommandsGetCommands)
		},

		Channel::Enum::ConfigurationGet => {
			Some(Command::Enum::ConfigurationGet {
				key:PayloadOf(Values.next()),
			})
		},

		Channel::Enum::ConfigurationGetValue => {
			Some(Command::Enum::ConfigurationGetValue {
				key:PayloadOf(Values.next()),
			})
		},

		Channel::Enum::ConfigurationInspect => {
			Some(Command::Enum::ConfigurationInspect {
				key:PayloadOf(Values.next()),

				overrides:PayloadOf(Values.next()),
			})
		},

		Channel::Enum::ConfigurationLookup => {
			Some(Command::Enum::ConfigurationLookup {
				key:PayloadOf(Values.next()),
			})
		},

		Channel::Enum::ConfigurationOnDidChange => {
			Some(Command::Enum::ConfigurationOnDidChange)
		},

		Channel::Enum::ConfigurationUpdate => {
			Some(Command::Enum::ConfigurationUpdate {
				key:TextOf(Values.next()),

				value:PayloadOf(Values.next()),
			})
		},

		Channel::Enum::ConfigurationUpdateValue => {
			Some(Command::Enum::ConfigurationUpdateValue {
				key:TextOf(Values.next()),

				value:PayloadOf(Values.next()),
			})
		},

		Channel::Enum::DebugAddBreakpoints => {
			Some(Command::Enum::DebugAddBreakpoints {
				breakpoints:ArrayOf(Values.next()),
			})
		},

		Channel::Enum::DebugGetBreakpoints => {
			Some(Command::Enum::DebugGetBreakpoints)
		},

		Channel::Enum::DebugRemoveBreakpoints => {
			Some(Command::Enum::DebugRemoveBreakpoints {
				breakpoints:ArrayOf(Values.next()),
			})
		},

		Channel::Enum::EnvironmentGet => {
			Some(Command::Enum::EnvironmentGet { key:TextOf(Values.next()) })
		},

		Channel::Enum::LocalPTYAcknowledgeDataEvent => {
			Some(Command::Enum::LocalPTYAcknowledgeDataEvent)
		},

		Channel::Enum::LocalPTYCreateProcess => {
			Some(Command::Enum::LocalPTYCreateProcess {
				arguments:Arguments.to_vec(),
			})
		},

		Channel::Enum::LocalPTYDispose => {
			Some(Command::Enum::LocalPTYDispose {
				terminal_id:RequiredIDOf(
					Values.next(),

					"terminal:dispose requires terminal_id as first argument",
				)?,
			})
		},

		Channel::Enum::LocalPTYGetBackendOS => {
			Some(Command::Enum::LocalPTYGetBackendOS)
		},

		Channel::Enum::LocalPTYGetDefaultSystemShell => {
			Some(Command::Enum::LocalPTYGetDefaultSystemShell)
		},

		Channel::Enum::LocalPTYGetEnvironment => {
			Some(Command::Enum::LocalPTYGetEnvironment)
		},

		Channel::Enum::LocalPTYGetLatency => {
			Some(Command::Enum::LocalPTYGetLatency)
		},

		Channel::Enum::LocalPTYGetPerformanceMarks => {
			Some(Command::Enum::LocalPTYGetPerformanceMarks)
		},

		Channel::Enum::LocalPTYGetProfiles => {
			Some(Command::Enum::LocalPTYGetProfiles)
		},

		Channel::Enum::LocalPTYGetTerminalLayoutInfo => {
			Some(Command::Enum::LocalPTYGetTerminalLayoutInfo)
		},

		Channel::Enum::LocalPTYInput => {
			Some(Command::Enum::LocalPTYInput {
				terminal_id:RequiredIDOf(
					Values.next(),

					"terminal:sendText requires terminal_id as first argument",
				)?,

				text:TextOf(Values.next()),
			})
		},

		Channel::Enum::LocalPTYListProcesses => {
			Some(Command::Enum::LocalPTYListProcesses)
		},

		Channel::Enum::LocalPTYOrphanQuestionReply => {
			Some(Command::Enum::LocalPTYOrphanQuestionReply)
		},

		Channel::Enum::LocalPTYProcessBinary => {
			Some(Command::Enum::LocalPTYProcessBinary {
				terminal_id:RequiredIDOf(
					Values.next(),

					"terminal:sendText requires terminal_id as first argument",
				)?,

				text:TextOf(Values.next()),
			})
		},

		Channel::Enum::LocalPTYReduceConnectionGraceTime => {
			Some(Command::Enum::LocalPTYReduceConnectionGraceTime)
		},

		Channel::Enum::LocalPTYResize => {
			Some(Command::Enum::LocalPTYResize { arguments:Arguments.to_vec() })
		},

		Channel::Enum::LocalPTYSerializeTerminalState => {
			Some(Command::Enum::LocalPTYSerializeTerminalState)
		},

		Channel::Enum::LocalPTYSetTerminalLayoutInfo => {
			Some(Command::Enum::LocalPTYSetTerminalLayoutInfo {
				payload:PayloadOf(Values.next()),
			})
		},

		Channel::Enum::LocalPTYShutdown => {
			Some(Command::Enum::LocalPTYShutdown {
				terminal_id:RequiredIDOf(
					Values.next(),

					"terminal:dispose requires terminal_id as first argument",
				)?,
			})
		},

		Channel::Enum::LocalPTYSpawn => {
			Some(Command::Enum::LocalPTYSpawn {
				options:PayloadOf(Values.next()),
			})
		},

		Channel::Enum::LocalPTYUpdateIcon => {
			Some(Command::Enum::LocalPTYUpdateIcon)
		},

		Channel::Enum::LocalPTYUpdateTitle => {
			Some(Command::Enum::LocalPTYUpdateTitle)
		},

		Channel::Enum::LocalPTYWrite => {
			Some(Command::Enum::LocalPTYWrite {
				terminal_id:RequiredIDOf(
					Values.next(),

					"terminal:sendText requires terminal_id as first argument",
				)?,

				text:TextOf(Values.next()),
			})
		},

		Channel::Enum::NotificationEndProgress => {
			Some(Command::Enum::NotificationEndProgress {
				id:TextOf(Values.next()),
			})
		},

		Channel::Enum::NotificationShow => {
			Some(Command::Enum::NotificationShow {
				message:TextOf(Values.next()),

				severity:TextOr(Values.next(), "info"),

				actions:ActionsOf(Values.next()),
			})
		},

		Channel::Enum::NotificationShowProgress => {
			Some(Command::Enum::NotificationShowProgress {
				title:TextOf(Values.next()),

				cancellable:FlagOf(Values.next()),
			})
		},

		Channel::Enum::NotificationUpdateProgress => {
			Some(Command::Enum::NotificationUpdateProgress {
				id:TextOf(Values.next()),

				increment:F64Of(Values.next()),

				message:TextOf(Values.next()),
			})
		},

		Channel::Enum::OutputAppendLine => {
			Some(Command::Enum::OutputAppendLine {
				channel:TextOf(Values.next()),

				text:TextOf(Values.next()),
			})
		},

		Channel::Enum::OutputClear => {
			Some(Command::Enum::OutputClear { channel:TextOf(Values.next()) })
		},

		Channel::Enum::OutputCreate => {
			Some(Command::Enum::OutputCreate {
				channel:TextOr(Values.next(), "Output"),
			})
		},

		Channel::Enum::OutputDispose => {
			Some(Command::Enum::OutputDispose { channel:TextOf(Values.next()) })
		},

		Channel::Enum::OutputReplace => {
			Some(Command::Enum::OutputReplace {
				channel:TextOf(Values.next()),

				text:TextOf(Values.next()),
			})
		},

		Channel::Enum::OutputShow => {
			Some(Command::Enum::OutputShow { channel:TextOf(Values.next()) })
		},

		Channel::Enum::ProgressBegin => {
			Some(Command::Enum::ProgressBegin {
				location:TextOr(Values.next(), "notification"),

				title:TextOf(Values.next()),

				cancellable:FlagOf(Values.next()),
			})
		},

		Channel::Enum::ProgressEnd => {
			Some(Command::Enum::ProgressEnd { id:TextOf(Values.next()) })
		},

		Channel::Enum::SCMGetSourceControls => {
			Some(Command::Enum::SCMGetSourceControls)
		},

		Channel::Enum::SCMSetActiveProvider => {
			Some(Command::Enum::SCMSetActiveProvider {
				handle:U64Of(Values.next()),
			})
		},

		Channel::Enum::SearchCancel => {
			Some(Command::Enum::SearchCancel {
				search_id:PayloadOf(Values.next()),
			})
		},

		Channel::Enum::SearchClearCache => {
			Some(Command::Enum::SearchClearCache)
		},

		Channel::Enum::SearchFileSearch => {
			Some(Command::Enum::SearchFileSearch {
				arguments:Arguments.to_vec(),
			})
		},

		Channel::Enum::SearchFindFiles => {
			Some(Command::Enum::SearchFindFiles {
				arguments:Arguments.to_vec(),
			})
		},

		Channel::Enum::SearchFindInFiles => {
			Some(Command::Enum::SearchFindInFiles {
				arguments:Arguments.to_vec(),
			})
		},

		Channel::Enum::SearchOnDidChangeResult => {
			Some(Command::Enum::SearchOnDidChangeResult)
		},

		Channel::Enum::SearchSearchFile => {
			Some(Command::Enum::SearchSearchFile {
				arguments:Arguments.to_vec(),
			})
		},

		Channel::Enum::SearchSearchText => {
			Some(Command::Enum::SearchSearchText {
				arguments:Arguments.to_vec(),
			})
		},

		Channel::Enum::SearchTextSearch => {
			Some(Command::Enum::SearchTextSearch {
				arguments:Arguments.to_vec(),
			})
		},

		Channel::Enum::StorageClose => Some(Command::Enum::StorageClose),

		Channel::Enum::StorageDelete => {
			Some(Command::Enum::StorageDelete { key:TextOf(Values.next()) })
		},

		Channel::Enum::StorageGet => {
			Some(Command::Enum::StorageGet { key:TextOf(Values.next()) })
		},

		Channel::Enum::StorageGetItems => {
			Some(Command::Enum::StorageGetItems {
				request:PayloadOf(Values.next()),
			})
		},

		Channel::Enum::StorageIsUsed => {
			Some(Command::Enum::StorageIsUsed {
				request:PayloadOf(Values.next()),
			})
		},

		Channel::Enum::StorageKeys => Some(Command::Enum::StorageKeys),

		Channel::Enum::StorageLogStorage => {
			Some(Command::Enum::StorageLogStorage {
				payload:PayloadOf(Values.next()),
			})
		},

		Channel::Enum::StorageOnDidChangeItems => {
			Some(Command::Enum::StorageOnDidChangeItems {
				payload:PayloadOf(Values.next()),
			})
		},

		Channel::Enum::StorageOptimize => Some(Command::Enum::StorageOptimize),

		Channel::Enum::StorageSet => {
			Some(Command::Enum::StorageSet {
				key:TextOf(Values.next()),

				value:PayloadOf(Values.next()),
			})
		},

		Channel::Enum::StorageUpdateItems => {
			Some(Command::Enum::StorageUpdateItems {
				request:PayloadOf(Values.next()),
			})
		},

		Channel::Enum::ProcessGetArch => Some(Command::Enum::ProcessGetArch),

		Channel::Enum::ProcessGetCPUInfo => {
			Some(Command::Enum::ProcessGetCPUInfo)
		},

		Channel::Enum::ProcessGetExecPath => {
			Some(Command::Enum::ProcessGetExecPath)
		},

		Channel::Enum::ProcessGetMemoryInfo => {
			Some(Command::Enum::ProcessGetMemoryInfo)
		},

		Channel::Enum::ProcessGetPID => Some(Command::Enum::ProcessGetPID),

		Channel::Enum::ProcessGetPlatform => {
			Some(Command::Enum::ProcessGetPlatform)
		},

		Channel::Enum::TerminalCreate => {
			Some(Command::Enum::TerminalCreate {
				options:PayloadOf(Values.next()),
			})
		},

		Channel::Enum::TerminalDispose => {
			Some(Command::Enum::TerminalDispose {
				terminal_id:RequiredIDOf(
					Values.next(),

					"terminal:dispose requires terminal_id as first argument",
				)?,
			})
		},

		Channel::Enum::TerminalHide => {
			Some(Command::Enum::TerminalHide {
				terminal_id:U64Of(Values.next()),
			})
		},

		Channel::Enum::TerminalSendText => {
			Some(Command::Enum::TerminalSendText {
				terminal_id:RequiredIDOf(
					Values.next(),

					"terminal:sendText requires terminal_id as first argument",
				)?,

				text:TextOf(Values.next()),
			})
		},

		Channel::Enum::TerminalShow => {
			Some(Command::Enum::TerminalShow {
				terminal_id:U64Of(Values.next()),

				preserve_focus:FlagOf(Values.next()),
			})
		},

		Channel::Enum::ThemesGetActive => Some(Command::Enum::ThemesGetActive),

		Channel::Enum::ThemesList => Some(Command::Enum::ThemesList),

		Channel::Enum::WindowGetActiveWindowCount => {
			Some(Command::Enum::WindowGetActiveWindowCount)
		},

		Channel::Enum::WindowSetTitle => {
			Some(Command::Enum::WindowSetTitle { title:TextOf(Values.next()) })
		},

		Channel::Enum::WorkbenchGetConfiguration => {
			Some(Command::Enum::WorkbenchGetConfiguration)
		},

		Channel::Enum::WorkingCopyGetAllDirty => {
			Some(Command::Enum::WorkingCopyGetAllDirty)
		},

		Channel::Enum::WorkingCopyGetDirtyCount => {
			Some(Command::Enum::WorkingCopyGetDirtyCount)
		},

		Channel::Enum::WorkingCopyIsDirty => {
			Some(Command::Enum::WorkingCopyIsDirty {
				uri:RequiredTextOf(
					Values.next(),

					"workingCopy:isDirty requires uri",
				)?,
			})
		},

		Channel::Enum::WorkingCopySetDirty => {
			Some(Command::Enum::WorkingCopySetDirty {
				uri:RequiredTextOf(
					Values.next(),

					"workingCopy:setDirty requires uri",
				)?,

				dirty:BoolOrTrueOf(Values.next()),
			})
		},

		Channel::Enum::WorkSpacesAddFolder => {
			Some(Command::Enum::WorkspacesAddFolder {
				uri:TextOf(Values.next()),

				name:PayloadOf(Values.next()),
			})
		},

		Channel::Enum::WorkSpacesAddWorkSpaceFolders => {
			Some(Command::Enum::WorkspacesAddWorkSpaceFolders {
				uri:TextOf(Values.next()),

				name:PayloadOf(Values.next()),
			})
		},

		Channel::Enum::WorkSpacesGetDirtyWorkSpaces => {
			Some(Command::Enum::WorkspacesGetDirtyWorkspaces)
		},

		Channel::Enum::WorkSpacesGetFolders => {
			Some(Command::Enum::WorkspacesGetFolders)
		},

		Channel::Enum::WorkSpacesGetName => {
			Some(Command::Enum::WorkspacesGetName)
		},

		Channel::Enum::WorkSpacesGetRecentlyOpened => {
			Some(Command::Enum::WorkspacesGetRecentlyOpened)
		},

		Channel::Enum::WorkspacesGetWorkSpaceName => {
			Some(Command::Enum::WorkspacesGetWorkSpaceName)
		},

		Channel::Enum::WorkSpacesGetWorkSpace => {
			Some(Command::Enum::WorkspacesGetWorkspace)
		},

		Channel::Enum::WorkSpacesGetWorkSpaceFolders => {
			Some(Command::Enum::WorkspacesGetWorkspaceFolders)
		},

		Channel::Enum::WorkSpacesGetWorkSpaceIdentifier => {
			Some(Command::Enum::WorkspacesGetWorkspaceIdentifier)
		},

		Channel::Enum::WorkSpacesRemoveFolder => {
			Some(Command::Enum::WorkspacesRemoveFolder {
				uri:TextOf(Values.next()),
			})
		},

		Channel::Enum::WorkSpacesRemoveWorkSpaceFolders => {
			Some(Command::Enum::WorkspacesRemoveWorkSpaceFolders {
				uri:TextOf(Values.next()),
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
fn PayloadOf(Decoded:Option<DecodedValue::Enum>) -> Value {

	match Decoded {
		Some(DecodedValue::Enum::JSON(Payload)) => Payload,

		_ => Value::Null,
	}
}

/// The decoded text, or the empty string when absent.
fn TextOf(Decoded:Option<DecodedValue::Enum>) -> String { TextOr(Decoded, "") }

/// The decoded text, or `Default` when absent.
fn TextOr(Decoded:Option<DecodedValue::Enum>, Default:&str) -> String {

	match Decoded {
		Some(DecodedValue::Enum::Text(Text)) => Text,

		_ => Default.to_string(),
	}
}

/// The decoded unsigned integer, or `0` when absent or not representable.
fn U64Of(Decoded:Option<DecodedValue::Enum>) -> u64 {

	match Decoded {
		Some(DecodedValue::Enum::Number(Number)) => {
			Number.as_u64().unwrap_or(0)
		},

		_ => 0,
	}
}

/// The decoded boolean flag, or `false` when absent.
fn FlagOf(Decoded:Option<DecodedValue::Enum>) -> bool {

	match Decoded {
		Some(DecodedValue::Enum::Bool(Flag)) => Flag,

		_ => false,
	}
}

/// The decoded floating-point number, or `0.0` when absent or not a number.
fn F64Of(Decoded:Option<DecodedValue::Enum>) -> f64 {

	match Decoded {
		Some(DecodedValue::Enum::Number(Number)) => {
			Number.as_f64().unwrap_or(0.0)
		},

		_ => 0.0,
	}
}

/// The decoded notification actions: absent or `null` becomes `[]`, every
/// other JSON value is carried verbatim like the handler's `ArgVal`.
fn ActionsOf(Decoded:Option<DecodedValue::Enum>) -> Value {

	match Decoded {
		Some(DecodedValue::Enum::JSON(Payload)) if !Payload.is_null() => {
			Payload
		},

		_ => Value::Array(Vec::new()),
	}
}

/// The decoded breakpoint list: absent, `null` or a non-array becomes `[]`,
/// matching the router's `as_array().cloned().unwrap_or_default()`.
fn ArrayOf(Decoded:Option<DecodedValue::Enum>) -> Value {

	match Decoded {
		Some(DecodedValue::Enum::JSON(Payload)) if Payload.is_array() => {
			Payload
		},

		_ => Value::Array(Vec::new()),
	}
}

/// The decoded boolean flag, or `true` unless the value is a JSON boolean,
/// matching the handler's `ArgBoolTrue`.
fn BoolOrTrueOf(Decoded:Option<DecodedValue::Enum>) -> bool {

	match Decoded {
		Some(DecodedValue::Enum::JSON(Value::Bool(Flag))) => Flag,

		_ => true,
	}
}

/// The required text, or the handler's own error when the argument is absent
/// or not decoded as text.
fn RequiredTextOf(
	Decoded:Option<DecodedValue::Enum>,

	Error:&'static str,
) -> Result<String, String> {

	match Decoded {
		Some(DecodedValue::Enum::Text(Text)) => Ok(Text),

		_ => Err(Error.to_string()),
	}
}

/// The required terminal id, or the handler's own missing-id error when the
/// argument is absent or not a `u64`.
fn RequiredIDOf(
	Decoded:Option<DecodedValue::Enum>,

	Error:&'static str,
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

use super::{super::Command, Argument, DecodeArg, DecodedValue};
