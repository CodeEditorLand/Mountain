//! # LibraryMountain::IPC::CommandRuntime::Command::Domain: typed non-file command
//!
//! ## Contract
//!
//! - `Enum` has one variant per `ReactorDomainCommands` descriptor row (158):
//!   the runtime-free acknowledgements/reads, the runtime-dependent
//!   configuration, storage, workspace, search, `localPty` and `terminal` rows,
//!   the application-handle-only `Output*`, `Notification*`, `Progress*` and
//!   `WindowSetTitle` rows, the native `Commands*`, `Debug*`, `SCM*`,
//!   `Themes*`, `WorkingCopy*`, `Keybinding*`, `Decorations*` and `Git*` rows
//!   and the `LocalPTY*` rows; every variant's doc comment names its canonical
//!   wire in backticks.
//! - `wire()` returns the matching `Store::Foundation::Vocabulary::IPC`
//!   constant and `descriptor()` returns the static descriptor for that wire.
//!
//! ## Limits
//!
//! - Polymorphic slots stay `JSON` and are validated by the existing handler;
//!   the full positional vectors carried verbatim by the search, `localPty`,
//!   `git` and workspace rows keep the handlers' own acceptance rules. The
//!   decode rules and defaults are documented on `Decode::Fn` and
//!   `Decode::Remaining`.

#[derive(Clone, Debug, PartialEq)]
pub enum Enum {
	/// `commands:getAll` - list every registered command identifier.
	CommandsGetAll,

	/// `commands:execute` - execute a command with the post-id arguments
	/// forwarded as one positional array and return the command result.
	CommandsExecute { command_id: String, arguments: Vec<serde_json::Value> },

	/// `commands:executeCommand` - alias of `commands:execute`.
	CommandsExecuteCommand {
		command_id: String,

		arguments: Vec<serde_json::Value>,
	},

	/// `commands:getCommands` - alias of `commands:getAll`.
	CommandsGetCommands,

	/// `configuration:get` - read one configuration value (or the whole
	/// configuration when the key is absent or `null`).
	ConfigurationGet { key: serde_json::Value },

	/// `configuration:getValue` - alias of `configuration:get`.
	ConfigurationGetValue { key: serde_json::Value },

	/// `configuration:inspect` - read the per-scope configuration values for
	/// one key plus optional overrides.
	ConfigurationInspect {
		key: serde_json::Value,

		overrides: serde_json::Value,
	},

	/// `configuration:lookup` - alias of `configuration:get`.
	ConfigurationLookup { key: serde_json::Value },

	/// `configuration:onDidChange` - inbound configuration change notification
	/// acknowledged with `null`.
	ConfigurationOnDidChange,

	/// `configuration:update` - write one user configuration value.
	ConfigurationUpdate { key: String, value: serde_json::Value },

	/// `configuration:updateValue` - alias of `configuration:update`.
	ConfigurationUpdateValue { key: String, value: serde_json::Value },

	/// `debug:addBreakpoints` - add the optional breakpoint list and return
	/// `null` (or the empty-list acknowledgement).
	DebugAddBreakpoints { breakpoints: serde_json::Value },

	/// `debug:asDebugSourceUri` - resolve a DAP `Source` and optional session
	/// id to a `file:` URI, a `debug:sourceReference` URI or `null`.
	DebugAsDebugSourceURI { source: serde_json::Value, session_id: String },

	/// `debug:getBreakpoints` - list the stored breakpoints.
	DebugGetBreakpoints,

	/// `debug:removeBreakpoints` - remove the optional breakpoint list and
	/// return `null` (or the empty-list acknowledgement).
	DebugRemoveBreakpoints { breakpoints: serde_json::Value },

	/// `decorations:clear` - clear the cached decoration for one URI and
	/// return `null`.
	DecorationsClear { uri: String },

	/// `decorations:getMany` - read the cached decorations for the given URI
	/// strings as an object keyed by URI.
	DecorationsGetMany { uris: Vec<String> },

	/// `decorations:set` - store one cached decoration for a URI and return
	/// `null`.
	DecorationsSet { uri: String, decoration: serde_json::Value },

	/// `environment:get` - read one process environment variable as a JSON
	/// string.
	EnvironmentGet { key: String },

	/// `git:cancel` - cancel the in-flight git operation for the verbatim
	/// positional argument vector and acknowledge with `null`.
	GitCancel { arguments: Vec<serde_json::Value> },

	/// `git:checkout` - check out a treeish (optionally detached) from the
	/// verbatim positional argument vector and acknowledge with `null`.
	GitCheckout { arguments: Vec<serde_json::Value> },

	/// `git:clone` - clone a repository from the verbatim positional argument
	/// vector and acknowledge with `null`.
	GitClone { arguments: Vec<serde_json::Value> },

	/// `git:exec` - run one git subcommand from the verbatim object or
	/// positional argument vector and return `{ exitCode, stdout, stderr }`.
	GitExec { arguments: Vec<serde_json::Value> },

	/// `git:fetch` - fetch a repository from the verbatim positional argument
	/// vector and acknowledge with `null`.
	GitFetch { arguments: Vec<serde_json::Value> },

	/// `git:isAvailable` - report whether a `git` executable is available.
	GitIsAvailable { arguments: Vec<serde_json::Value> },

	/// `git:pull` - fast-forward pull a repository from the verbatim
	/// positional argument vector and return whether `HEAD` changed.
	GitPull { arguments: Vec<serde_json::Value> },

	/// `git:push` - push a repository (with optional extra arguments) from the
	/// verbatim positional argument vector and return `true`.
	GitPush { arguments: Vec<serde_json::Value> },

	/// `git:revListCount` - count commits in a revision range from the
	/// verbatim positional argument vector.
	GitRevListCount { arguments: Vec<serde_json::Value> },

	/// `git:revParse` - resolve a reference from the verbatim positional
	/// argument vector and return the trimmed output.
	GitRevParse { arguments: Vec<serde_json::Value> },

	/// `keybinding:add` - register one dynamic keybinding (replacing any
	/// existing dynamic entry for the same command) and return `null`.
	KeybindingAdd {
		command_id: String,

		keybinding: String,

		when: Option<String>,
	},

	/// `keybinding:evaluateWhen` - evaluate a when clause against the optional
	/// context object (or the provider's live context) and return a boolean.
	KeybindingEvaluateWhen {
		clause: Option<String>,

		context: Option<serde_json::Value>,
	},

	/// `keybinding:getAll` - list every dynamic keybinding entry.
	KeybindingGetAll,

	/// `keybinding:lookup` - return the key expression stored for a command id,
	/// or `null`.
	KeybindingLookup { command_id: String },

	/// `keybinding:remove` - remove every dynamic keybinding for a command id
	/// and return `null`.
	KeybindingRemove { command_id: String },

	/// `keybinding:resolve` - resolve the highest-ranked keybinding rule for a
	/// key expression and optional context object, or `null`.
	KeybindingResolve { key_expression: String, context: serde_json::Value },

	/// `localPty:acknowledgeDataEvent` - xterm flow-control heartbeat
	/// acknowledged with `null`.
	LocalPTYAcknowledgeDataEvent,

	/// `localPty:acceptDetachInstanceReply` - detached-instance reply
	/// acknowledged with `null`.
	LocalPTYAcceptDetachInstanceReply,

	/// `localPty:attachToProcess` - report the live `{ id, pid }` for a
	/// terminal from the verbatim argument vector, or `null`.
	LocalPTYAttachToProcess { arguments: Vec<serde_json::Value> },

	/// `localPty:clearBuffer` - drop the replay buffer for the terminal id and
	/// return `null`.
	LocalPTYClearBuffer { terminal_id: u64 },

	/// `localPty:createProcess` - spawn a terminal from the verbatim positional
	/// create arguments and return its bare positive integer id.
	LocalPTYCreateProcess { arguments: Vec<serde_json::Value> },

	/// `localPty:detachFromProcess` - acknowledge a workbench detach from the
	/// verbatim argument vector without altering the terminal and return
	/// `null`.
	LocalPTYDetachFromProcess { arguments: Vec<serde_json::Value> },

	/// `localPty:dispose` - dispose the terminal id and return `null`.
	LocalPTYDispose { terminal_id: u64 },

	/// `localPty:freePortKillProcess` - kill the process listening on the port
	/// on Unix (no-op elsewhere) and acknowledge with `null`.
	LocalPTYFreePortKillProcess { port: u64 },

	/// `localPty:getBackendOS` - backend operating-system enum (`1` = macOS,
	/// `2` = Linux, `3` = Windows).
	LocalPTYGetBackendOS,

	/// `localPty:getCwd` - current working directory of the terminal process
	/// (live `lsof` on Unix with recorded fallback), or `null`.
	LocalPTYGetCWD { terminal_id: u64 },

	/// `localPty:getDefaultSystemShell` - default shell path as a JSON string.
	LocalPTYGetDefaultSystemShell,

	/// `localPty:getEnvironment` - snapshot of the process environment as a
	/// JSON object.
	LocalPTYGetEnvironment,

	/// `localPty:getInitialCwd` - recorded working directory of the terminal
	/// state, or `null`.
	LocalPTYGetInitialCWD { terminal_id: u64 },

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
	LocalPTYGetRevivedPTYNewID { old_id: u64 },

	/// `localPty:getTerminalLayoutInfo` - read the persisted terminal layout
	/// snapshot, or `null` when absent or unreadable.
	LocalPTYGetTerminalLayoutInfo,

	/// `localPty:getWslPath` - WSL path translation acknowledged with `null`.
	LocalPTYGetWslPath,

	/// `localPty:input` - write text to the stdin of a terminal and return
	/// `null`.
	LocalPTYInput { terminal_id: u64, text: String },

	/// `localPty:installAutoReply` - install one session auto-reply rule from
	/// the verbatim object or positional argument vector and return `null`.
	LocalPTYInstallAutoReply { arguments: Vec<serde_json::Value> },

	/// `localPty:listProcesses` - list live terminals as `IProcessDetails`
	/// JSON objects.
	LocalPTYListProcesses,

	/// `localPty:orphanQuestionReply` - orphan-question reply acknowledged
	/// with `null`.
	LocalPTYOrphanQuestionReply,

	/// `localPty:processBinary` - forward raw binary input to a terminal's
	/// stdin and return `null`.
	LocalPTYProcessBinary { terminal_id: u64, text: String },

	/// `localPty:refreshProperty` - read a PTY property (`0` = cwd string, `1`
	/// = process id number) or `null`.
	LocalPTYRefreshProperty { terminal_id: u64, property_id: u64 },

	/// `localPty:requestDetachInstance` - detached-instance request
	/// acknowledged with `null`.
	LocalPTYRequestDetachInstance,

	/// `localPty:reviveTerminalProcesses` - respawn serialized terminals from
	/// the verbatim positional argument vector and acknowledge with `null`.
	LocalPTYReviveTerminalProcesses { arguments: Vec<serde_json::Value> },

	/// `localPty:reduceConnectionGraceTime` - grace-time hint acknowledged
	/// with `null`.
	LocalPTYReduceConnectionGraceTime,

	/// `localPty:resize` - resize a PTY from the verbatim object or positional
	/// arguments and return `null`.
	LocalPTYResize { arguments: Vec<serde_json::Value> },

	/// `localPty:sendSignal` - send a signal name or number to the terminal's
	/// process (Unix `kill -s`; no-op elsewhere) and return `null`.
	LocalPTYSendSignal { terminal_id: u64, signal: String },

	/// `localPty:serializeTerminalState` - snapshot active terminals as
	/// `ISerializedTerminalState` JSON objects.
	LocalPTYSerializeTerminalState,

	/// `localPty:setActive` - report the active terminal id (or `None` when no
	/// terminal is active) to Cocoon and acknowledge with `null`.
	LocalPTYSetActive { terminal_id: Option<i64> },

	/// `localPty:setCwd` - record the terminal's reported working directory and
	/// notify Cocoon; empty directories are ignored. Acknowledges with `null`.
	LocalPTYSetCWD { terminal_id: i64, cwd: String },

	/// `localPty:setInteracted` - report the terminal interaction state payload
	/// to Cocoon and acknowledge with `null`.
	LocalPTYSetInteracted { payload: serde_json::Value },

	/// `localPty:setNextCommandId` - next-command id hint acknowledged with
	/// `null`.
	LocalPTYSetNextCommandID,

	/// `localPty:setParentWindow` - parent-window hint acknowledged with
	/// `null`.
	LocalPTYSetParentWindow,

	/// `localPty:setShellIntegrationActive` - report shell-integration
	/// activation for the terminal id to Cocoon and acknowledge with `null`.
	LocalPTYSetShellIntegrationActive { terminal_id: i64 },

	/// `localPty:setTerminalLayoutInfo` - persist the optional terminal layout
	/// payload and return `null`.
	LocalPTYSetTerminalLayoutInfo { payload: serde_json::Value },

	/// `localPty:setUnicodeVersion` - Unicode version hint acknowledged with
	/// `null`.
	LocalPTYSetUnicodeVersion,

	/// `localPty:shellExecutionEnd` - report a finished shell execution payload
	/// to Cocoon and acknowledge with `null`.
	LocalPTYShellExecutionEnd { payload: serde_json::Value },

	/// `localPty:shellExecutionStart` - report a started shell execution
	/// payload to Cocoon and acknowledge with `null`.
	LocalPTYShellExecutionStart { payload: serde_json::Value },

	/// `localPty:shutdown` - dispose the terminal id and return `null`.
	LocalPTYShutdown { terminal_id: u64 },

	/// `localPty:shutdownAll` - dispose every active terminal and return
	/// `null`.
	LocalPTYShutdownAll,

	/// `localPty:spawn` - spawn a terminal from the optional options object
	/// and return the provider response.
	LocalPTYSpawn { options: serde_json::Value },

	/// `localPty:start` - mark the terminal started, replay its buffered output
	/// as terminal data and acknowledge with `null`.
	LocalPTYStart { terminal_id: u64 },

	/// `localPty:uninstallAllAutoReplies` - clear every session auto-reply rule
	/// and return `null`.
	LocalPTYUninstallAllAutoReplies,

	/// `localPty:updateIcon` - terminal icon update acknowledged with `null`.
	LocalPTYUpdateIcon,

	/// `localPty:updateProperty` - store a PTY property (title/override name or
	/// shell type), emit the property change and acknowledge with `null`.
	LocalPTYUpdateProperty { terminal_id: u64, property_id: u64, value: String },

	/// `localPty:updateTitle` - terminal title update acknowledged with
	/// `null`.
	LocalPTYUpdateTitle,

	/// `localPty:write` - write text to the stdin of a terminal and return
	/// `null`.
	LocalPTYWrite { terminal_id: u64, text: String },

	/// `notification:endProgress` - end a notification progress item and
	/// return `null`.
	NotificationEndProgress { id: String },

	/// `notification:show` - emit a notification and return its minted id.
	NotificationShow {
		message: String,

		severity: String,

		actions: serde_json::Value,
	},

	/// `notification:showProgress` - begin a notification progress item and
	/// return its minted id.
	NotificationShowProgress { title: String, cancellable: bool },

	/// `notification:updateProgress` - update a notification progress item and
	/// return `null`.
	NotificationUpdateProgress { id: String, increment: f64, message: String },

	/// `output:appendLine` - append one line to an output channel and return
	/// `null`.
	OutputAppendLine { channel: String, text: String },

	/// `output:clear` - clear an output channel and return `null`.
	OutputClear { channel: String },

	/// `output:create` - create an output channel and return `{ channelName }`.
	OutputCreate { channel: String },

	/// `output:dispose` - dispose an output channel and return `null`.
	OutputDispose { channel: String },

	/// `output:replace` - replace an output channel's content and return
	/// `null`.
	OutputReplace { channel: String, text: String },

	/// `output:show` - show an output channel and return `null`.
	OutputShow { channel: String },

	/// `progress:begin` - begin a progress report and return its minted id.
	ProgressBegin { location: String, title: String, cancellable: bool },

	/// `progress:end` - end a progress report and return `null`.
	ProgressEnd { id: String },

	/// `scm:getSourceControls` - return an empty list; the stock renderer owns
	/// SCM providers.
	SCMGetSourceControls,

	/// `scm:setActiveProvider` - acknowledge the legacy wire without keeping a
	/// Mountain mirror and return `null`.
	SCMSetActiveProvider { handle: u64 },

	/// `search:cancel` - cancel the active search with the given optional id
	/// and acknowledge with `null`.
	SearchCancel { search_id: serde_json::Value },

	/// `search:clearCache` - drop every cached find-files result and
	/// acknowledge with `null`.
	SearchClearCache,

	/// `search:fileSearch` - alias of `search:findFiles`.
	SearchFileSearch { arguments: Vec<serde_json::Value> },

	/// `search:findFiles` - find workspace files matching the positional
	/// include/exclude/options slots.
	SearchFindFiles { arguments: Vec<serde_json::Value> },

	/// `search:findInFiles` - text search described by an object query or
	/// positional pattern slots.
	SearchFindInFiles { arguments: Vec<serde_json::Value> },

	/// `search:onDidChangeResult` - search result-change subscription
	/// acknowledged with `null`.
	SearchOnDidChangeResult,

	/// `search:searchFile` - alias of `search:findFiles`.
	SearchSearchFile { arguments: Vec<serde_json::Value> },

	/// `search:searchText` - alias of `search:findInFiles`.
	SearchSearchText { arguments: Vec<serde_json::Value> },

	/// `search:textSearch` - alias of `search:findInFiles`.
	SearchTextSearch { arguments: Vec<serde_json::Value> },

	/// `storage:close` - client-side storage dispose acknowledged with `null`.
	StorageClose,

	/// `storage:delete` - delete one global storage key.
	StorageDelete { key: String },

	/// `storage:get` - read one workspace storage key.
	StorageGet { key: String },

	/// `storage:getItems` - bulk-read the storage scope selected by the
	/// optional request object.
	StorageGetItems { request: serde_json::Value },

	/// `storage:isUsed` - answer whether a path is inside an active storage
	/// directory.
	StorageIsUsed { request: serde_json::Value },

	/// `storage:keys` - list every global storage key.
	StorageKeys,

	/// `storage:logStorage` - storage log/event mirror acknowledged with
	/// `null`.
	StorageLogStorage { payload: serde_json::Value },

	/// `storage:onDidChangeItems` - storage item change notification mirrored
	/// on `sky://storage/changed` and acknowledged with `null`.
	StorageOnDidChangeItems { payload: serde_json::Value },

	/// `storage:optimize` - flush pending debounced storage writes and
	/// acknowledge with `null`.
	StorageOptimize,

	/// `storage:set` - write one workspace storage key.
	StorageSet { key: String, value: serde_json::Value },

	/// `storage:updateItems` - apply bulk inserts/deletes to the selected
	/// storage scope and acknowledge with `null`.
	StorageUpdateItems { request: serde_json::Value },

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
	TerminalCreate { options: serde_json::Value },

	/// `terminal:dispose` - dispose the terminal id and return `null`.
	TerminalDispose { terminal_id: u64 },

	/// `terminal:hide` - hide the terminal panel without disposing it and
	/// return `null`.
	TerminalHide { terminal_id: u64 },

	/// `terminal:sendText` - write text to the stdin of a terminal and return
	/// `null`.
	TerminalSendText { terminal_id: u64, text: String },

	/// `terminal:show` - show a terminal with an optional focus flag and
	/// return `null`.
	TerminalShow { terminal_id: u64, preserve_focus: bool },

	/// `themes:getActive` - read the active color theme descriptor.
	ThemesGetActive,

	/// `themes:list` - list the built-in color themes.
	ThemesList,

	/// `themes:set` - persist `workbench.colorTheme`, emit the theme change and
	/// notify Cocoon, returning `null`.
	ThemesSet { theme_id: String },

	/// `window:getActiveWindowCount` - active window count (always `1`).
	WindowGetActiveWindowCount,

	/// `window:setTitle` - set the main window title (empty titles are
	/// ignored) and return `null`.
	WindowSetTitle { title: String },

	/// `workbench:getConfiguration` - read the merged workbench configuration.
	WorkbenchGetConfiguration,

	/// `workingCopy:getAllDirty` - list the URIs of dirty working copies.
	WorkingCopyGetAllDirty,

	/// `workingCopy:getDirtyCount` - count the dirty working copies.
	WorkingCopyGetDirtyCount,

	/// `workingCopy:isDirty` - report whether one URI is marked dirty.
	WorkingCopyIsDirty { uri: String },

	/// `workingCopy:setDirty` - mark one URI dirty (`true`, the default) or
	/// clean (`false`) and return `null`.
	WorkingCopySetDirty { uri: String, dirty: bool },

	/// `workspaces:addFolder` - append one workspace folder and notify.
	WorkspacesAddFolder { uri: String, name: serde_json::Value },

	/// `workspaces:addRecentlyOpened` - prepend and dedupe recently-opened
	/// workspace/file entries (capped at 50 each) in `RecentlyOpened.json` and
	/// acknowledge with `null`.
	WorkspacesAddRecentlyOpened { entries: Vec<serde_json::Value> },

	/// `workspaces:addWorkSpaceFolders` - alias of `workspaces:addFolder`.
	WorkspacesAddWorkSpaceFolders { uri: String, name: serde_json::Value },

	/// `workspaces:clearRecentlyOpened` - empty the recently-opened workspace
	/// and file lists in `RecentlyOpened.json` and acknowledge with `null`.
	WorkspacesClearRecentlyOpened,

	/// `workspaces:createUntitledWorkspace` - write a fresh empty untitled
	/// `.code-workspace` file and return `{ configPath, id }`.
	WorkspacesCreateUntitledWorkspace,

	/// `workspaces:deleteUntitledWorkspace` - remove the untitled
	/// `.code-workspace` file named by the raw first positional argument and
	/// acknowledge with `null`.
	WorkspacesDeleteUntitledWorkspace { target: serde_json::Value },

	/// `workspaces:enterWorkspace` - load the `.code-workspace` file named by
	/// the raw first positional argument, replace the folders, emit the
	/// workspace enter event and acknowledge with `null`.
	WorkspacesEnterWorkspace { target: serde_json::Value },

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
	WorkspacesRemoveFolder { uri: String },

	/// `workspaces:removeRecentlyOpened` - remove one URI from the
	/// recently-opened workspace and file lists in `RecentlyOpened.json` and
	/// acknowledge with `null`.
	WorkspacesRemoveRecentlyOpened { uri: String },

	/// `workspaces:removeWorkSpaceFolders` - alias of
	/// `workspaces:removeFolder`.
	WorkspacesRemoveWorkSpaceFolders { uri: String },
}

pub mod Descriptor;
