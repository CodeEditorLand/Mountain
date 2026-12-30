//! # LibraryMountain::IPC::ReactorDomainCommands: typed non-file IPC domain descriptors
//!
//! ## Contract
//!
//! - Opt-in slice behind the `ReactorDomainCommands` feature: runtime
//!   descriptors for 161 non-file wires, a typed `Command`, descriptor-driven
//!   `Decode`, a typed `ExecutionContext`, and a completion-driven
//!   `DomainProactor`.
//! - Covered families:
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
//! - Every descriptor row declares its wire constant, Common channel, typed
//!   arguments, result layout, scheduling lane derived from
//!   `Common::IPC::Channel::Priority`, executing handler target, feature gate,
//!   stable capability id, fallback policy, context need
//!   (`Descriptor::Context::Enum`: `Detached`, `Runtime`, `ApplicationHandle`
//!   or `RuntimeAndHandle`) and `Reactor::Routing::Contract`
//!   (`ReadOnlyRequest`, `Request`, `Event` or `Notification`). The rows are
//!   derived from the existing `Store::Foundation::Vocabulary::IPC` wire
//!   constants, the `Common::IPC::Channel` registry and the native handler
//!   routers in `IPC::WindServiceHandlers`.
//! - `Plan::Requirements::Fn()` maps every descriptor row to a
//!   `Reactor::Capability::Requirement { capability, fallback }`;
//!   `Plan::Available::Fn()` lists the capability ids whose implementations are
//!   compiled into `Runtime::Execute`; `Plan::Current::Fn()` assembles the
//!   process-wide plan once from those rows.
//! - `Dispatch::Try::Fn(wire, arguments) -> Option<Result<Value, String>>`
//!   dispatches under `Plan::Current::Fn()` in detached mode;
//!   `Dispatch::TryWithPlan::Fn(wire, arguments, plan)` accepts a
//!   caller-assembled plan and `Dispatch::TryWithContext::Fn(wire, arguments,
//!   plan, context)` threads a typed `ExecutionContext::Struct` carrying
//!   `Arc<ApplicationRunTime>` and `AppHandle<Wry>`. A wire whose capability
//!   resolves to `Route::Native` and whose descriptor `context` need the
//!   context satisfies decodes and dispatches through `Runtime::Dispatch::Fn`;
//!   `Fallback::Legacy` returns `None` when the capability is absent, and a
//!   native row whose context need is not satisfied also returns `None`, so the
//!   caller keeps the existing Echo dispatcher; `Route::Unavailable` and
//!   `Route::Degraded` return structured `Some(Err(..))` values naming the wire
//!   and capability; an unsupported wire returns `None`; a decode error returns
//!   `Some(Err(error))` without dispatching.
//! - `MUST` keep result shapes and error strings identical to the existing
//!   handlers: acknowledgements go through
//!   `Store::Foundation::Discard::Ack::Fn` (`Value::Null`), `environment:get`
//!   reads the process environment exactly like
//!   `Configuration::EnvironmentGet::Fn` (and calls that handler when a runtime
//!   is threaded in), `search:clearCache` calls the shared
//!   `WorkspaceProvider::Cache::ClearFindFilesCache::Fn`, the storage event
//!   wires emit `sky://storage/changed` when an `ApplicationHandle` is threaded
//!   in and always acknowledge `null`, and `workspaces:getRecentlyOpened` calls
//!   `Path::RecentlyOpened::Read::Fn` directly. The runtime-free `process:*`,
//!   `window:getActiveWindowCount` and detached `localPty:*` rows replicate the
//!   existing inline arms or call the runtime-free `LocalPTY*` handlers
//!   directly; runtime-dependent `localPty:*` and `terminal:*` rows call the
//!   existing `LocalPTY*` / `Session::Terminal*` handler with the carried
//!   runtime, or mirror the `TerminalRouter` inline storage/process-scan logic
//!   verbatim; the remaining native `localPty:*` rows call the existing
//!   `AttachToProcess` / `DetachFromProcess` handlers or
//!   `TerminalRouter::route` verbatim, including the wave-9 relay rows
//!   (`:start`, `:setActive`, `:setShellIntegrationActive`, `:setInteracted`,
//!   `:setCwd`, `:updateProperty`, `:shellExecutionStart`,
//!   `:shellExecutionEnd`, `:freePortKillProcess`, `:reviveTerminalProcesses`);
//!   the workspace lifecycle and recently-opened mutation rows call
//!   `WorkSpacesRouter::route` verbatim; `commands:execute` / `:executeCommand`
//!   and `themes:set` call their existing handlers verbatim; the six
//!   `keybinding:*` rows call their existing handlers; the cache-only
//!   `decorations:*` rows call their existing handlers. The handle-only
//!   `output:*`, `notification:*`, `progress:*` and `window:setTitle` rows call
//!   their existing `Output*` / `Notification*` / `Progress*` handler with the
//!   carried application handle or mirror the `MountainIPCInvoke` inline
//!   `window:setTitle` arm; the runtime-dependent `commands:*`, `debug:*`,
//!   `scm:*`, `themes:*` and `workingCopy:*` rows call their existing handler
//!   or mirror the `Debug::route` / `MountainIPCInvoke` inline logic verbatim;
//!   the literal `localPty:getCwd`, `:getInitialCwd`, `:clearBuffer`,
//!   `:sendSignal`, `:shutdownAll`, `:setParentWindow`, `:setNextCommandId`,
//!   `:setUnicodeVersion`, `:requestDetachInstance`,
//!   `:acceptDetachInstanceReply` and `:getWslPath` rows call their existing
//!   `Session::PTYMisc::*` handlers verbatim, and `debug:asDebugSourceUri`
//!   replicates the pure `SourceControl::Debug::SourceURI::Fn` helper and its
//!   route arm verbatim; see `Runtime::Execute`.
//! - `MUST` initialize the bounded domain proactor lazily on the current Tokio
//!   runtime on first dispatch and keep its mailbox bounded
//!   (`Runtime::Capacity::Const`, 256), mirroring `ReactorCommands`.
//!
//! ## Limits
//!
//! - Uncovered non-file wires stay on the existing dispatcher:
//!   `decorations:get` (a cache miss queries a Cocoon provider);
//!   `quickInput:showInputBox` and `quickInput:showQuickPick` (the native
//!   handler awaits the user-interface provider roundtrip);
//!   `terminal:layoutInfo` is only a storage key, not a wire;
//!   `storage:getFallbackApplicationStorageItems` is not a
//!   `Store::Foundation::Vocabulary::IPC` / `Common::IPC::Channel` wire and
//!   stays inline in the storage router. `tasks:*` and `tasks.*` are owned by
//!   the stock TypeScript/Node Tasks service (FeatureCore TierGate::External)
//!   and always forward to Cocoon; their descriptor rows are retained for
//!   wire-table auditing but are never admitted to the native fast path.
//!   Provider-relay wires (`auth:*` served natively through
//!   `Authentication::Trait` but awaiting provider callbacks,
//!   `scm:createSourceControl`, `debug:startDebugging`, `debug:stopDebugging`,
//!   `debug:getSessions`) and
//!   the high-frequency short-circuited wires (`output:append`,
//!   `progress:report`, `themes:getColorTheme`,
//!   `commands:registerCommand`/`unregisterCommand`/`onDidRegisterCommand`/
//!   `onDidExecuteCommand`, `logger:*`, `log:*`,
//!   `workspaces:onDidChangeWorkspaceFolders`/`:onDidChangeWorkspaceName`) have
//!   no descriptor row and stay on the default dispatcher.
//! - Every `localPty:*` Vocabulary/Channel wire and every workspace
//!   lifecycle/recently-opened mutation now has a descriptor row: the wave-9
//!   relay rows call `TerminalRouter::route` verbatim (preserving Cocoon
//!   notifications, Tauri emits, state updates and external-process handling),
//!   and the workspace rows call `WorkSpacesRouter::route` verbatim (preserving
//!   its app-data and home-directory file writes). Unit tests never invoke the
//!   mutating workspace `Runtime::Execute` arms with a satisfying context so
//!   verification does not write user data; they verify decode, descriptors and
//!   detached fall-through.
//! - The 34 `Detached` rows (the original eight, 18 runtime-free `process:*`,
//!   `window:*` and `localPty:*` rows, and eight runtime-free rows
//!   `debug:asDebugSourceUri`, `localPty:acceptDetachInstanceReply`,
//!   `:clearBuffer`, `:getWslPath`, `:requestDetachInstance`,
//!   `:setNextCommandId`, `:setParentWindow` and `:setUnicodeVersion`) run from
//!   `Dispatch::Try::Fn`; the other 127 rows require an
//!   `ExecutionContext::Struct::Create(runtime, application_handle)` passed to
//!   `Dispatch::TryWithContext::Fn` and return `None` from the detached
//!   entries: 80 need only the runtime, 13 need only an application handle (the
//!   six output rows, four notification rows, two progress rows and
//!   `window:setTitle`) and 34 need both handles.
//!   `Configuration::Router::route::Fn` (inspect), `Storage::Router::route`
//!   (optimize) and `Workspaces::WorkSpacesRouter::route` (identifier, dirty
//!   workspaces) take an `AppHandle` in their signatures even where the arm
//!   ignores it, so those rows declare `RuntimeAndHandle`;
//!   `localPty:getRevivedPtyNewId`, `localPty:installAutoReply`,
//!   `localPty:refreshProperty` and `localPty:uninstallAllAutoReplies` call
//!   `TerminalRouter::route`, whose signature takes both handles, so they also
//!   declare `RuntimeAndHandle`.
//! - `CancelPolicy::None` for every row: none of these wires is registered with
//!   `IPC::Cancellation` on this opt-in path.
//! - `DomainProactor::Event::Enum` has no observers yet; the runner's sink is a
//!   no-op and completions fulfil their oneshot replies.
//! - The `MountainIPCInvoke` hook consults `Dispatch::TryWithContext::Fn` for
//!   every wire admitted by its `DomainFastPathApplies` prefix/tier gate, which
//!   mirrors the Echo dispatcher's per-family `Tier*` gates (`TierStorage`,
//!   `TierSearch`, `TierTerminal`, `TierOutputChannel`, `TierDebug` and
//!   `TierSCM`); every one of the 161 descriptor rows is classified into its
//!   domain family and follows only its own tier gate, except the stock-owned
//!   `tasks:*` rows which are classified as `Tasks` and never admitted.
//!   Provider-relay wires that await provider callbacks or forward to Cocoon
//!   (`auth:*`, `scm:createSourceControl`,
//!   `debug:startDebugging`/`:stopDebugging`/
//!   `:getSessions`, `decorations:get`) and uncovered wires without a
//!   Vocabulary/Channel constant (`git:status`, `progress:report`) stay on the
//!   Echo dispatcher; `tasks:*`/`tasks.*` always forward to Cocoon.
//! - `Remaining::Decode` holds the decode rules for the 59 rows not mapped by
//!   the original `Decode::Fn` match (`commands:execute*`, `themes:set`,
//!   `keybinding:*`, `localPty:attachToProcess` / `:detachFromProcess` /
//!   `:getRevivedPtyNewId` / `:installAutoReply` / `:refreshProperty` /
//!   `:uninstallAllAutoReplies`, the literal `localPty:getCwd` /
//!   `:getInitialCwd` / `:clearBuffer` / `:sendSignal` / `:shutdownAll` /
//!   `:setParentWindow` / `:setNextCommandId` / `:setUnicodeVersion` /
//!   `:requestDetachInstance` / `:acceptDetachInstanceReply` / `:getWslPath`,
//!   `decorations:clear` / `:getMany` / `:set`, `debug:asDebugSourceUri`, the
//!   ten `git:*` rows, the three `tasks:*` rows, the ten wave-9 `localPty`
//!   relay rows (`:freePortKillProcess`, `:reviveTerminalProcesses`,
//!   `:setActive`, `:setCwd`, `:setInteracted`, `:setShellIntegrationActive`,
//!   `:shellExecutionEnd`, `:shellExecutionStart`, `:start` and
//!   `:updateProperty`) and the six workspace lifecycle/recently-opened rows
//!   (`:addRecentlyOpened`, `:clearRecentlyOpened`, `:createUntitledWorkspace`,
//!   `:deleteUntitledWorkspace`, `:enterWorkspace` and
//!   `:removeRecentlyOpened`)). `Decode::Fn::Fn` calls `Remaining::Decode` as
//!   its first statement, before its descriptor lookup and generic argument
//!   validation, so those wires decode through the fast path with the handlers'
//!   own defaults and errors.
//! - No degraded alternate handler is registered for `Fallback::Degraded`;
//!   every row in this slice declares `Fallback::Legacy`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Command;

pub mod Decode;

pub mod Descriptor;

pub mod Dispatch;

pub mod DomainProactor;

pub mod ExecutionContext;

pub mod Plan;

pub mod Remaining;

pub mod Runtime;

#[cfg(all(test, feature = "ReactorDomainCommands"))]
mod Test;
