//! # LibraryMountain::IPC::ReactorDomainCommands::Descriptor::All: static non-file command descriptor table
//!
//! ## Contract
//!
//! - `Fn() -> &'static [CommandDescriptor::Struct]` returns the 161 descriptors
//!   in strict ascending wire order so `Find::Fn` can binary-search the table.
//!   The rows cover:
//!   - commands: `commands:execute`, `commands:executeCommand`,
//!     `commands:getAll`, `commands:getCommands`;
//!   - configuration: `configuration:get`, `configuration:getValue`,
//!     `configuration:inspect`, `configuration:lookup`,
//!     `configuration:onDidChange`, `configuration:update`,
//!     `configuration:updateValue`, `workbench:getConfiguration`;
//!   - debug: `debug:addBreakpoints`, `debug:asDebugSourceUri`,
//!     `debug:getBreakpoints`, `debug:removeBreakpoints`;
//!   - decorations: `decorations:clear`, `decorations:getMany`,
//!     `decorations:set`;
//!   - environment: `environment:get`;
//!   - git: `git:cancel`, `git:checkout`, `git:clone`, `git:exec`, `git:fetch`,
//!     `git:isAvailable`, `git:pull`, `git:push`, `git:revListCount`,
//!     `git:revParse`;
//!   - keybinding: `keybinding:add`, `keybinding:evaluateWhen`,
//!     `keybinding:getAll`, `keybinding:lookup`, `keybinding:remove`,
//!     `keybinding:resolve`;
//!   - localPty: `localPty:acceptDetachInstanceReply`, `:acknowledgeDataEvent`,
//!     `:attachToProcess`, `:clearBuffer`, `:createProcess`,
//!     `:detachFromProcess`, `:dispose`, `:freePortKillProcess`,
//!     `:getBackendOS`, `:getCwd`, `:getDefaultSystemShell`, `:getEnvironment`,
//!     `:getInitialCwd`, `:getLatency`, `:getPerformanceMarks`, `:getProfiles`,
//!     `:getRevivedPtyNewId`, `:getTerminalLayoutInfo`, `:getWslPath`,
//!     `:input`, `:installAutoReply`, `:listProcesses`, `:orphanQuestionReply`,
//!     `:processBinary`, `:reduceConnectionGraceTime`, `:refreshProperty`,
//!     `:requestDetachInstance`, `:resize`, `:reviveTerminalProcesses`,
//!     `:sendSignal`, `:serializeTerminalState`, `:setActive`, `:setCwd`,
//!     `:setInteracted`, `:setNextCommandId`, `:setParentWindow`,
//!     `:setShellIntegrationActive`, `:setTerminalLayoutInfo`,
//!     `:setUnicodeVersion`, `:shellExecutionEnd`, `:shellExecutionStart`,
//!     `:shutdown`, `:shutdownAll`, `:spawn`, `:start`,
//!     `:uninstallAllAutoReplies`, `:updateIcon`, `:updateProperty`,
//!     `:updateTitle`, `:write`;
//!   - notification: `notification:endProgress`, `notification:show`,
//!     `notification:showProgress`, `notification:updateProgress`;
//!   - output: `output:appendLine`, `output:clear`, `output:create`,
//!     `output:dispose`, `output:replace`, `output:show`;
//!   - process: `process:getArch`, `process:getCpuInfo`, `process:getExecPath`,
//!     `process:getMemoryInfo`, `process:getPid`, `process:getPlatform`;
//!   - progress: `progress:begin`, `progress:end`;
//!   - scm: `scm:getSourceControls`, `scm:setActiveProvider`;
//!   - search: `search:cancel`, `search:clearCache`, `search:fileSearch`,
//!     `search:findFiles`, `search:findInFiles`, `search:onDidChangeResult`,
//!     `search:searchFile`, `search:searchText`, `search:textSearch`;
//!   - storage: `storage:close`, `storage:delete`, `storage:get`,
//!     `storage:getItems`, `storage:isUsed`, `storage:keys`,
//!     `storage:logStorage`, `storage:onDidChangeItems`, `storage:optimize`,
//!     `storage:set`, `storage:updateItems`;
//!   - tasks: `tasks:executeTask`, `tasks:getTaskExecution`, `tasks:getTasks`;
//!   - terminal: `terminal:create`, `terminal:dispose`, `terminal:hide`,
//!     `terminal:sendText`, `terminal:show`;
//!   - themes: `themes:getActive`, `themes:list`, `themes:set`;
//!   - window: `window:getActiveWindowCount`, `window:setTitle`;
//!   - workingCopy: `workingCopy:getAllDirty`, `workingCopy:getDirtyCount`,
//!     `workingCopy:isDirty`, `workingCopy:setDirty`;
//!   - workspaces: `workspaces:addFolder`, `workspaces:addRecentlyOpened`,
//!     `workspaces:addWorkSpaceFolders`, `workspaces:clearRecentlyOpened`,
//!     `workspaces:createUntitledWorkspace`,
//!     `workspaces:deleteUntitledWorkspace`, `workspaces:enterWorkspace`,
//!     `workspaces:getDirtyWorkspaces`, `workspaces:getFolders`,
//!     `workspaces:getName`, `workspaces:getRecentlyOpened`,
//!     `workspaces:getWorkSpaceName`, `workspaces:getWorkspace`,
//!     `workspaces:getWorkspaceFolders`, `workspaces:getWorkspaceIdentifier`,
//!     `workspaces:removeFolder`, `workspaces:removeRecentlyOpened`,
//!     `workspaces:removeWorkSpaceFolders`.
//! - The rows are authored once as compact `Row::Struct` policy in `Rows::ROWS`
//!   and expanded by `Expand::All` at compile time: each descriptor's `wire` is
//!   `channel.AsStr()` (the same string as the
//!   `Store::Foundation::Vocabulary::IPC` constant for that wire), its `lane`
//!   is `Lane::From_Priority(channel.Priority())`, `result` is always
//!   `ResultKind::JSON`, `cancel` is always `CancelPolicy::None`,
//!   `feature_gate` is always `Some("ReactorDomainCommands")` and `fallback` is
//!   always `Fallback::Legacy`. No derived column is hand-declared per row, so
//!   the metadata cannot drift from `Common::IPC::Channel::Priority`.
//! - Each row names the existing handler or router that owns the wire in
//!   `target`; `capability`, `context`, `contract`, `args` and `result_layout`
//!   stay authored per-command policy in `Rows::ROWS`.
//! - Each row's `capability` is the stable `domain.verb` id of the native
//!   implementation (the wire with `:` spelled as `.`); every row expands to
//!   `Fallback::Legacy` so a missing capability returns `None` to the existing
//!   dispatcher.
//! - Each row's `context` declares the handles the native implementation needs:
//!   `Detached` for the 34 runtime-free rows (the original eight plus 18
//!   process, window and localPty reads/acks plus the eight wave-8 runtime-free
//!   rows `debug:asDebugSourceUri`, `localPty:acceptDetachInstanceReply`,
//!   `:clearBuffer`, `:getWslPath`, `:requestDetachInstance`,
//!   `:setNextCommandId`, `:setParentWindow` and `:setUnicodeVersion`),
//!   `Runtime` for the 80 rows whose handler or inline arm takes
//!   `Arc<ApplicationRunTime>` (the original 29 runtime-only rows, 17
//!   runtime-dependent localPty and terminal rows, 13 native
//!   commands/debug/SCM/theme/working-copy rows, the two execute rows,
//!   `themes:set`, the six keybinding rows, two localPty handlers and the three
//!   cache-only decoration rows, the three `tasks:*` rows that call the Task
//!   router, plus the four wave-8 runtime rows `localPty:getCwd`,
//!   `:getInitialCwd`, `:sendSignal` and `:shutdownAll`), `ApplicationHandle`
//!   for the 13 handle-only rows (six output, four notification, two progress
//!   and `window:setTitle`) whose handler or inline arm takes only a Tauri
//!   `AppHandle`, and `RuntimeAndHandle` for the 34 router rows whose signature
//!   takes both a runtime and an `AppHandle` (the original four plus
//!   `localPty:getRevivedPtyNewId`, `localPty:installAutoReply`,
//!   `localPty:refreshProperty` and `localPty:uninstallAllAutoReplies`, the ten
//!   `git:*` rows that call `Git::Router::route` verbatim, the ten wave-9
//!   `localPty` relay rows that call `TerminalRouter::route` verbatim and the
//!   six workspace lifecycle/recently-opened rows that call
//!   `WorkSpacesRouter::route` verbatim).
//! - Each row's `contract` is the routing contract of the wire:
//!   `ReadOnlyRequest` for configuration reads, storage reads, workspace reads,
//!   search queries, command/theme/working-copy reads, `debug:getBreakpoints`,
//!   `debug:asDebugSourceUri`, `scm:getSourceControls`, `tasks:getTasks`,
//!   `tasks:getTaskExecution`, `git:isAvailable`, `git:revListCount`,
//!   `git:revParse`, `localPty:getCwd`, `:getInitialCwd`, `:getWslPath` and the
//!   process, window and read-only localPty rows; `Request` for configuration
//!   writes, storage writes and flushes, workspace folder mutations,
//!   `search:cancel`, the `terminal:*` lifecycle rows and the localPty
//!   input/dispose/spawn/createProcess/resize/layout writes, the
//!   `commands:execute*` and `themes:set` rows, `localPty:clearBuffer`,
//!   `:sendSignal`, `:shutdownAll`, `:start`, `:setCwd`, `:updateProperty`,
//!   `:freePortKillProcess`, `:reviveTerminalProcesses` and the workspace
//!   lifecycle/recently-opened mutations (`workspaces:enterWorkspace`,
//!   `:createUntitledWorkspace`, `:deleteUntitledWorkspace`,
//!   `:addRecentlyOpened`, `:removeRecentlyOpened`, `:clearRecentlyOpened`),
//!   `keybinding:add` / `:remove`, `localPty:getRevivedPtyNewId` /
//!   `:installAutoReply` / `:uninstallAllAutoReplies`, `decorations:set` /
//!   `:clear`, `output:create`, `notification:show`,
//!   `notification:showProgress`, `progress:begin`, `window:setTitle`,
//!   `debug:addBreakpoints`, `debug:removeBreakpoints`,
//!   `scm:setActiveProvider`, `workingCopy:setDirty`, `tasks:executeTask` and
//!   the mutating `git:*` rows (`git:cancel`, `:checkout`, `:clone`, `:exec`,
//!   `:fetch`, `:pull`, `:push`); `Event` for the `onDidChange*`
//!   notification/event wires; and `Notification` for `storage:logStorage`, the
//!   localPty acknowledge/update rows, `localPty:detachFromProcess`,
//!   `localPty:acceptDetachInstanceReply`, `:requestDetachInstance`,
//!   `:setNextCommandId`, `:setParentWindow`, `:setUnicodeVersion`,
//!   `:setActive`, `:setShellIntegrationActive`, `:setInteracted`,
//!   `:shellExecutionStart`, `:shellExecutionEnd`,
//!   `output:appendLine`/`:clear`/`:dispose`/`:replace`/ `:show`,
//!   `notification:updateProgress`/`:endProgress` and `progress:end`.
//!
//! ## Limits
//!
//! - A `static` slice evaluated at compile time; no runtime initialization or
//!   allocation.
//! - Rows MUST stay sorted by `channel.AsStr()`; `Expand::Valid` checks strict
//!   ascending order by const evaluation, so a mis-sorted or duplicate wire is
//!   a compile error rather than a binary-search miss.
//! - `Expand::Valid` also const-evaluates non-empty metadata, the capability
//!   naming policy (`<namespace>.<verb>`, the wire with `:` spelled as `.`) and
//!   the argument-shape invariants.
//! - `terminal:layoutInfo` is only the storage key read and written by
//!   `localPty:getTerminalLayoutInfo` / `localPty:setTerminalLayoutInfo`; it is
//!   not a wire and has no row. Every `localPty:*` Vocabulary/Channel wire now
//!   has a descriptor row: the literal atoms (`:getCwd`, `:getInitialCwd`,
//!   `:clearBuffer`, `:sendSignal`, `:shutdownAll`, `:setParentWindow`,
//!   `:setNextCommandId`, `:setUnicodeVersion`, `:requestDetachInstance`,
//!   `:acceptDetachInstanceReply`, `:getWslPath`) call their `Session::PTYMisc`
//!   handlers verbatim, and the wave-9 relay rows (`:start`, `:setActive`,
//!   `:setShellIntegrationActive`, `:setInteracted`, `:setCwd`,
//!   `:updateProperty`, `:shellExecutionStart`, `:shellExecutionEnd`,
//!   `:freePortKillProcess`, `:reviveTerminalProcesses`) call
//!   `TerminalRouter::route` verbatim, so their Cocoon notifications, Tauri
//!   emits, state updates and external process handling stay in the router.
//!   `debug:asDebugSourceUri` has a row that replicates the pure
//!   `SourceControl::Debug::SourceURI::Fn` helper verbatim. `decorations:get`
//!   stays on the default dispatcher because a cache miss queries a Cocoon
//!   provider. The workspace lifecycle wires (`workspaces:enterWorkspace`,
//!   `:createUntitledWorkspace`, `:deleteUntitledWorkspace`) and the
//!   recently-opened mutations (`workspaces:addRecentlyOpened`,
//!   `:removeRecentlyOpened`, `:clearRecentlyOpened`) have rows that call
//!   `WorkSpacesRouter::route` verbatim; the high-frequency
//!   `workspaces:onDidChangeWorkspaceFolders` / `:onDidChangeWorkspaceName`
//!   notifications stay on the short-circuit ack.
//! - Provider-relay wires that await a provider callback stay on the default
//!   dispatcher: `auth:*` (`auth:getSessions`, `:createSession`,
//!   `:removeSession`, `:validateToken`) is served natively through
//!   `Authentication::Trait` (reverse-calling the extension provider when
//!   needed); `scm:createSourceControl` forwards unconditionally;
//!   `debug:startDebugging`
//!   and `debug:stopDebugging` only relay to Cocoon (the Grove dot wires run
//!   the native effect); `debug:getSessions` relays to Cocoon first and falls
//!   back to native provider sessions only when Cocoon returns no list;
//!   `decorations:get` queries a Cocoon provider on a cache
//!   miss; `quickInput:showInputBox` and `quickInput:showQuickPick` await the
//!   user-interface provider roundtrip. `tasks:fetchTasks` and
//!   `tasks:taskExecutions` are claimed natively by the Task router but have no
//!   Vocabulary/Channel constant yet, so they have no row here. The
//!   high-frequency short-circuited wires (`output:append`, `progress:report`,
//!   `themes:getColorTheme`,
//!   `commands:registerCommand`/`unregisterCommand`/`onDidRegisterCommand`/
//!   `onDidExecuteCommand`, `logger:*`, `log:*`) have no row; they stay on the
//!   default dispatcher.

/// The descriptor table expanded from `Rows::ROWS` at compile time.
static EXPANDED:[CommandDescriptor::Struct; Expand::ROW_COUNT] = Expand::All();

/// The static descriptor slice returned by `Fn()`.
pub static DESCRIPTORS:&[CommandDescriptor::Struct] = &EXPANDED;

/// The descriptor table, sorted by wire.
pub fn Fn() -> &'static [CommandDescriptor::Struct] { DESCRIPTORS }

/// The authored row invariants are checked by const evaluation: a mis-sorted
/// row, a duplicate wire, an empty or drifting capability, a malformed
/// argument spec or a missing derived field is a compile error, not a test
/// failure.
const _:() = assert!(Expand::Valid(Rows::ROWS));

use super::{CommandDescriptor, Expand, Rows};
