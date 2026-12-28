//! # LibraryMountain::IPC::ReactorDomainCommands::Command: typed non-file command
//!
//! ## Contract
//!
//! - `Enum` has one variant per descriptor row (161): the runtime-free
//!   acknowledgements/reads (`ConfigurationOnDidChange`, `EnvironmentGet`,
//!   `StorageClose`, `StorageLogStorage`, `StorageOnDidChangeItems`,
//!   `SearchClearCache`, `SearchOnDidChangeResult`,
//!   `WorkspacesGetRecentlyOpened`, the six `ProcessGet*` reads,
//!   `WindowGetActiveWindowCount` and the eleven detached `LocalPTY*` reads and
//!   acks, plus the eight wave-8 detached rows `DebugAsDebugSourceURI`,
//!   `LocalPTYAcceptDetachInstanceReply`, `LocalPTYClearBuffer`,
//!   `LocalPTYGetWslPath`, `LocalPTYRequestDetachInstance`,
//!   `LocalPTYSetNextCommandID`, `LocalPTYSetParentWindow` and
//!   `LocalPTYSetUnicodeVersion`), the runtime-dependent configuration,
//!   storage, workspace and search rows, the runtime-dependent `LocalPTY*` and
//!   `Terminal*` rows, the application-handle-only `Output*`, `Notification*`,
//!   `Progress*` and `WindowSetTitle` rows, and the runtime-dependent native
//!   `CommandsGet*`, `Debug*`, `SCM*`, `Themes*` and `WorkingCopy*` rows, plus
//!   the remaining runtime-dependent native rows (`CommandsExecute`,
//!   `CommandsExecuteCommand`, `ThemesSet`, the six `Keybinding*` rows,
//!   `LocalPTYAttachToProcess`, `LocalPTYDetachFromProcess`,
//!   `LocalPTYGetRevivedPTYNewID`, `LocalPTYInstallAutoReply`,
//!   `LocalPTYRefreshProperty`, `LocalPTYUninstallAllAutoReplies`,
//!   `DecorationsClear`, `DecorationsGetMany` and `DecorationsSet`, plus the
//!   runtime-dependent native provider-relay rows (`GitCancel`, `GitCheckout`,
//!   `GitClone`, `GitExec`, `GitFetch`, `GitIsAvailable`, `GitPull`, `GitPush`,
//!   `GitRevListCount`, `GitRevParse`, `TasksExecuteTask`,
//!   `TasksGetTaskExecution` and `TasksGetTasks`) and the four wave-8
//!   runtime-dependent literal `localPty` rows (`LocalPTYGetCWD`,
//!   `LocalPTYGetInitialCWD`, `LocalPTYSendSignal` and `LocalPTYShutdownAll`),
//!   plus the wave-9 runtime-dependent native `localPty` relay rows
//!   (`LocalPTYFreePortKillProcess`, `LocalPTYReviveTerminalProcesses`,
//!   `LocalPTYSetActive`, `LocalPTYSetCWD`, `LocalPTYSetInteracted`,
//!   `LocalPTYSetShellIntegrationActive`, `LocalPTYShellExecutionStart`,
//!   `LocalPTYShellExecutionEnd`, `LocalPTYStart` and `LocalPTYUpdateProperty`)
//!   and the workspace lifecycle/recently-opened rows
//!   (`WorkspacesAddRecentlyOpened`, `WorkspacesClearRecentlyOpened`,
//!   `WorkspacesCreateUntitledWorkspace`, `WorkspacesDeleteUntitledWorkspace`,
//!   `WorkspacesEnterWorkspace` and `WorkspacesRemoveRecentlyOpened`)).
//! - `wire()` returns the matching `Store::Foundation::Vocabulary::IPC`
//!   constant and `descriptor()` returns the static descriptor for that wire.
//!
//! ## Limits
//!
//! - `StorageLogStorage` and `StorageOnDidChangeItems` carry the optional
//!   first-argument payload verbatim (`Value::Null` when absent), matching the
//!   native handler's `Arguments.first().cloned().unwrap_or(Value::Null)`.
//! - `EnvironmentGet` carries the decoded string key; `ConfigurationUpdate` /
//!   `ConfigurationUpdateValue` carry the decoded string key and JSON value;
//!   `StorageGet` / `StorageDelete` carry the decoded string key; `StorageSet`
//!   carries the decoded string key and JSON value; `WorkspacesAddFolder` /
//!   `WorkspacesAddWorkSpaceFolders` carry the decoded URI string and the
//!   optional JSON name; `WorkspacesRemoveFolder` /
//!   `WorkspacesRemoveWorkSpaceFolders` carry the decoded URI string.
//! - Polymorphic slots stay JSON and are validated by the existing handler:
//!   `ConfigurationGet` / `ConfigurationGetValue` / `ConfigurationLookup` carry
//!   the optional key value (absent is `Value::Null`), `ConfigurationInspect`
//!   carries the optional key and overrides values, `StorageGetItems` /
//!   `StorageUpdateItems` carry the optional request object, `StorageIsUsed`
//!   carries the optional request value and `SearchCancel` carries the optional
//!   search id value.
//! - `SearchFindFiles`, `SearchFileSearch`, `SearchSearchFile`,
//!   `SearchFindInFiles`, `SearchTextSearch` and `SearchSearchText` carry the
//!   full positional argument vector verbatim because their native handlers
//!   accept two shapes (object query or positional slots); the descriptor
//!   declares the required leading slot as JSON.
//! - `LocalPTYCreateProcess` and `LocalPTYResize` carry the full positional
//!   argument vector verbatim (`arguments`) because `LocalPTYCreateProcess`
//!   normalizes positional create arguments and `LocalPTYResize` accepts both
//!   the `{ id, cols, rows }` object and `[id, cols, rows]` positional shapes;
//!   the descriptors declare the polymorphic slots as optional JSON.
//! - `TerminalCreate` and `LocalPTYSpawn` carry the optional JSON `options`
//!   (`Value::Null` when absent); `TerminalSendText`, `LocalPTYInput`,
//!   `LocalPTYWrite` and `LocalPTYProcessBinary` carry the decoded `u64`
//!   `terminal_id` and string `text` (empty when absent); `TerminalDispose`,
//!   `LocalPTYDispose`, `LocalPTYShutdown`, `TerminalHide` and
//!   `LocalPTYGetTerminalLayoutInfo` carry ids or nothing; `TerminalShow`
//!   carries `terminal_id` (default `0`) and `preserve_focus` (default
//!   `false`); `LocalPTYSetTerminalLayoutInfo` carries the optional JSON
//!   `payload` (`Value::Null` when absent).
//! - A missing or non-`u64` terminal id for `TerminalSendText` /
//!   `LocalPTYInput` / `LocalPTYWrite` / `LocalPTYProcessBinary` or
//!   `TerminalDispose` / `LocalPTYDispose` / `LocalPTYShutdown` is reported by
//!   the typed decoder with the same error string the existing handler uses
//!   (`terminal:sendText requires terminal_id as first argument` /
//!   `terminal:dispose requires terminal_id as first argument`); their
//!   descriptor `terminal_id` slot is therefore marked optional so the decode
//!   arm can produce that handler error instead of a generic missing-argument
//!   message.
//! - `OutputCreate { channel }` carries the optional channel name (default
//!   `"Output"`); `OutputAppendLine` / `OutputReplace` carry the optional
//!   `channel` and `text` strings (default `""`); `OutputClear`,
//!   `OutputDispose` and `OutputShow` carry the optional `channel` (default
//!   `""`). `NotificationShow { message, severity, actions }` carries the
//!   optional message (default `""`), severity (default `"info"`) and the JSON
//!   actions value (`[]` when absent or `null`, otherwise verbatim);
//!   `NotificationShowProgress { title, cancellable }` and `ProgressBegin {
//!   location, title, cancellable }` carry optional strings and the optional
//!   boolean flag (default `false`); `NotificationUpdateProgress { id,
//!   increment, message }` carries the optional id/message strings (default
//!   `""`) and `f64` increment (default `0.0`); `NotificationEndProgress { id
//!   }` and `ProgressEnd { id }` carry the optional id (default `""`);
//!   `WindowSetTitle { title }` carries the optional title (default `""`).
//! - `CommandsGetAll`, `CommandsGetCommands`, `DebugGetBreakpoints`,
//!   `SCMGetSourceControls`, `ThemesGetActive`, `ThemesList`,
//!   `WorkingCopyGetAllDirty` and `WorkingCopyGetDirtyCount` take no arguments.
//!   `DebugAddBreakpoints { breakpoints }` and `DebugRemoveBreakpoints {
//!   breakpoints }` carry the optional JSON breakpoint list (`[]` when absent,
//!   `null` or not an array, matching the router's
//!   `as_array().cloned().unwrap_or_default()`); `SCMSetActiveProvider { handle
//!   }` carries the optional `u64` handle (default `0`, truncated to `u32`
//!   exactly like the inline arm).
//! - `WorkingCopyIsDirty { uri }` and `WorkingCopySetDirty { uri, dirty }`
//!   carry the URI as an optional string slot so a missing URI reproduces the
//!   handler's own `"workingCopy:isDirty requires uri"` /
//!   `"workingCopy:setDirty requires uri"` error; a present non-string URI is
//!   refused by the typed decoder with its named string error. `dirty` is an
//!   optional JSON slot decoded as `true` unless it is a JSON boolean, exactly
//!   matching the handler's `ArgBoolTrue` (`false` is the only value that
//!   clears the flag; absent, `null` and non-booleans mean `true`).
//! - `CommandsExecute` and `CommandsExecuteCommand` carry the decoded string
//!   `command_id` and the verbatim post-id positional `arguments`; a missing or
//!   non-string id reproduces the handler's `"commands:execute requires string
//!   command_id as first argument"` error.
//! - `ThemesSet { theme_id }` carries the decoded string theme id; a missing or
//!   non-string id reproduces `"themes:set requires themeID as first
//!   argument"`.
//! - `KeybindingAdd { command_id, keybinding, when }` carries the decoded
//!   strings and the optional when clause (`None` when absent or not a string);
//!   `KeybindingRemove { command_id }` and `KeybindingLookup { command_id }`
//!   carry the decoded command id; `KeybindingGetAll` takes no arguments;
//!   `KeybindingResolve { key_expression, context }` carries the key expression
//!   and the object context (`{}` when absent or not an object);
//!   `KeybindingEvaluateWhen { clause, context }` carries the optional string
//!   clause and the optional object context (`None` when absent or not an
//!   object, selecting the provider's live context).
//! - `LocalPTYAttachToProcess`, `LocalPTYDetachFromProcess` and
//!   `LocalPTYInstallAutoReply` carry the full positional argument vector
//!   verbatim because the existing handlers accept both object and positional
//!   shapes; `LocalPTYRefreshProperty { terminal_id, property_id }` and
//!   `LocalPTYGetRevivedPTYNewID { old_id }` carry the `ArgU64`-decoded ids
//!   (`0` when absent or not representable as `u64`); the ignored workspace id
//!   of `localPty:getRevivedPtyNewId` stays descriptor-only;
//!   `LocalPTYUninstallAllAutoReplies` takes no arguments.
//! - `DecorationsGetMany { uris }` carries the string elements of the optional
//!   URI array (`[]` when absent or not an array); `DecorationsSet { uri,
//!   decoration }` carries the decoded URI and the optional decoration
//!   (`Value::Null` when absent); `DecorationsClear { uri }` carries the
//!   decoded URI.
//! - `DebugAsDebugSourceURI { source, session_id }` carries the normalized DAP
//!   source (`arguments[0].source` when it is an object, otherwise the whole
//!   first argument, `null` when absent) and the session id from
//!   `arguments[0].sessionId` / `arguments[0].session` or the string at
//!   position 1 (`""` when absent or not a string).
//! - `LocalPTYGetCWD`, `LocalPTYGetInitialCWD` and `LocalPTYClearBuffer` carry
//!   the optional unsigned `terminal_id` (`0` when absent or not representable
//!   as `u64`, matching `ID_From_Args`). `LocalPTYSendSignal { terminal_id,
//!   signal }` carries the same `terminal_id` default and the signal text: a
//!   string verbatim, an unsigned number as its decimal text and `""` for
//!   anything else (absent, `null`, negative/fractional numbers, other JSON
//!   kinds), matching `Send_Signal`. `LocalPTYShutdownAll`,
//!   `LocalPTYSetParentWindow`, `LocalPTYSetNextCommandID`,
//!   `LocalPTYSetUnicodeVersion`, `LocalPTYRequestDetachInstance`,
//!   `LocalPTYAcceptDetachInstanceReply` and `LocalPTYGetWslPath` take no
//!   arguments.
//! - The wave-9 `localPty` relay rows decode with the terminal router's own
//!   coercers: `LocalPTYStart { terminal_id }`, `LocalPTYFreePortKillProcess {
//!   port }` and `LocalPTYUpdateProperty { terminal_id, property_id, value }`
//!   use the `ArgU64`/`Texted` defaults (`0`, `0`, `""`); `LocalPTYSetActive {
//!   terminal_id }` carries `Option<i64>` from `First |> Signed` (`None` when
//!   absent or not an integer); `LocalPTYSetShellIntegrationActive {
//!   terminal_id }` and `LocalPTYSetCWD { terminal_id, cwd }` carry the signed
//!   `i64` (`0` default) and `cwd` string (`""` default) exactly as the router
//!   reads them before its `as u64` cast; `LocalPTYSetInteracted { payload }`,
//!   `LocalPTYShellExecutionStart { payload }` and `LocalPTYShellExecutionEnd {
//!   payload }` carry `ArgVal(0)` (`Value::Null` when absent);
//!   `LocalPTYReviveTerminalProcesses { arguments }` carries the full
//!   positional argument vector verbatim because the handler accepts the
//!   snapshot array plus optional locale and owns its shape validation.
//! - The wave-9 workspace rows decode with the workspace router's own coercers:
//!   `WorkspacesEnterWorkspace { target }` and
//!   `WorkspacesDeleteUntitledWorkspace { target }` carry the raw first
//!   positional argument (`Value::Null` when absent, matching `First |> Clone
//!   |> Default`); `WorkspacesAddRecentlyOpened { entries }` carries the array
//!   elements of the first argument (`[]` when absent or not an array);
//!   `WorkspacesRemoveRecentlyOpened { uri }` carries the string at position 0
//!   (`""` when absent or not a string); `WorkspacesCreateUntitledWorkspace`
//!   and `WorkspacesClearRecentlyOpened` take no arguments.
//! - `GitCancel`, `GitCheckout`, `GitClone`, `GitExec`, `GitFetch`,
//!   `GitIsAvailable`, `GitPull`, `GitPush`, `GitRevListCount` and
//!   `GitRevParse` carry the full positional argument vector verbatim
//!   (`arguments`) because each Git handler owns its positional/object shape
//!   and error strings; the descriptors declare the leading optional JSON
//!   slots.
//! - `TasksExecuteTask { task }`, `TasksGetTasks { filter }` and
//!   `TasksGetTaskExecution { request }` carry the raw first positional
//!   argument (`Value::Null` when absent), matching the Task router's
//!   `Arguments.first().cloned().unwrap_or(Value::Null)`; trailing arguments
//!   are ignored by the router.
//! - Every no-argument row ignores extra positional arguments just like its
//!   native handler.

/// A decoded typed non-file domain command.
#[derive(Clone, Debug, PartialEq)]
pub enum Enum {

	/// `commands:getAll` - list every registered command identifier.
	CommandsGetAll,

	/// `commands:execute` - execute a command with the post-id arguments
	/// forwarded as one positional array and return the command result.
	CommandsExecute { command_id:String, arguments:Vec<serde_json::Value> },

	/// `commands:executeCommand` - alias of `commands:execute`.
	CommandsExecuteCommand {
		command_id:String,

		arguments:Vec<serde_json::Value>,
	},

	/// `commands:getCommands` - alias of `commands:getAll`.
	CommandsGetCommands,

	/// `configuration:get` - read one configuration value (or the whole
	/// configuration when the key is absent or `null`).
	ConfigurationGet { key:serde_json::Value },

	/// `configuration:getValue` - alias of `configuration:get`.
	ConfigurationGetValue { key:serde_json::Value },

	/// `configuration:inspect` - read the per-scope configuration values for
	/// one key plus optional overrides.
	ConfigurationInspect { key:serde_json::Value, overrides:serde_json::Value },

	/// `configuration:lookup` - alias of `configuration:get`.
	ConfigurationLookup { key:serde_json::Value },

	/// `configuration:onDidChange` - inbound configuration change notification
	/// acknowledged with `null`.
	ConfigurationOnDidChange,

	/// `configuration:update` - write one user configuration value.
	ConfigurationUpdate { key:String, value:serde_json::Value },

	/// `configuration:updateValue` - alias of `configuration:update`.
	ConfigurationUpdateValue { key:String, value:serde_json::Value },

	/// `debug:addBreakpoints` - add the optional breakpoint list and return
	/// `null` (or the empty-list acknowledgement).
	DebugAddBreakpoints { breakpoints:serde_json::Value },

	/// `debug:asDebugSourceUri` - resolve a DAP `Source` and optional session
	/// id to a `file:` URI, a `debug:sourceReference` URI or `null`.
	DebugAsDebugSourceURI { source:serde_json::Value, session_id:String },

	/// `debug:getBreakpoints` - list the stored breakpoints.
	DebugGetBreakpoints,

	/// `debug:removeBreakpoints` - remove the optional breakpoint list and
	/// return `null` (or the empty-list acknowledgement).
	DebugRemoveBreakpoints { breakpoints:serde_json::Value },

	/// `decorations:clear` - clear the cached decoration for one URI and
	/// return `null`.
	DecorationsClear { uri:String },

	/// `decorations:getMany` - read the cached decorations for the given URI
	/// strings as an object keyed by URI.
	DecorationsGetMany { uris:Vec<String> },

	/// `decorations:set` - store one cached decoration for a URI and return
	/// `null`.
	DecorationsSet { uri:String, decoration:serde_json::Value },

	/// `environment:get` - read one process environment variable as a JSON
	/// string.
	EnvironmentGet { key:String },

	/// `git:cancel` - cancel the in-flight git operation for the verbatim
	/// positional argument vector and acknowledge with `null`.
	GitCancel { arguments:Vec<serde_json::Value> },

	/// `git:checkout` - check out a treeish (optionally detached) from the
	/// verbatim positional argument vector and acknowledge with `null`.
	GitCheckout { arguments:Vec<serde_json::Value> },

	/// `git:clone` - clone a repository from the verbatim positional argument
	/// vector and acknowledge with `null`.
	GitClone { arguments:Vec<serde_json::Value> },

	/// `git:exec` - run one git subcommand from the verbatim object or
	/// positional argument vector and return `{ exitCode, stdout, stderr }`.
	GitExec { arguments:Vec<serde_json::Value> },

	/// `git:fetch` - fetch a repository from the verbatim positional argument
	/// vector and acknowledge with `null`.
	GitFetch { arguments:Vec<serde_json::Value> },

	/// `git:isAvailable` - report whether a `git` executable is available.
	GitIsAvailable { arguments:Vec<serde_json::Value> },

	/// `git:pull` - fast-forward pull a repository from the verbatim
	/// positional argument vector and return whether `HEAD` changed.
	GitPull { arguments:Vec<serde_json::Value> },

	/// `git:push` - push a repository (with optional extra arguments) from the
	/// verbatim positional argument vector and return `true`.
	GitPush { arguments:Vec<serde_json::Value> },

	/// `git:revListCount` - count commits in a revision range from the
	/// verbatim positional argument vector.
	GitRevListCount { arguments:Vec<serde_json::Value> },

	/// `git:revParse` - resolve a reference from the verbatim positional
	/// argument vector and return the trimmed output.
	GitRevParse { arguments:Vec<serde_json::Value> },

	/// `keybinding:add` - register one dynamic keybinding (replacing any
	/// existing dynamic entry for the same command) and return `null`.
	KeybindingAdd { command_id:String, keybinding:String, when:Option<String> },

	/// `keybinding:evaluateWhen` - evaluate a when clause against the optional
	/// context object (or the provider's live context) and return a boolean.
	KeybindingEvaluateWhen {
		clause:Option<String>,

		context:Option<serde_json::Value>,
	},

	/// `keybinding:getAll` - list every dynamic keybinding entry.
	KeybindingGetAll,

	/// `keybinding:lookup` - return the key expression stored for a command id,
	/// or `null`.
	KeybindingLookup { command_id:String },

	/// `keybinding:remove` - remove every dynamic keybinding for a command id
	/// and return `null`.
	KeybindingRemove { command_id:String },

	/// `keybinding:resolve` - resolve the highest-ranked keybinding rule for a
	/// key expression and optional context object, or `null`.
	KeybindingResolve { key_expression:String, context:serde_json::Value },

	/// `localPty:acknowledgeDataEvent` - xterm flow-control heartbeat
	/// acknowledged with `null`.
	LocalPTYAcknowledgeDataEvent,

	/// `localPty:acceptDetachInstanceReply` - detached-instance reply
	/// acknowledged with `null`.
	LocalPTYAcceptDetachInstanceReply,

	/// `localPty:attachToProcess` - report the live `{ id, pid }` for a
	/// terminal from the verbatim argument vector, or `null`.
	LocalPTYAttachToProcess { arguments:Vec<serde_json::Value> },

	/// `localPty:clearBuffer` - drop the replay buffer for the terminal id and
	/// return `null`.
	LocalPTYClearBuffer { terminal_id:u64 },

	/// `localPty:createProcess` - spawn a terminal from the verbatim positional
	/// create arguments and return its bare positive integer id.
	LocalPTYCreateProcess { arguments:Vec<serde_json::Value> },

	/// `localPty:detachFromProcess` - acknowledge a workbench detach from the
	/// verbatim argument vector without altering the terminal and return
	/// `null`.
	LocalPTYDetachFromProcess { arguments:Vec<serde_json::Value> },

	/// `localPty:dispose` - dispose the terminal id and return `null`.
	LocalPTYDispose { terminal_id:u64 },

	/// `localPty:freePortKillProcess` - kill the process listening on the port
	/// on Unix (no-op elsewhere) and acknowledge with `null`.
	LocalPTYFreePortKillProcess { port:u64 },

	/// `localPty:getBackendOS` - backend operating-system enum (`1` = macOS,
	/// `2` = Linux, `3` = Windows).
	LocalPTYGetBackendOS,

	/// `localPty:getCwd` - current working directory of the terminal process
	/// (live `lsof` on Unix with recorded fallback), or `null`.
	LocalPTYGetCWD { terminal_id:u64 },

	/// `localPty:getDefaultSystemShell` - default shell path as a JSON string.
	LocalPTYGetDefaultSystemShell,

	/// `localPty:getEnvironment` - snapshot of the process environment as a
	/// JSON object.
	LocalPTYGetEnvironment,

	/// `localPty:getInitialCwd` - recorded working directory of the terminal
	/// state, or `null`.
	LocalPTYGetInitialCWD { terminal_id:u64 },

	/// `localPty:getLatency` - PTY host latency measurements (always `[]`).
	LocalPTYGetLatency,

	/// `localPty:getPerformanceMarks` - PTY host performance marks (always
	/// `[]`).
	LocalPTYGetPerformanceMarks,

	/// `localPty:getProfiles` - installed terminal profiles as
	/// `ITerminalProfile` JSON objects.
	LocalPTYGetProfiles,

	/// `localPty:getRevivedPtyNewId` - pop the revived-id mapping for the old
	/// terminal id (allocating a fresh id when absent) and return the new id.
	LocalPTYGetRevivedPTYNewID { old_id:u64 },

	/// `localPty:getTerminalLayoutInfo` - read the persisted terminal layout
	/// snapshot, or `null` when absent or unreadable.
	LocalPTYGetTerminalLayoutInfo,

	/// `localPty:getWslPath` - WSL path translation acknowledged with `null`.
	LocalPTYGetWslPath,

	/// `localPty:input` - write text to the stdin of a terminal and return
	/// `null`.
	LocalPTYInput { terminal_id:u64, text:String },

	/// `localPty:installAutoReply` - install one session auto-reply rule from
	/// the verbatim object or positional argument vector and return `null`.
	LocalPTYInstallAutoReply { arguments:Vec<serde_json::Value> },

	/// `localPty:listProcesses` - list live terminals as `IProcessDetails`
	/// JSON objects.
	LocalPTYListProcesses,

	/// `localPty:orphanQuestionReply` - orphan-question reply acknowledged
	/// with `null`.
	LocalPTYOrphanQuestionReply,

	/// `localPty:processBinary` - forward raw binary input to a terminal's
	/// stdin and return `null`.
	LocalPTYProcessBinary { terminal_id:u64, text:String },

	/// `localPty:refreshProperty` - read a PTY property (`0` = cwd string, `1`
	/// = process id number) or `null`.
	LocalPTYRefreshProperty { terminal_id:u64, property_id:u64 },

	/// `localPty:requestDetachInstance` - detached-instance request
	/// acknowledged with `null`.
	LocalPTYRequestDetachInstance,

	/// `localPty:reviveTerminalProcesses` - respawn serialized terminals from
	/// the verbatim positional argument vector and acknowledge with `null`.
	LocalPTYReviveTerminalProcesses { arguments:Vec<serde_json::Value> },

	/// `localPty:reduceConnectionGraceTime` - grace-time hint acknowledged
	/// with `null`.
	LocalPTYReduceConnectionGraceTime,

	/// `localPty:resize` - resize a PTY from the verbatim object or positional
	/// arguments and return `null`.
	LocalPTYResize { arguments:Vec<serde_json::Value> },

	/// `localPty:sendSignal` - send a signal name or number to the terminal's
	/// process (Unix `kill -s`; no-op elsewhere) and return `null`.
	LocalPTYSendSignal { terminal_id:u64, signal:String },

	/// `localPty:serializeTerminalState` - snapshot active terminals as
	/// `ISerializedTerminalState` JSON objects.
	LocalPTYSerializeTerminalState,

	/// `localPty:setActive` - report the active terminal id (or `None` when no
	/// terminal is active) to Cocoon and acknowledge with `null`.
	LocalPTYSetActive { terminal_id:Option<i64> },

	/// `localPty:setCwd` - record the terminal's reported working directory and
	/// notify Cocoon; empty directories are ignored. Acknowledges with `null`.
	LocalPTYSetCWD { terminal_id:i64, cwd:String },

	/// `localPty:setInteracted` - report the terminal interaction state payload
	/// to Cocoon and acknowledge with `null`.
	LocalPTYSetInteracted { payload:serde_json::Value },

	/// `localPty:setNextCommandId` - next-command id hint acknowledged with
	/// `null`.
	LocalPTYSetNextCommandID,

	/// `localPty:setParentWindow` - parent-window hint acknowledged with
	/// `null`.
	LocalPTYSetParentWindow,

	/// `localPty:setShellIntegrationActive` - report shell-integration
	/// activation for the terminal id to Cocoon and acknowledge with `null`.
	LocalPTYSetShellIntegrationActive { terminal_id:i64 },

	/// `localPty:setTerminalLayoutInfo` - persist the optional terminal layout
	/// payload and return `null`.
	LocalPTYSetTerminalLayoutInfo { payload:serde_json::Value },

	/// `localPty:setUnicodeVersion` - Unicode version hint acknowledged with
	/// `null`.
	LocalPTYSetUnicodeVersion,

	/// `localPty:shellExecutionEnd` - report a finished shell execution payload
	/// to Cocoon and acknowledge with `null`.
	LocalPTYShellExecutionEnd { payload:serde_json::Value },

	/// `localPty:shellExecutionStart` - report a started shell execution
	/// payload to Cocoon and acknowledge with `null`.
	LocalPTYShellExecutionStart { payload:serde_json::Value },

	/// `localPty:shutdown` - dispose the terminal id and return `null`.
	LocalPTYShutdown { terminal_id:u64 },

	/// `localPty:shutdownAll` - dispose every active terminal and return
	/// `null`.
	LocalPTYShutdownAll,

	/// `localPty:spawn` - spawn a terminal from the optional options object
	/// and return the provider response.
	LocalPTYSpawn { options:serde_json::Value },

	/// `localPty:start` - mark the terminal started, replay its buffered output
	/// as terminal data and acknowledge with `null`.
	LocalPTYStart { terminal_id:u64 },

	/// `localPty:uninstallAllAutoReplies` - clear every session auto-reply rule
	/// and return `null`.
	LocalPTYUninstallAllAutoReplies,

	/// `localPty:updateIcon` - terminal icon update acknowledged with `null`.
	LocalPTYUpdateIcon,

	/// `localPty:updateProperty` - store a PTY property (title/override name or
	/// shell type), emit the property change and acknowledge with `null`.
	LocalPTYUpdateProperty { terminal_id:u64, property_id:u64, value:String },

	/// `localPty:updateTitle` - terminal title update acknowledged with
	/// `null`.
	LocalPTYUpdateTitle,

	/// `localPty:write` - write text to the stdin of a terminal and return
	/// `null`.
	LocalPTYWrite { terminal_id:u64, text:String },

	/// `notification:endProgress` - end a notification progress item and
	/// return `null`.
	NotificationEndProgress { id:String },

	/// `notification:show` - emit a notification and return its minted id.
	NotificationShow {
		message:String,

		severity:String,

		actions:serde_json::Value,
	},

	/// `notification:showProgress` - begin a notification progress item and
	/// return its minted id.
	NotificationShowProgress { title:String, cancellable:bool },

	/// `notification:updateProgress` - update a notification progress item and
	/// return `null`.
	NotificationUpdateProgress { id:String, increment:f64, message:String },

	/// `output:appendLine` - append one line to an output channel and return
	/// `null`.
	OutputAppendLine { channel:String, text:String },

	/// `output:clear` - clear an output channel and return `null`.
	OutputClear { channel:String },

	/// `output:create` - create an output channel and return `{ channelName }`.
	OutputCreate { channel:String },

	/// `output:dispose` - dispose an output channel and return `null`.
	OutputDispose { channel:String },

	/// `output:replace` - replace an output channel's content and return
	/// `null`.
	OutputReplace { channel:String, text:String },

	/// `output:show` - show an output channel and return `null`.
	OutputShow { channel:String },

	/// `progress:begin` - begin a progress report and return its minted id.
	ProgressBegin { location:String, title:String, cancellable:bool },

	/// `progress:end` - end a progress report and return `null`.
	ProgressEnd { id:String },

	/// `scm:getSourceControls` - return an empty list; the stock renderer owns
	/// SCM providers.
	SCMGetSourceControls,

	/// `scm:setActiveProvider` - acknowledge the legacy wire without keeping a
	/// Mountain mirror and return `null`.
	SCMSetActiveProvider { handle:u64 },

	/// `search:cancel` - cancel the active search with the given optional id
	/// and acknowledge with `null`.
	SearchCancel { search_id:serde_json::Value },

	/// `search:clearCache` - drop every cached find-files result and
	/// acknowledge with `null`.
	SearchClearCache,

	/// `search:fileSearch` - alias of `search:findFiles`.
	SearchFileSearch { arguments:Vec<serde_json::Value> },

	/// `search:findFiles` - find workspace files matching the positional
	/// include/exclude/options slots.
	SearchFindFiles { arguments:Vec<serde_json::Value> },

	/// `search:findInFiles` - text search described by an object query or
	/// positional pattern slots.
	SearchFindInFiles { arguments:Vec<serde_json::Value> },

	/// `search:onDidChangeResult` - search result-change subscription
	/// acknowledged with `null`.
	SearchOnDidChangeResult,

	/// `search:searchFile` - alias of `search:findFiles`.
	SearchSearchFile { arguments:Vec<serde_json::Value> },

	/// `search:searchText` - alias of `search:findInFiles`.
	SearchSearchText { arguments:Vec<serde_json::Value> },

	/// `search:textSearch` - alias of `search:findInFiles`.
	SearchTextSearch { arguments:Vec<serde_json::Value> },

	/// `storage:close` - client-side storage dispose acknowledged with `null`.
	StorageClose,

	/// `storage:delete` - delete one global storage key.
	StorageDelete { key:String },

	/// `storage:get` - read one workspace storage key.
	StorageGet { key:String },

	/// `storage:getItems` - bulk-read the storage scope selected by the
	/// optional request object.
	StorageGetItems { request:serde_json::Value },

	/// `storage:isUsed` - answer whether a path is inside an active storage
	/// directory.
	StorageIsUsed { request:serde_json::Value },

	/// `storage:keys` - list every global storage key.
	StorageKeys,

	/// `storage:logStorage` - storage log/event mirror acknowledged with
	/// `null`.
	StorageLogStorage { payload:serde_json::Value },

	/// `storage:onDidChangeItems` - storage item change notification mirrored
	/// on `sky://storage/changed` and acknowledged with `null`.
	StorageOnDidChangeItems { payload:serde_json::Value },

	/// `storage:optimize` - flush pending debounced storage writes and
	/// acknowledge with `null`.
	StorageOptimize,

	/// `storage:set` - write one workspace storage key.
	StorageSet { key:String, value:serde_json::Value },

	/// `storage:updateItems` - apply bulk inserts/deletes to the selected
	/// storage scope and acknowledge with `null`.
	StorageUpdateItems { request:serde_json::Value },

	/// `tasks:executeTask` - resolve and execute one task (local shell/process
	/// spawn or provider relay) from the raw first positional argument (`null`
	/// when absent).
	TasksExecuteTask { task:serde_json::Value },

	/// `tasks:getTaskExecution` - read the stored task execution identified by
	/// the raw first positional argument (`null` when absent), or `null`.
	TasksGetTaskExecution { request:serde_json::Value },

	/// `tasks:getTasks` - fetch tasks from the registered providers using the
	/// raw first positional argument as the filter (`null` when absent).
	TasksGetTasks { filter:serde_json::Value },

	/// `process:getArch` - process architecture (`x64`, `arm64` or `ia32`).
	ProcessGetArch,

	/// `process:getCpuInfo` - single-entry `os.cpus()`-shaped CPU info array.
	ProcessGetCPUInfo,

	/// `process:getExecPath` - path of the current executable.
	ProcessGetExecPath,

	/// `process:getMemoryInfo` - Electron-shaped resident memory counters in
	/// kilobytes.
	ProcessGetMemoryInfo,

	/// `process:getPid` - current process id.
	ProcessGetPID,

	/// `process:getPlatform` - process platform (`win32`, `darwin` or
	/// `linux`).
	ProcessGetPlatform,

	/// `terminal:create` - spawn a terminal from the optional options object
	/// and return the provider response.
	TerminalCreate { options:serde_json::Value },

	/// `terminal:dispose` - dispose the terminal id and return `null`.
	TerminalDispose { terminal_id:u64 },

	/// `terminal:hide` - hide the terminal panel without disposing it and
	/// return `null`.
	TerminalHide { terminal_id:u64 },

	/// `terminal:sendText` - write text to the stdin of a terminal and return
	/// `null`.
	TerminalSendText { terminal_id:u64, text:String },

	/// `terminal:show` - show a terminal with an optional focus flag and
	/// return `null`.
	TerminalShow { terminal_id:u64, preserve_focus:bool },

	/// `themes:getActive` - read the active color theme descriptor.
	ThemesGetActive,

	/// `themes:list` - list the built-in color themes.
	ThemesList,

	/// `themes:set` - persist `workbench.colorTheme`, emit the theme change and
	/// notify Cocoon, returning `null`.
	ThemesSet { theme_id:String },

	/// `window:getActiveWindowCount` - active window count (always `1`).
	WindowGetActiveWindowCount,

	/// `window:setTitle` - set the main window title (empty titles are
	/// ignored) and return `null`.
	WindowSetTitle { title:String },

	/// `workbench:getConfiguration` - read the merged workbench configuration.
	WorkbenchGetConfiguration,

	/// `workingCopy:getAllDirty` - list the URIs of dirty working copies.
	WorkingCopyGetAllDirty,

	/// `workingCopy:getDirtyCount` - count the dirty working copies.
	WorkingCopyGetDirtyCount,

	/// `workingCopy:isDirty` - report whether one URI is marked dirty.
	WorkingCopyIsDirty { uri:String },

	/// `workingCopy:setDirty` - mark one URI dirty (`true`, the default) or
	/// clean (`false`) and return `null`.
	WorkingCopySetDirty { uri:String, dirty:bool },

	/// `workspaces:addFolder` - append one workspace folder and notify.
	WorkspacesAddFolder { uri:String, name:serde_json::Value },

	/// `workspaces:addRecentlyOpened` - prepend and dedupe recently-opened
	/// workspace/file entries (capped at 50 each) in `RecentlyOpened.json` and
	/// acknowledge with `null`.
	WorkspacesAddRecentlyOpened { entries:Vec<serde_json::Value> },

	/// `workspaces:addWorkSpaceFolders` - alias of `workspaces:addFolder`.
	WorkspacesAddWorkSpaceFolders { uri:String, name:serde_json::Value },

	/// `workspaces:clearRecentlyOpened` - empty the recently-opened workspace
	/// and file lists in `RecentlyOpened.json` and acknowledge with `null`.
	WorkspacesClearRecentlyOpened,

	/// `workspaces:createUntitledWorkspace` - write a fresh empty untitled
	/// `.code-workspace` file and return `{ configPath, id }`.
	WorkspacesCreateUntitledWorkspace,

	/// `workspaces:deleteUntitledWorkspace` - remove the untitled
	/// `.code-workspace` file named by the raw first positional argument and
	/// acknowledge with `null`.
	WorkspacesDeleteUntitledWorkspace { target:serde_json::Value },

	/// `workspaces:enterWorkspace` - load the `.code-workspace` file named by
	/// the raw first positional argument, replace the folders, emit the
	/// workspace enter event and acknowledge with `null`.
	WorkspacesEnterWorkspace { target:serde_json::Value },

	/// `workspaces:getDirtyWorkspaces` - list the URIs of dirty working
	/// copies.
	WorkspacesGetDirtyWorkspaces,

	/// `workspaces:getFolders` - list the workspace folders.
	WorkspacesGetFolders,

	/// `workspaces:getName` - display name of the first workspace folder, or
	/// `null`.
	WorkspacesGetName,

	/// `workspaces:getWorkSpaceName` - label of the first workspace folder.
	WorkspacesGetWorkSpaceName,

	/// `workspaces:getWorkspace` - alias of `workspaces:getFolders`.
	WorkspacesGetWorkspace,

	/// `workspaces:getWorkspaceFolders` - alias of `workspaces:getFolders`.
	WorkspacesGetWorkspaceFolders,

	/// `workspaces:getWorkspaceIdentifier` - identifier of the first workspace
	/// folder, or `null`.
	WorkspacesGetWorkspaceIdentifier,

	/// `workspaces:getRecentlyOpened` - read `RecentlyOpened.json` (or the
	/// empty envelope when missing/invalid).
	WorkspacesGetRecentlyOpened,

	/// `workspaces:removeFolder` - remove workspace folders by URI and
	/// re-index the rest.
	WorkspacesRemoveFolder { uri:String },

	/// `workspaces:removeRecentlyOpened` - remove one URI from the
	/// recently-opened workspace and file lists in `RecentlyOpened.json` and
	/// acknowledge with `null`.
	WorkspacesRemoveRecentlyOpened { uri:String },

	/// `workspaces:removeWorkSpaceFolders` - alias of
	/// `workspaces:removeFolder`.
	WorkspacesRemoveWorkSpaceFolders { uri:String },
}

pub mod Descriptor;

pub mod Wire;
