//! # LibraryMountain::IPC::ReactorDomainCommands::Runtime::Execute: run the existing handler or its runtime-free equivalent
//!
//! ## Contract
//!
//! - `Fn(command, context)` returns the same result shapes and error strings as
//!   the existing native handlers for every covered wire:
//!   - `ConfigurationOnDidChange` -> `Store::Foundation::Discard::Ack::Fn` with
//!     reason `"Configuration:EventAck"` (`Value::Null`);
//!   - `EnvironmentGet { key }` -> with a runtime, calls the existing
//!     `Configuration::EnvironmentGet::Fn(RunTime, [key])` handler; detached,
//!     reads `std::env::var(key)` and maps failures to `"Failed to get
//!     environment variable: <error>"` and success to `json!(value)`;
//!   - `LocalPtyAcknowledgeDataEvent`, `LocalPtyOrphanQuestionReply`,
//!     `LocalPtyReduceConnectionGraceTime`, `LocalPtyUpdateIcon` and
//!     `LocalPtyUpdateTitle` -> `Ack::Fn` with reason
//!     `"Terminal:TerminalRouter"` (the same null acknowledgement the router's
//!     inline arms produce);
//!   - `LocalPtyGetBackendOS` -> the target-OS enum (`1` macOS, `2` Linux and
//!     every other target, `3` Windows), mirroring `TerminalRouter`'s
//!     `#[cfg(target_os)]` mapping;
//!   - `LocalPtyGetDefaultSystemShell`, `LocalPtyGetEnvironment` and
//!     `LocalPtyGetProfiles` -> call the existing runtime-free
//!     `LocalPTYGetDefaultShell::Fn`, `LocalPTYGetEnvironment::Fn` and
//!     `LocalPTYGetProfiles::Fn` handlers directly;
//!   - `LocalPtyGetLatency` and `LocalPtyGetPerformanceMarks` ->
//!     `Ok(json!([]))`;
//!   - `ProcessGetArch`, `ProcessGetCpuInfo`, `ProcessGetExecPath`,
//!     `ProcessGetMemoryInfo`, `ProcessGetPid` and `ProcessGetPlatform`
//!     replicate the `MountainIPCInvoke` inline arms (architecture/platform
//!     string mappings, `std::process::id()`, lossy `current_exe`, sysinfo
//!     resident kilobytes in the Electron memory shape and the single-entry
//!     `os.cpus()` shape);
//!   - `WindowGetActiveWindowCount` -> `Ok(json!(1))`;
//!   - `LocalPtyCreateProcess` calls
//!     `LocalPTY::LocalPTYCreateProcess::Fn(RunTime, arguments)` with the
//!     verbatim positional vector; `LocalPtyResize` calls
//!     `LocalPTY::LocalPTYResize::Fn(RunTime, arguments)` the same way;
//!   - `LocalPtyInput`, `LocalPtyWrite`, `LocalPtyProcessBinary` and
//!     `TerminalSendText` call `Session::TerminalSendText::Fn(RunTime,
//!     [terminal_id, text])`;
//!   - `LocalPtyDispose`, `LocalPtyShutdown` and `TerminalDispose` call
//!     `Session::TerminalDispose::Fn(RunTime, [terminal_id])`;
//!   - `LocalPtySpawn` and `TerminalCreate` call
//!     `Session::TerminalCreate::Fn(RunTime, [options])`;
//!   - `TerminalShow` calls `Session::TerminalShow::Fn(RunTime, [terminal_id,
//!     preserve_focus])`; `TerminalHide` calls
//!     `Session::TerminalHide::Fn(RunTime, [terminal_id])`;
//!   - `LocalPtyGetTerminalLayoutInfo` reads `terminal:layoutInfo` from the
//!     runtime's `Storage::Provider::Trait` and returns the stored JSON, or the
//!     router's null ack when absent or unreadable (logging the read failure);
//!   - `LocalPtySetTerminalLayoutInfo` writes `terminal:layoutInfo` through the
//!     same provider (ignoring the write result) and returns the router's null
//!     ack;
//!   - `LocalPtyListProcesses` mirrors the router's inline scan of
//!     `ApplicationState.Feature.Terminals.GetAll()` sorted by id into
//!     `IProcessDetails` JSON objects;
//!   - `LocalPtySerializeTerminalState` calls
//!     `Session::SerializeTerminalState::Fn(RunTime)`;
//!   - `StorageClose` -> `Ack::Fn` with reason `"Storage:Closed"`;
//!   - `StorageLogStorage { payload }` and `StorageOnDidChangeItems { payload
//!     }` -> when `context` carries an application handle, emit
//!     `sky://storage/changed` with the payload (ignoring the emit result),
//!     then `Ack::Fn` with reason `"Storage:EventAck"`;
//!   - `SearchClearCache` -> calls the shared
//!     `WorkspaceProvider::Cache::ClearFindFilesCache::Fn` and `Ack::Fn` with
//!     reason `"Search:CacheCleared"`;
//!   - `SearchOnDidChangeResult` -> `Ack::Fn` with reason `"Search:EventAck"`;
//!   - `WorkspacesGetRecentlyOpened` -> calls `Path::RecentlyOpened::Read::Fn`
//!     directly and returns its result;
//!   - `ConfigurationGet`, `ConfigurationGetValue` and `ConfigurationLookup`
//!     call `Configuration::Get::Fn(RunTime, [key])`;
//!   - `ConfigurationInspect` calls `Configuration::Router::route::Fn(RunTime,
//!     handle, "configuration:inspect", [key, overrides])`;
//!   - `ConfigurationUpdate` and `ConfigurationUpdateValue` call
//!     `Configuration::Update::Fn(RunTime, [key, value])`;
//!   - `WorkbenchGetConfiguration` calls `Configuration::Workbench::Fn(RunTime,
//!     [])`;
//!   - `StorageGet`, `StorageSet`, `StorageDelete`, `StorageGetItems`,
//!     `StorageUpdateItems`, `StorageKeys` and `StorageIsUsed` call the
//!     matching `Storage::Storage*::Fn` handler with the reconstructed
//!     positional arguments;
//!   - `StorageOptimize` calls `Storage::Router::route(RunTime, handle,
//!     "storage:optimize", [])`;
//!   - `WorkspacesGetFolders`, `WorkspacesGetWorkspaceFolders` and
//!     `WorkspacesGetWorkspace` call
//!     `UI::Workspaces::WorkSpacesGetFolders::Fn`;
//!   - `WorkspacesAddFolder` and `WorkspacesAddWorkSpaceFolders` call
//!     `UI::Workspaces::WorkSpacesAddFolder::Fn(RunTime, [uri, name])`;
//!   - `WorkspacesRemoveFolder` and `WorkspacesRemoveWorkSpaceFolders` call
//!     `UI::Workspaces::WorkSpacesRemoveFolder::Fn(RunTime, [uri])`;
//!   - `WorkspacesGetName` calls `UI::Workspaces::WorkSpacesGetName::Fn`;
//!   - `WorkspacesGetWorkSpaceName` calls
//!     `Workspace::Navigation::Label::LabelGetWorkSpace::Fn`;
//!   - `WorkspacesGetWorkspaceIdentifier` and `WorkspacesGetDirtyWorkspaces`
//!     call `Workspaces::WorkSpacesRouter::route(handle, RunTime, wire, [])`;
//!   - `SearchFindFiles`, `SearchFileSearch` and `SearchSearchFile` call
//!     `Search::FindFiles::Fn(RunTime, arguments)`;
//!   - `SearchFindInFiles`, `SearchTextSearch` and `SearchSearchText` call
//!     `Search::FindInFiles::Fn::Fn(RunTime, arguments)`;
//!   - `SearchCancel` calls `Search::SearchRouter::route(RunTime,
//!     "search:cancel", [search_id])`.
//!   - `CommandsGetAll` and `CommandsGetCommands` call
//!     `Dispatch::Commands::GetAll::Fn(RunTime)`;
//!   - `CommandsExecute` and `CommandsExecuteCommand` call
//!     `Dispatch::Commands::Execute::Fn(RunTime, [command_id, ...arguments])`
//!     verbatim (the handler forwards the post-id arguments as one JSON array
//!     and keeps its own `"commands:execute requires string command_id as first
//!     argument"` error);
//!   - `ThemesSet` calls `Editor::UI::Themes::ThemesSet::Fn(RunTime,
//!     [theme_id])` verbatim (writes `workbench.colorTheme`, emits the theme
//!     change and notifies Cocoon);
//!   - `KeybindingAdd`, `KeybindingRemove`, `KeybindingLookup`,
//!     `KeybindingGetAll`, `KeybindingResolve` and `KeybindingEvaluateWhen`
//!     call the matching `Editor::UI::Keybinding::Keybinding*::Fn` handler with
//!     the reconstructed positional arguments (`KeybindingGetAll` takes only
//!     the runtime);
//!   - `LocalPtyAttachToProcess` and `LocalPtyDetachFromProcess` call
//!     `Native::Terminal::LocalPTY::AttachToProcess::Fn(RunTime, arguments)`
//!     and `DetachFromProcess::Fn(RunTime, arguments)` with the verbatim
//!     argument vector;
//!   - `LocalPtyRefreshProperty`, `LocalPtyGetRevivedPtyNewId`,
//!     `LocalPtyInstallAutoReply` and `LocalPtyUninstallAllAutoReplies` call
//!     `Native::Terminal::TerminalRouter::route(RunTime, handle, wire,
//!     arguments)` verbatim with the reconstructed positional arguments
//!     (`[terminal_id, property_id]`, `[null, old_id]`, the verbatim auto-reply
//!     arguments and `[]` respectively), so the router's inline `cfg` branches
//!     for `ReactorTerminalState` stay in one place;
//!   - `DecorationsGetMany`, `DecorationsSet` and `DecorationsClear` call
//!     `Editor::UI::Decorations::Decorations*::Fn(RunTime, arguments)` with the
//!     reconstructed positional arguments (the cache-only decoration rows;
//!     `decorations:get` stays on the default dispatcher because a cache miss
//!     queries a Cocoon provider);
//!   - `GitCancel`, `GitCheckout`, `GitClone`, `GitExec`, `GitFetch`,
//!     `GitIsAvailable`, `GitPull`, `GitPush`, `GitRevListCount` and
//!     `GitRevParse` call `SourceControl::Git::Router::route(handle, RunTime,
//!     wire, arguments)` verbatim with the carried runtime and application
//!     handle and the verbatim positional argument vector; the router's own
//!     error strings and defaults are preserved, and a `None` outcome (not
//!     reachable for the ten wires the router claims) maps to
//!     `Store::Foundation::Discard::Unhandled::Fn(wire)` through
//!     `Discard::Routed::Fn`;
//!   - `TasksExecuteTask { task }`, `TasksGetTasks { filter }` and
//!     `TasksGetTaskExecution { request }` call
//!     `Track::Effect::CreateEffectForRequest::Task::RouteCommand::Fn(&RunTime,
//!     wire, &[value])` verbatim with the carried runtime; the carried value is
//!     the raw first positional argument (`Value::Null` when absent), exactly
//!     what the router reads, and the router's own results and errors are
//!     preserved;
//!   - `DebugGetBreakpoints`, `DebugAddBreakpoints` and
//!     `DebugRemoveBreakpoints` replicate the `SourceControl::Debug::route`
//!     inline arms with the carried runtime: `GetBreakpoints` maps to
//!     `json!(breakpoints)` and formats failures as `"debug:getBreakpoints:
//!     {:?}"`; an empty or non-array breakpoint list acknowledges with
//!     `"Debug:AddBreakpoints:Empty"` / `"Debug:RemoveBreakpoints:Empty"`;
//!     non-empty lists call `AddBreakpoints` / `RemoveBreakpoints` and map
//!     success to `json!(null)` and failures to `"debug:addBreakpoints: {:?}"`
//!     / `"debug:removeBreakpoints: {:?}"`;
//!   - `DebugAsDebugSourceUri { source, session_id }` replicates the pure
//!     `SourceControl::Debug::route` `debug:asDebugSourceUri` arm and its
//!     `SourceURI::Fn` helper verbatim (`debug:sourceReference?sourceReference=
//!     <n>[&session=<id>]` for a positive `sourceReference`, the path verbatim
//!     when it already contains `://`, a `url::Url::from_file_path` URI or the
//!     `file://` slash-normalized fallback for a non-empty path, and `null`
//!     otherwise); the route arm ignores its runtime and handle, so the row
//!     runs detached;
//!   - `LocalPtyAcceptDetachInstanceReply`, `LocalPtyGetWslPath`,
//!     `LocalPtyRequestDetachInstance`, `LocalPtySetNextCommandId`,
//!     `LocalPtySetParentWindow` and `LocalPtySetUnicodeVersion` call
//!     `Session::PTYMisc::Acknowledge::Fn()` verbatim (`Ok(Value::Null)` with
//!     reason `"Terminal:PTYMisc"`), exactly like the router's literal
//!     `PTYMisc` arms;
//!   - `LocalPtyClearBuffer { terminal_id }` calls
//!     `Session::PTYMisc::Clear_Buffer::Fn(&[terminal_id])` verbatim (awaited
//!     under `ReactorTerminal` where that handler is async); the handler itself
//!     drops the replay buffer for a positive id and acknowledges
//!     `"Terminal:PTYMisc"`, and the row is runtime-free;
//!   - `LocalPtyGetCwd { terminal_id }` and `LocalPtyGetInitialCwd {
//!     terminal_id }` call `Session::PTYMisc::Get_Cwd::Fn(RunTime,
//!     &[terminal_id])` and `Get_Initial_Cwd::Fn(RunTime, &[terminal_id])`
//!     verbatim with the carried runtime;
//!   - `LocalPtySendSignal { terminal_id, signal }` calls
//!     `Session::PTYMisc::Send_Signal::Fn(RunTime, &[terminal_id, signal])`
//!     verbatim with the carried runtime (the handler itself acknowledges
//!     `"Terminal:PTYMisc"` when the id or signal is empty and only spawns
//!     `kill -s <signal> <pid>` on Unix for a live terminal pid);
//!   - `LocalPtyShutdownAll` calls `Session::PTYMisc::Shutdown_All::Fn(
//!     RunTime)` verbatim with the carried runtime;
//!   - the wave-9 `localPty` relay rows call `TerminalRouter::route(RunTime,
//!     handle, wire, arguments)` verbatim with the reconstructed positional
//!     arguments (`[terminal_id]` for `:start` / `:freePortKillProcess` /
//!     `:setActive` / `:setShellIntegrationActive`, `[terminal_id, cwd]` for
//!     `:setCwd`, `[terminal_id, property_id, value]` for `:updateProperty`,
//!     `[payload]` for `:setInteracted` / `:shellExecutionStart` /
//!     `:shellExecutionEnd`, and the verbatim positional vector for
//!     `:reviveTerminalProcesses`), so the router's own inline `cfg` branches,
//!     state updates, Tauri emits, Cocoon notifications and external-process
//!     handling stay in one place;
//!   - the wave-9 workspace rows call `WorkSpacesRouter::route(handle, RunTime,
//!     wire, arguments)` verbatim with the reconstructed positional arguments
//!     (`[target]` for `:enterWorkspace` / `:deleteUntitledWorkspace`,
//!     `[entries]` for `:addRecentlyOpened`, `[uri]` for
//!     `:removeRecentlyOpened`, and `[]` for `:createUntitledWorkspace` /
//!     `:clearRecentlyOpened`), so the router's file writes, emits and
//!     recently-opened mutations stay in one place;
//!   - `ScmGetSourceControls` resolves the runtime's
//!     `Common::SourceControlManagement::Provider::Trait`, returns
//!     `json!(providers)` and maps failures with `Error.to_string()`;
//!   - `ScmSetActiveProvider` stores `handle as u32` in
//!     `ApplicationState.Feature.Markers.ActiveSourceControlManagementProvider`
//!     with `Relaxed` ordering (or awaits `Markers.Handle.SetActiveProvider`
//!     under `ReactorDiagnostics`), logs the wire and acknowledges
//!     `"SCM:ActiveProviderSet"`;
//!   - `ThemesGetActive` and `ThemesList` call
//!     `Editor::UI::Themes::ThemesGetActive::Fn(RunTime)` and
//!     `ThemesList::Fn(RunTime)`;
//!   - `WorkingCopyGetAllDirty` and `WorkingCopyGetDirtyCount` call
//!     `Editor::UI::WorkingCopy::WorkingCopyGetAllDirty::Fn(RunTime)` and
//!     `WorkingCopyGetDirtyCount::Fn(RunTime)`; `WorkingCopyIsDirty` and
//!     `WorkingCopySetDirty` call `WorkingCopyIsDirty::Fn(RunTime, [uri])` and
//!     `WorkingCopySetDirty::Fn(RunTime, [uri, dirty])`;
//!   - `OutputCreate`, `OutputAppendLine`, `OutputClear`, `OutputShow`,
//!     `OutputReplace` and `OutputDispose` call the matching
//!     `Editor::Output::Output*::Fn(handle, arguments)` handler with the
//!     carried application handle and the reconstructed positional arguments
//!     (`channel`, `channel` + `text`);
//!   - `NotificationShow`, `NotificationShowProgress`,
//!     `NotificationUpdateProgress` and `NotificationEndProgress` call the
//!     matching `Editor::UI::Notification::Notification*::Fn(handle,
//!     arguments)` handler; `ProgressBegin` and `ProgressEnd` call
//!     `Editor::UI::Progress::ProgressBegin::Fn` / `ProgressEnd::Fn`; and
//!     `WindowSetTitle` replicates the `MountainIPCInvoke` inline arm
//!     (non-empty titles set the `main` webview window title, empty titles are
//!     ignored) and acknowledges `"Window:TitleSet"`.
//! - Every acknowledgement goes through `Store::Foundation::Discard::Ack::Fn`,
//!   so its result is `Ok(Value::Null)` exactly like the native router rows.
//!
//! ## Limits
//!
//! - Detached mode never synthesizes a runtime or Tauri handle; the `Detached`
//!   rows are runtime-independent, so only the best-effort
//!   `sky://storage/changed` emit is skipped when no handle is threaded in.
//! - A runtime-dependent command executed directly with a context that does not
//!   carry the required handles returns a documented error naming the wire and
//!   the missing handle instead of panicking. `Dispatch::TryWithContext` never
//!   reaches this path: it returns `None` for a row whose `context` need the
//!   carried context does not satisfy.
//! - Provider-relay wires whose Echo arms forward to Cocoon or that await a
//!   provider roundtrip stay on the default dispatcher: `auth:*` forwards to
//!   Cocoon unconditionally; `scm:createSourceControl` forwards
//!   unconditionally; `debug:startDebugging` and `debug:stopDebugging` run
//!   their native effect and then always relay to Cocoon; `debug:getSessions`
//!   relays to Cocoon whenever the native provider tracks no sessions;
//!   `decorations:get` queries a Cocoon decoration provider on a cache miss;
//!   `quickInput:showInputBox` and `quickInput:showQuickPick` await the
//!   user-interface provider roundtrip. `tasks:fetchTasks` and
//!   `tasks:taskExecutions` are claimed by the Task router but have no
//!   Vocabulary/Channel constant, so they have no descriptor row. The
//!   high-frequency short-circuited wires (`output:append`, `progress:report`,
//!   `themes:getColorTheme`,
//!   `commands:registerCommand`/`unregisterCommand`/`onDid*`, `logger:*`,
//!   `log:*`) are not descriptor-backed; they stay on the default dispatcher.
//! - The workspace lifecycle and recently-opened rows run their existing router
//!   verbatim, including its app-data and home-directory file writes; unit
//!   tests therefore never invoke their `Runtime::Execute` arms with a
//!   satisfying context (they verify decode, descriptors and detached
//!   fall-through only).

/// Executes one typed domain command through its existing handler or its
/// runtime-free equivalent.
///
/// # Errors
///
/// Returns the handler's own error string unchanged, or a documented
/// missing-context error when a runtime-dependent command is executed with a
/// context that lacks the runtime or application handle it needs.
pub async fn Fn(
	Decoded:Command::Enum,

	Context:ExecutionContext::Struct,
) -> Result<Value, String> {
	let CommandWire = Decoded.wire();

	match Decoded {
		Command::Enum::CommandsExecute { command_id, arguments } => {
			let RunTime = RequireRuntime(&Context, Wire::Commands_Execute)?;

			let mut CallArguments = Vec::with_capacity(arguments.len() + 1);

			CallArguments.push(Value::String(command_id));

			CallArguments.extend(arguments);

			CommandsExecute(RunTime, CallArguments).await
		},

		Command::Enum::CommandsExecuteCommand { command_id, arguments } => {
			let RunTime =
				RequireRuntime(&Context, Wire::Commands_Execute_Command)?;

			let mut CallArguments = Vec::with_capacity(arguments.len() + 1);

			CallArguments.push(Value::String(command_id));

			CallArguments.extend(arguments);

			CommandsExecute(RunTime, CallArguments).await
		},

		Command::Enum::CommandsGetAll => {
			let RunTime = RequireRuntime(&Context, Wire::Commands_Get_All)?;

			CommandsGetAll(RunTime).await
		},

		Command::Enum::CommandsGetCommands => {
			let RunTime = RequireRuntime(&Context, Wire::Commands_Get_Commands)?;

			CommandsGetAll(RunTime).await
		},

		Command::Enum::ConfigurationGet { key } => {
			let RunTime = RequireRuntime(&Context, Wire::Configuration_Get)?;

			ConfigurationGet(RunTime, vec![key]).await
		},

		Command::Enum::ConfigurationGetValue { key } => {
			let RunTime = RequireRuntime(&Context, Wire::Configuration_Get_Value)?;

			ConfigurationGet(RunTime, vec![key]).await
		},

		Command::Enum::ConfigurationInspect { key, overrides } => {
			let RunTime = RequireRuntime(&Context, Wire::Configuration_Inspect)?;

			let Handle = RequireHandle(&Context, Wire::Configuration_Inspect)?;

			match ConfigurationRoute(
				RunTime,

				Handle,

				Wire::Configuration_Inspect,

				vec![key, overrides],
			)
			.await
			{
				Some(Outcome) => Outcome,

				None => {
					Err(format!(
						"{}: configuration router did not handle the wire",

						Wire::Configuration_Inspect
					))
				},
			}
		},

		Command::Enum::ConfigurationLookup { key } => {
			let RunTime = RequireRuntime(&Context, Wire::Configuration_Lookup)?;

			ConfigurationGet(RunTime, vec![key]).await
		},

		Command::Enum::ConfigurationOnDidChange => {
			Ack("Configuration:EventAck")
		},

		Command::Enum::ConfigurationUpdate { key, value } => {
			let RunTime = RequireRuntime(&Context, Wire::Configuration_Update)?;

			ConfigurationUpdate(RunTime, vec![Value::String(key), value]).await
		},

		Command::Enum::ConfigurationUpdateValue { key, value } => {
			let RunTime =
				RequireRuntime(&Context, Wire::Configuration_Update_Value)?;

			ConfigurationUpdate(RunTime, vec![Value::String(key), value]).await
		},

		Command::Enum::DebugAddBreakpoints { breakpoints } => {
			let RunTime =
				RequireRuntime(&Context, Wire::Debug_Add_Breakpoints)?;

			let Breakpoints =
				breakpoints.as_array().cloned().unwrap_or_default();

			if Breakpoints.is_empty() {
				Ack("Debug:AddBreakpoints:Empty")
			} else {
				RunTime
					.Environment
					.AddBreakpoints(Breakpoints)
					.await
					.map(|_| json!(null))
					.map_err(|Error| {
						format!("debug:addBreakpoints: {:?}", Error)
					})
			}
		},

		Command::Enum::DebugAsDebugSourceUri { source, session_id } => {
			Ok(DebugSourceURI(&source, &session_id))
		},

		Command::Enum::DebugGetBreakpoints => {
			let RunTime = RequireRuntime(&Context, Wire::Debug_Get_Breakpoints)?;

			RunTime
				.Environment
				.GetBreakpoints()
				.await
				.map(|Breakpoints| json!(Breakpoints))
				.map_err(|Error| {
					format!("{}: {:?}", Wire::Debug_Get_Breakpoints, Error)
				})
		},

		Command::Enum::DebugRemoveBreakpoints { breakpoints } => {
			let RunTime =
				RequireRuntime(&Context, Wire::Debug_Remove_Breakpoints)?;

			let Breakpoints =
				breakpoints.as_array().cloned().unwrap_or_default();

			if Breakpoints.is_empty() {
				Ack("Debug:RemoveBreakpoints:Empty")
			} else {
				RunTime
					.Environment
					.RemoveBreakpoints(Breakpoints)
					.await
					.map(|_| json!(null))
					.map_err(|Error| {
						format!("debug:removeBreakpoints: {:?}", Error)
					})
			}
		},

		Command::Enum::DecorationsClear { uri } => {
			let RunTime = RequireRuntime(&Context, Wire::Decorations_Clear)?;

			DecorationsClear(RunTime, vec![Value::String(uri)]).await
		},

		Command::Enum::DecorationsGetMany { uris } => {
			let RunTime = RequireRuntime(&Context, Wire::Decorations_Get_Many)?;

			DecorationsGetMany(
				RunTime,

				vec![Value::Array(
					uris.into_iter().map(Value::String).collect(),
				)],
			)
			.await
		},

		Command::Enum::DecorationsSet { uri, decoration } => {
			let RunTime = RequireRuntime(&Context, Wire::Decorations_Set)?;

			DecorationsSet(RunTime, vec![Value::String(uri), decoration]).await
		},

		Command::Enum::EnvironmentGet { key } => {
			match Context.RunTime().cloned() {
				Some(RunTime) => {
					crate::IPC::WindServiceHandlers::Editor::Configuration::EnvironmentGet::Fn(
						RunTime,

						vec![Value::String(key)],
					)
					.await
				},

				None => {
					let value = std::env::var(&key).map_err(|Error| {
						format!("Failed to get environment variable: {}", Error)
					})?;

					Ok(json!(value))
				},
			}
		},

		Command::Enum::GitCancel { arguments } => {
			GitCommand(&Context, Wire::Git_Cancel, arguments).await
		},

		Command::Enum::GitCheckout { arguments } => {
			GitCommand(&Context, Wire::Git_Checkout, arguments).await
		},

		Command::Enum::GitClone { arguments } => {
			GitCommand(&Context, Wire::Git_Clone, arguments).await
		},

		Command::Enum::GitExec { arguments } => {
			GitCommand(&Context, Wire::Git_Exec, arguments).await
		},

		Command::Enum::GitFetch { arguments } => {
			GitCommand(&Context, Wire::Git_Fetch, arguments).await
		},

		Command::Enum::GitIsAvailable { arguments } => {
			GitCommand(&Context, Wire::Git_Is_Available, arguments).await
		},

		Command::Enum::GitPull { arguments } => {
			GitCommand(&Context, Wire::Git_Pull, arguments).await
		},

		Command::Enum::GitPush { arguments } => {
			GitCommand(&Context, Wire::Git_Push, arguments).await
		},

		Command::Enum::GitRevListCount { arguments } => {
			GitCommand(&Context, Wire::Git_Rev_List_Count, arguments).await
		},

		Command::Enum::GitRevParse { arguments } => {
			GitCommand(&Context, Wire::Git_Rev_Parse, arguments).await
		},

		Command::Enum::KeybindingAdd { command_id, keybinding, when } => {
			let RunTime = RequireRuntime(&Context, Wire::Keybinding_Add)?;

			let mut CallArguments =
				vec![Value::String(command_id), Value::String(keybinding)];

			if let Some(When) = when {
				CallArguments.push(Value::String(When));
			}

			KeybindingAdd(RunTime, CallArguments).await
		},

		Command::Enum::KeybindingEvaluateWhen { clause, context } => {
			let RunTime =
				RequireRuntime(&Context, Wire::Keybinding_Evaluate_When)?;

			let Clause = clause.map(Value::String).unwrap_or(Value::Null);

			let ContextValue = context.unwrap_or(Value::Null);

			KeybindingEvaluateWhen(RunTime, vec![Clause, ContextValue]).await
		},

		Command::Enum::KeybindingGetAll => {
			let RunTime = RequireRuntime(&Context, Wire::Keybinding_Get_All)?;

			KeybindingGetAll(RunTime).await
		},

		Command::Enum::KeybindingLookup { command_id } => {
			let RunTime = RequireRuntime(&Context, Wire::Keybinding_Lookup)?;

			KeybindingLookup(RunTime, vec![Value::String(command_id)]).await
		},

		Command::Enum::KeybindingRemove { command_id } => {
			let RunTime = RequireRuntime(&Context, Wire::Keybinding_Remove)?;

			KeybindingRemove(RunTime, vec![Value::String(command_id)]).await
		},

		Command::Enum::KeybindingResolve { key_expression, context } => {
			let RunTime = RequireRuntime(&Context, Wire::Keybinding_Resolve)?;

			KeybindingResolve(
				RunTime,

				vec![Value::String(key_expression), context],
			)
			.await
		},

		Command::Enum::LocalPtyAcknowledgeDataEvent
		| Command::Enum::LocalPtyOrphanQuestionReply
		| Command::Enum::LocalPtyReduceConnectionGraceTime
		| Command::Enum::LocalPtyUpdateIcon
		| Command::Enum::LocalPtyUpdateTitle => Ack("Terminal:TerminalRouter"),

		Command::Enum::LocalPtyAcceptDetachInstanceReply
		| Command::Enum::LocalPtyGetWslPath
		| Command::Enum::LocalPtyRequestDetachInstance
		| Command::Enum::LocalPtySetNextCommandId
		| Command::Enum::LocalPtySetParentWindow
		| Command::Enum::LocalPtySetUnicodeVersion => PTYAcknowledge(),

		Command::Enum::LocalPtyAttachToProcess { arguments } => {
			let RunTime =
				RequireRuntime(&Context, Wire::Local_PTY_Attach_To_Process)?;

			AttachToProcess(RunTime, arguments).await
		},

		Command::Enum::LocalPtyClearBuffer { terminal_id } => {
			let Arguments = [json!(terminal_id)];

			#[cfg(not(feature = "ReactorTerminal"))]
			{
				PTYClearBuffer(&Arguments)
			}

			#[cfg(feature = "ReactorTerminal")]
			{
				PTYClearBuffer(&Arguments).await
			}
		},

		Command::Enum::LocalPtyCreateProcess { arguments } => {
			let RunTime =
				RequireRuntime(&Context, Wire::Local_PTY_Create_Process)?;

			LocalPTYCreateProcess(RunTime, arguments).await
		},

		Command::Enum::LocalPtyDetachFromProcess { arguments } => {
			let RunTime =
				RequireRuntime(&Context, Wire::Local_PTY_Detach_From_Process)?;

			DetachFromProcess(RunTime, arguments).await
		},

		Command::Enum::LocalPtyDispose { terminal_id }

		| Command::Enum::LocalPtyShutdown { terminal_id }

		| Command::Enum::TerminalDispose { terminal_id } => {
			let RunTime = RequireRuntime(&Context, CommandWire)?;

			TerminalDispose(RunTime, vec![json!(terminal_id)]).await
		},

		Command::Enum::LocalPtyFreePortKillProcess { port } => {
			TerminalCommand(
				&Context,

				Wire::Local_PTY_Free_Port_Kill_Process,

				vec![json!(port)],
			)
			.await
		},

		Command::Enum::LocalPtyReviveTerminalProcesses { arguments } => {
			TerminalCommand(
				&Context,

				Wire::Local_PTY_Revive_Terminal_Processes,

				arguments,
			)
			.await
		},

		Command::Enum::LocalPtySetActive { terminal_id } => {
			let Arguments = match terminal_id {
				Some(ID) => vec![json!(ID)],

				None => Vec::new(),
			};

			TerminalCommand(&Context, Wire::Local_PTY_Set_Active, Arguments).await
		},

		Command::Enum::LocalPtySetCwd { terminal_id, cwd } => {
			TerminalCommand(
				&Context,

				Wire::Local_PTY_Set_Cwd,

				vec![json!(terminal_id), Value::String(cwd)],
			)
			.await
		},

		Command::Enum::LocalPtySetInteracted { payload } => {
			TerminalCommand(
				&Context,

				Wire::Local_PTY_Set_Interacted,

				vec![payload],
			)
			.await
		},

		Command::Enum::LocalPtySetShellIntegrationActive { terminal_id } => {
			TerminalCommand(
				&Context,

				Wire::Local_PTY_Set_Shell_Integration_Active,

				vec![json!(terminal_id)],
			)
			.await
		},

		Command::Enum::LocalPtyShellExecutionEnd { payload } => {
			TerminalCommand(
				&Context,

				Wire::Local_PTY_Shell_Execution_End,

				vec![payload],
			)
			.await
		},

		Command::Enum::LocalPtyShellExecutionStart { payload } => {
			TerminalCommand(
				&Context,

				Wire::Local_PTY_Shell_Execution_Start,

				vec![payload],
			)
			.await
		},

		Command::Enum::LocalPtyStart { terminal_id } => {
			TerminalCommand(
				&Context,

				Wire::Local_PTY_Start,

				vec![json!(terminal_id)],
			)
			.await
		},

		Command::Enum::LocalPtyUpdateProperty { terminal_id, property_id, value } => {
			TerminalCommand(
				&Context,

				Wire::Local_PTY_Update_Property,

				vec![
					json!(terminal_id),

					json!(property_id),

					Value::String(value),
				],
			)
			.await
		},

		Command::Enum::LocalPtyGetBackendOS => {
			Ok(json!(if cfg!(target_os = "macos") {
				1
			} else if cfg!(target_os = "windows") {
				3
			} else {
				2
			}))
		},

		Command::Enum::LocalPtyGetCwd { terminal_id } => {
			let RunTime = RequireRuntime(&Context, Wire::Local_PTY_Get_Cwd)?;

			PTYGetCwd(RunTime, &[json!(terminal_id)])
		},

		Command::Enum::LocalPtyGetDefaultSystemShell => {
			LocalPTYGetDefaultShell().await
		},

		Command::Enum::LocalPtyGetEnvironment => LocalPTYGetEnvironment().await,

		Command::Enum::LocalPtyGetInitialCwd { terminal_id } => {
			let RunTime =
				RequireRuntime(&Context, Wire::Local_PTY_Get_Initial_Cwd)?;

			PTYGetInitialCwd(RunTime, &[json!(terminal_id)])
		},

		Command::Enum::LocalPtyGetLatency
		| Command::Enum::LocalPtyGetPerformanceMarks => Ok(json!([])),

		Command::Enum::LocalPtyGetProfiles => LocalPTYGetProfiles().await,

		Command::Enum::LocalPtyGetRevivedPtyNewId { old_id } => {
			let RunTime = RequireRuntime(
				&Context,

				Wire::Local_PTY_Get_Revived_PTY_New_ID,
			)?;

			let Handle = RequireHandle(
				&Context,

				Wire::Local_PTY_Get_Revived_PTY_New_ID,
			)?;

			match TerminalRoute(
				RunTime,

				Handle,

				Wire::Local_PTY_Get_Revived_PTY_New_ID,

				vec![Value::Null, json!(old_id)],
			)
			.await
			{
				Some(Outcome) => Outcome,

				None => {
					Err(format!(
						"{}: terminal router did not handle the wire",

						Wire::Local_PTY_Get_Revived_PTY_New_ID
					))
				},
			}
		},

		Command::Enum::LocalPtyGetTerminalLayoutInfo => {
			let RunTime = RequireRuntime(
				&Context,

				Wire::Local_PTY_Get_Terminal_Layout_Info,
			)?;

			let Store:Arc<dyn Common::Storage::Provider::Trait> =
				RunTime.Environment.Require();

			match Store
				.GetStorageValue(true, Wire::Terminal_Layout_Info)
				.await
			{
				Ok(Some(Stored)) => Ok(Stored),

				Ok(None) => Ack("Terminal:TerminalRouter"),

				Err(Error) => {
					crate::dev_log!(
						"terminal",

						"warn: [getTerminalLayoutInfo] storage read failed: {}",

						Error
					);

					Ack("Terminal:TerminalRouter")
				},
			}
		},

		Command::Enum::LocalPtyInput { terminal_id, text }

		| Command::Enum::LocalPtyProcessBinary { terminal_id, text }

		| Command::Enum::LocalPtyWrite { terminal_id, text }

		| Command::Enum::TerminalSendText { terminal_id, text } => {
			let RunTime = RequireRuntime(&Context, CommandWire)?;

			TerminalSendText(
				RunTime,

				vec![json!(terminal_id), Value::String(text)],
			)
			.await
		},

		Command::Enum::LocalPtyInstallAutoReply { arguments } => {
			let RunTime =
				RequireRuntime(&Context, Wire::Local_PTY_Install_Auto_Reply)?;

			let Handle =
				RequireHandle(&Context, Wire::Local_PTY_Install_Auto_Reply)?;

			match TerminalRoute(
				RunTime,

				Handle,

				Wire::Local_PTY_Install_Auto_Reply,

				arguments,
			)
			.await
			{
				Some(Outcome) => Outcome,

				None => {
					Err(format!(
						"{}: terminal router did not handle the wire",

						Wire::Local_PTY_Install_Auto_Reply
					))
				},
			}
		},

		Command::Enum::LocalPtyListProcesses => {
			let RunTime = RequireRuntime(&Context, Wire::Local_PTY_List_Processes)?;

			let Terminals =
				RunTime.Environment.ApplicationState.Feature.Terminals.GetAll();

			let mut Entries:Vec<_> = Terminals.values().collect();

			Entries.sort_by_key(|T| T.Identifier);

			let Processes:Vec<Value> = Entries
				.into_iter()
				.map(|T| {
					json!({
						"color": Value::Null,
						"cwd": T.GetWorkingDirectory(),
						"environmentVariableCollections": Value::Null,
						"fixedDimensions": Value::Null,
						"hasChildProcesses": false,
						"hideFromUser": false,
						"icon": Value::Null,
						"id": T.Identifier,
						"isFeatureTerminal": false,
						"isOrphan": false,
						"pid": T.OSProcessIdentifier.unwrap_or(0),
						"shellLaunchConfig": {
							"args": T.ShellArguments,
							"executable": T.ShellPath,
						},
						"title": if T.Title.is_empty() { T.Name.clone() } else { T.Title.clone() },
						"titleSource": 0,
						"type": Value::Null,
						"workspaceId": "",
						"workspaceName": "",
					})
				})
				.collect();

			Ok(json!(Processes))
		},

		Command::Enum::LocalPtyRefreshProperty { terminal_id, property_id } => {
			let RunTime =
				RequireRuntime(&Context, Wire::Local_PTY_Refresh_Property)?;

			let Handle =
				RequireHandle(&Context, Wire::Local_PTY_Refresh_Property)?;

			match TerminalRoute(
				RunTime,

				Handle,

				Wire::Local_PTY_Refresh_Property,

				vec![json!(terminal_id), json!(property_id)],
			)
			.await
			{
				Some(Outcome) => Outcome,

				None => {
					Err(format!(
						"{}: terminal router did not handle the wire",

						Wire::Local_PTY_Refresh_Property
					))
				},
			}
		},

		Command::Enum::LocalPtySendSignal { terminal_id, signal } => {
			let RunTime = RequireRuntime(&Context, Wire::Local_PTY_Send_Signal)?;

			PTYSendSignal(
				RunTime,

				&[json!(terminal_id), Value::String(signal)],
			)
		},

		Command::Enum::LocalPtyResize { arguments } => {
			let RunTime = RequireRuntime(&Context, Wire::Local_PTY_Resize)?;

			LocalPTYResize(RunTime, arguments).await
		},

		Command::Enum::LocalPtySerializeTerminalState => {
			let RunTime = RequireRuntime(
				&Context,

				Wire::Local_PTY_Serialize_Terminal_State,
			)?;

			SerializeTerminalState(RunTime).await
		},

		Command::Enum::LocalPtyShutdownAll => {
			let RunTime = RequireRuntime(&Context, Wire::Local_PTY_Shutdown_All)?;

			PTYShutdownAll(RunTime).await
		},

		Command::Enum::LocalPtySetTerminalLayoutInfo { payload } => {
			let RunTime = RequireRuntime(
				&Context,

				Wire::Local_PTY_Set_Terminal_Layout_Info,
			)?;

			let Store:Arc<dyn Common::Storage::Provider::Trait> =
				RunTime.Environment.Require();

			let _ = Store
				.UpdateStorageValue(
					true,

					Wire::Terminal_Layout_Info.to_string(),

					Some(payload),
				)
				.await;

			Ack("Terminal:TerminalRouter")
		},

		Command::Enum::LocalPtySpawn { options }

		| Command::Enum::TerminalCreate { options } => {
			let RunTime = RequireRuntime(&Context, CommandWire)?;

			TerminalCreate(RunTime, vec![options]).await
		},

		Command::Enum::LocalPtyUninstallAllAutoReplies => {
			let RunTime = RequireRuntime(
				&Context,

				Wire::Local_PTY_Uninstall_All_Auto_Replies,
			)?;

			let Handle = RequireHandle(
				&Context,

				Wire::Local_PTY_Uninstall_All_Auto_Replies,
			)?;

			match TerminalRoute(
				RunTime,

				Handle,

				Wire::Local_PTY_Uninstall_All_Auto_Replies,

				Vec::new(),
			)
			.await
			{
				Some(Outcome) => Outcome,

				None => {
					Err(format!(
						"{}: terminal router did not handle the wire",

						Wire::Local_PTY_Uninstall_All_Auto_Replies
					))
				},
			}
		},

		Command::Enum::NotificationEndProgress { id } => {
			let Handle =
				RequireHandle(&Context, Wire::Notification_End_Progress)?;

			NotificationEndProgress(Handle, vec![Value::String(id)]).await
		},

		Command::Enum::NotificationShow { message, severity, actions } => {
			let Handle = RequireHandle(&Context, Wire::Notification_Show)?;

			NotificationShow(
				Handle,

				vec![
					Value::String(message),

					Value::String(severity),

					actions,
				],
			)
			.await
		},

		Command::Enum::NotificationShowProgress { title, cancellable } => {
			let Handle =
				RequireHandle(&Context, Wire::Notification_Show_Progress)?;

			NotificationShowProgress(
				Handle,

				vec![Value::String(title), json!(cancellable)],
			)
			.await
		},

		Command::Enum::NotificationUpdateProgress { id, increment, message } => {
			let Handle =
				RequireHandle(&Context, Wire::Notification_Update_Progress)?;

			NotificationUpdateProgress(
				Handle,

				vec![
					Value::String(id),

					json!(increment),

					Value::String(message),
				],
			)
			.await
		},

		Command::Enum::OutputAppendLine { channel, text } => {
			let Handle = RequireHandle(&Context, Wire::Output_Append_Line)?;

			OutputAppendLine(
				Handle,

				vec![Value::String(channel), Value::String(text)],
			)
			.await
		},

		Command::Enum::OutputClear { channel } => {
			let Handle = RequireHandle(&Context, Wire::Output_Clear)?;

			OutputClear(Handle, vec![Value::String(channel)]).await
		},

		Command::Enum::OutputCreate { channel } => {
			let Handle = RequireHandle(&Context, Wire::Output_Create)?;

			OutputCreate(Handle, vec![Value::String(channel)]).await
		},

		Command::Enum::OutputDispose { channel } => {
			let Handle = RequireHandle(&Context, Wire::Output_Dispose)?;

			OutputDispose(Handle, vec![Value::String(channel)]).await
		},

		Command::Enum::OutputReplace { channel, text } => {
			let Handle = RequireHandle(&Context, Wire::Output_Replace)?;

			OutputReplace(
				Handle,

				vec![Value::String(channel), Value::String(text)],
			)
			.await
		},

		Command::Enum::OutputShow { channel } => {
			let Handle = RequireHandle(&Context, Wire::Output_Show)?;

			OutputShow(Handle, vec![Value::String(channel)]).await
		},

		Command::Enum::ProgressBegin { location, title, cancellable } => {
			let Handle = RequireHandle(&Context, Wire::Progress_Begin)?;

			ProgressBegin(
				Handle,

				vec![
					Value::String(location),

					Value::String(title),

					json!(cancellable),
				],
			)
			.await
		},

		Command::Enum::ProgressEnd { id } => {
			let Handle = RequireHandle(&Context, Wire::Progress_End)?;

			ProgressEnd(Handle, vec![Value::String(id)]).await
		},

		Command::Enum::ScmGetSourceControls => {
			let RunTime =
				RequireRuntime(&Context, Wire::Scm_Get_Source_Controls)?;

			let Provider:Arc<dyn Common::SourceControlManagement::Provider::Trait> =
				RunTime.Environment.Require();

			Provider
				.GetSourceControls()
				.await
				.map(|Providers| json!(Providers))
				.map_err(|Error| Error.to_string())
		},

		Command::Enum::ScmSetActiveProvider { handle } => {
			let RunTime =
				RequireRuntime(&Context, Wire::Scm_Set_Active_Provider)?;

			#[cfg(not(feature = "ReactorDiagnostics"))]
			use std::sync::atomic::Ordering as AtomicOrdering;

			let Handle = handle as u32;

			#[cfg(not(feature = "ReactorDiagnostics"))]
			RunTime
				.Environment
				.ApplicationState
				.Feature
				.Markers
				.ActiveSourceControlManagementProvider
				.store(Handle, AtomicOrdering::Relaxed);

			#[cfg(feature = "ReactorDiagnostics")]
			RunTime
				.Environment
				.ApplicationState
				.Feature
				.Markers
				.Handle
				.SetActiveProvider(Handle)
				.await;

			crate::dev_log!("scm", "scm:setActiveProvider handle={}", Handle);

			Ack("SCM:ActiveProviderSet")
		},

		Command::Enum::SearchCancel { search_id } => {
			let RunTime = RequireRuntime(&Context, Wire::Search_Cancel)?;

			match SearchRoute(RunTime, Wire::Search_Cancel, vec![search_id]).await
			{
				Some(Outcome) => Outcome,

				None => {
					Err(format!(
						"{}: search router did not handle the wire",

						Wire::Search_Cancel
					))
				},
			}
		},

		Command::Enum::SearchClearCache => {
			crate::Environment::Workspace::WorkspaceProvider::Cache::ClearFindFilesCache::Fn();

			Ack("Search:CacheCleared")
		},

		Command::Enum::SearchFileSearch { arguments } => {
			let RunTime = RequireRuntime(&Context, Wire::Search_File_Search)?;

			SearchFindFiles(RunTime, arguments).await
		},

		Command::Enum::SearchFindFiles { arguments } => {
			let RunTime = RequireRuntime(&Context, Wire::Search_Find_Files)?;

			SearchFindFiles(RunTime, arguments).await
		},

		Command::Enum::SearchFindInFiles { arguments } => {
			let RunTime = RequireRuntime(&Context, Wire::Search_Find_In_Files)?;

			SearchFindInFiles(RunTime, arguments).await
		},

		Command::Enum::SearchOnDidChangeResult => Ack("Search:EventAck"),

		Command::Enum::SearchSearchFile { arguments } => {
			let RunTime = RequireRuntime(&Context, Wire::Search_Search_File)?;

			SearchFindFiles(RunTime, arguments).await
		},

		Command::Enum::SearchSearchText { arguments } => {
			let RunTime = RequireRuntime(&Context, Wire::Search_Search_Text)?;

			SearchFindInFiles(RunTime, arguments).await
		},

		Command::Enum::SearchTextSearch { arguments } => {
			let RunTime = RequireRuntime(&Context, Wire::Search_Text_Search)?;

			SearchFindInFiles(RunTime, arguments).await
		},

		Command::Enum::StorageClose => Ack("Storage:Closed"),

		Command::Enum::StorageDelete { key } => {
			let RunTime = RequireRuntime(&Context, Wire::Storage_Delete)?;

			StorageDelete(RunTime, vec![Value::String(key)]).await
		},

		Command::Enum::StorageGet { key } => {
			let RunTime = RequireRuntime(&Context, Wire::Storage_Get)?;

			StorageGet(RunTime, vec![Value::String(key)]).await
		},

		Command::Enum::StorageGetItems { request } => {
			let RunTime = RequireRuntime(&Context, Wire::Storage_Get_Items)?;

			StorageGetItems(RunTime, vec![request]).await
		},

		Command::Enum::StorageIsUsed { request } => {
			let RunTime = RequireRuntime(&Context, Wire::Storage_Is_Used)?;

			StorageIsUsed(RunTime, vec![request]).await
		},

		Command::Enum::StorageKeys => {
			let RunTime = RequireRuntime(&Context, Wire::Storage_Keys)?;

			StorageKeys(RunTime).await
		},

		Command::Enum::StorageLogStorage { payload }

		| Command::Enum::StorageOnDidChangeItems { payload } => {
			if let Some(Handle) = Context.ApplicationHandle() {
				let _ = Handle.emit("sky://storage/changed", &payload);
			}

			Ack("Storage:EventAck")
		},

		Command::Enum::StorageOptimize => {
			let RunTime = RequireRuntime(&Context, Wire::Storage_Optimize)?;

			let Handle = RequireHandle(&Context, Wire::Storage_Optimize)?;

			match StorageRoute(
				RunTime,

				Handle,

				Wire::Storage_Optimize,

				Vec::new(),
			)
			.await
			{
				Some(Outcome) => Outcome,

				None => {
					Err(format!(
						"{}: storage router did not handle the wire",

						Wire::Storage_Optimize
					))
				},
			}
		},

		Command::Enum::StorageSet { key, value } => {
			let RunTime = RequireRuntime(&Context, Wire::Storage_Set)?;

			StorageSet(RunTime, vec![Value::String(key), value]).await
		},

		Command::Enum::StorageUpdateItems { request } => {
			let RunTime = RequireRuntime(&Context, Wire::Storage_Update_Items)?;

			StorageUpdateItems(RunTime, vec![request]).await
		},

		Command::Enum::TasksExecuteTask { task } => {
			TaskCommand(&Context, Wire::Tasks_Execute_Task, task).await
		},

		Command::Enum::TasksGetTaskExecution { request } => {
			TaskCommand(&Context, Wire::Tasks_Get_Task_Execution, request).await
		},

		Command::Enum::TasksGetTasks { filter } => {
			TaskCommand(&Context, Wire::Tasks_Get_Tasks, filter).await
		},

		Command::Enum::ProcessGetArch => {
			Ok(json!(match std::env::consts::ARCH {
				"x86_64" => "x64",
				"aarch64" => "arm64",
				"x86" => "ia32",
				_ => "x64",
			}))
		},

		Command::Enum::ProcessGetCpuInfo => {
			// Return a single-entry array matching Node.js `os.cpus()` shape.
			Ok(json!([{
				"model": format!("{} ({})", std::env::consts::ARCH, std::env::consts::OS),
				"speed": 0u32,
				"times": { "idle": 0u64, "irq": 0u64, "nice": 0u64, "sys": 0u64, "user": 0u64 },
			}]))
		},

		Command::Enum::ProcessGetExecPath => {
			Ok(json!(
				std::env::current_exe()
					.unwrap_or_default()
					.to_string_lossy()
					.into_owned()
			))
		},

		Command::Enum::ProcessGetMemoryInfo => {
			// Electron's `process.getProcessMemoryInfo()` shape, in KILOBYTES
			// (VS Code's About/diagnostics panel multiplies accordingly). Real
			// resident-set numbers via sysinfo; peak and private/shared splits
			// aren't exposed by sysinfo, so resident is reported for all three
			// resident-derived fields.
			let ResidentKB = sysinfo::get_current_pid()
				.ok()
				.and_then(|PID| {
					let mut System = sysinfo::System::new().ok()?;

					System.refresh_processes(
						sysinfo::ProcessesToUpdate::Some(&[PID]),

						true,
					);

					System
						.process(PID)
						.map(|Process| Process.memory() / 1024)
				})
				.unwrap_or(0);

			Ok(json!({
				"peakWorkingSetSize": ResidentKB,
				"privateBytes": ResidentKB,
				"sharedBytes": 0u64,
				"workingSetSize": ResidentKB,
			}))
		},

		Command::Enum::ProcessGetPid => Ok(json!(std::process::id())),

		Command::Enum::ProcessGetPlatform => {
			Ok(json!(match std::env::consts::OS {
				"windows" => "win32",
				"macos" => "darwin",
				_ => "linux",
			}))
		},

		Command::Enum::TerminalHide { terminal_id } => {
			let RunTime = RequireRuntime(&Context, Wire::Terminal_Hide)?;

			TerminalHide(RunTime, vec![json!(terminal_id)]).await
		},

		Command::Enum::TerminalShow { terminal_id, preserve_focus } => {
			let RunTime = RequireRuntime(&Context, Wire::Terminal_Show)?;

			TerminalShow(
				RunTime,

				vec![json!(terminal_id), json!(preserve_focus)],
			)
			.await
		},

		Command::Enum::ThemesGetActive => {
			let RunTime = RequireRuntime(&Context, Wire::Themes_Get_Active)?;

			ThemesGetActive(RunTime).await
		},

		Command::Enum::ThemesList => {
			let RunTime = RequireRuntime(&Context, Wire::Themes_List)?;

			ThemesList(RunTime).await
		},

		Command::Enum::ThemesSet { theme_id } => {
			let RunTime = RequireRuntime(&Context, Wire::Themes_Set)?;

			ThemesSet(RunTime, vec![Value::String(theme_id)]).await
		},

		Command::Enum::WindowGetActiveWindowCount => Ok(json!(1)),

		Command::Enum::WindowSetTitle { title } => {
			let Handle = RequireHandle(&Context, Wire::Window_Set_Title)?;

			if !title.is_empty() {
				if let Some(Window) = Handle.get_webview_window("main") {
					let _ = Window.set_title(&title);
				}
			}

			Ack("Window:TitleSet")
		},

		Command::Enum::WorkbenchGetConfiguration => {
			let RunTime =
				RequireRuntime(&Context, Wire::Workbench_Get_Configuration)?;

			WorkbenchConfiguration(RunTime, Vec::new()).await
		},

		Command::Enum::WorkingCopyGetAllDirty => {
			let RunTime =
				RequireRuntime(&Context, Wire::Working_Copy_Get_All_Dirty)?;

			WorkingCopyGetAllDirty(RunTime).await
		},

		Command::Enum::WorkingCopyGetDirtyCount => {
			let RunTime =
				RequireRuntime(&Context, Wire::Working_Copy_Get_Dirty_Count)?;

			WorkingCopyGetDirtyCount(RunTime).await
		},

		Command::Enum::WorkingCopyIsDirty { uri } => {
			let RunTime =
				RequireRuntime(&Context, Wire::Working_Copy_Is_Dirty)?;

			WorkingCopyIsDirty(RunTime, vec![Value::String(uri)]).await
		},

		Command::Enum::WorkingCopySetDirty { uri, dirty } => {
			let RunTime =
				RequireRuntime(&Context, Wire::Working_Copy_Set_Dirty)?;

			WorkingCopySetDirty(
				RunTime,

				vec![Value::String(uri), json!(dirty)],
			)
			.await
		},

		Command::Enum::WorkspacesAddFolder { uri, name } => {
			let RunTime = RequireRuntime(&Context, Wire::Workspaces_Add_Folder)?;

			WorkSpacesAddFolder(RunTime, vec![Value::String(uri), name]).await
		},

		Command::Enum::WorkspacesAddRecentlyOpened { entries } => {
			WorkspacesCommand(
				&Context,

				Wire::Workspaces_Add_Recently_Opened,

				vec![Value::Array(entries)],
			)
			.await
		},

		Command::Enum::WorkspacesClearRecentlyOpened => {
			WorkspacesCommand(
				&Context,

				Wire::Workspaces_Clear_Recently_Opened,

				Vec::new(),
			)
			.await
		},

		Command::Enum::WorkspacesCreateUntitledWorkspace => {
			WorkspacesCommand(
				&Context,

				Wire::Workspaces_Create_Untitled_Workspace,

				Vec::new(),
			)
			.await
		},

		Command::Enum::WorkspacesDeleteUntitledWorkspace { target } => {
			WorkspacesCommand(
				&Context,

				Wire::Workspaces_Delete_Untitled_Workspace,

				vec![target],
			)
			.await
		},

		Command::Enum::WorkspacesEnterWorkspace { target } => {
			WorkspacesCommand(
				&Context,

				Wire::Workspaces_Enter_Workspace,

				vec![target],
			)
			.await
		},

		Command::Enum::WorkspacesAddWorkSpaceFolders { uri, name } => {
			let RunTime =
				RequireRuntime(&Context, Wire::Workspaces_Add_Work_Space_Folders)?;

			WorkSpacesAddFolder(RunTime, vec![Value::String(uri), name]).await
		},

		Command::Enum::WorkspacesGetDirtyWorkspaces => {
			let RunTime = RequireRuntime(
				&Context,

				Wire::Workspaces_Get_Dirty_Workspaces,
			)?;

			let Handle =
				RequireHandle(&Context, Wire::Workspaces_Get_Dirty_Workspaces)?;

			match WorkspacesRoute(
				Handle,

				RunTime,

				Wire::Workspaces_Get_Dirty_Workspaces,

				Vec::new(),
			)
			.await
			{
				Some(Outcome) => Outcome,

				None => {
					Err(format!(
						"{}: workspaces router did not handle the wire",

						Wire::Workspaces_Get_Dirty_Workspaces
					))
				},
			}
		},

		Command::Enum::WorkspacesGetFolders => {
			let RunTime = RequireRuntime(&Context, Wire::Workspaces_Get_Folders)?;

			WorkSpacesGetFolders(RunTime).await
		},

		Command::Enum::WorkspacesGetName => {
			let RunTime = RequireRuntime(&Context, Wire::Workspaces_Get_Name)?;

			WorkSpacesGetName(RunTime).await
		},

		Command::Enum::WorkspacesGetRecentlyOpened => {
			crate::IPC::WindServiceHandlers::Shared::Utilities::Path::RecentlyOpened::Read::Fn()
		},

		Command::Enum::WorkspacesGetWorkSpaceName => {
			let RunTime =
				RequireRuntime(&Context, Wire::Workspaces_Get_Work_Space_Name)?;

			LabelGetWorkSpace(RunTime).await
		},

		Command::Enum::WorkspacesGetWorkspace => {
			let RunTime = RequireRuntime(&Context, Wire::Workspaces_Get_Workspace)?;

			WorkSpacesGetFolders(RunTime).await
		},

		Command::Enum::WorkspacesGetWorkspaceFolders => {
			let RunTime =
				RequireRuntime(&Context, Wire::Workspaces_Get_Workspace_Folders)?;

			WorkSpacesGetFolders(RunTime).await
		},

		Command::Enum::WorkspacesGetWorkspaceIdentifier => {
			let RunTime = RequireRuntime(
				&Context,

				Wire::Workspaces_Get_Workspace_Identifier,
			)?;

			let Handle = RequireHandle(
				&Context,

				Wire::Workspaces_Get_Workspace_Identifier,
			)?;

			match WorkspacesRoute(
				Handle,

				RunTime,

				Wire::Workspaces_Get_Workspace_Identifier,

				Vec::new(),
			)
			.await
			{
				Some(Outcome) => Outcome,

				None => {
					Err(format!(
						"{}: workspaces router did not handle the wire",

						Wire::Workspaces_Get_Workspace_Identifier
					))
				},
			}
		},

		Command::Enum::WorkspacesRemoveFolder { uri } => {
			let RunTime =
				RequireRuntime(&Context, Wire::Workspaces_Remove_Folder)?;

			WorkSpacesRemoveFolder(RunTime, vec![Value::String(uri)]).await
		},

		Command::Enum::WorkspacesRemoveRecentlyOpened { uri } => {
			WorkspacesCommand(
				&Context,

				Wire::Workspaces_Remove_Recently_Opened,

				vec![Value::String(uri)],
			)
			.await
		},

		Command::Enum::WorkspacesRemoveWorkSpaceFolders { uri } => {
			let RunTime = RequireRuntime(
				&Context,

				Wire::Workspaces_Remove_Work_Space_Folders,
			)?;

			WorkSpacesRemoveFolder(RunTime, vec![Value::String(uri)]).await
		},
	}
}

/// A typed intentional null acknowledgement with the given static reason.
fn Ack(Reason:&'static str) -> Result<Value, String> {
	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::Struct::New(Reason),
	)
}

/// Replicates `SourceControl::Debug::SourceURI::Fn` verbatim: resolves a DAP
/// `Source` and session id to a `debug:sourceReference` URI, a `file:` URI or
/// `null` (the `debug:asDebugSourceUri` route arm is pure and ignores its
/// runtime and handle, so the row is detached).
fn DebugSourceURI(Source:&Value, SessionID:&str) -> Value {
	let SourceReference =
		Source.get("sourceReference").and_then(Value::as_u64).unwrap_or(0);

	if SourceReference > 0 {
		return json!(format!(
			"debug:sourceReference?sourceReference={}{}",
			SourceReference,
			(match SessionID.is_empty() {
				true => String::new(),

				false => format!("&session={}", SessionID),
			})
		));
	}

	let Some(Path) = Source
		.get("path")
		.and_then(Value::as_str)
		.filter(|Text| !Text.is_empty())
	else {
		return Value::Null;
	};

	if Path.contains("://") {
		return json!(Path);
	}

	match url::Url::from_file_path(Path) {
		Ok(URL) => json!(URL.as_str()),

		Err(_) => json!(format!("file://{}", Path.replace('\\', "/"))),
	}
}

/// Routes one `localPty:*` command through the existing terminal router
/// verbatim.
///
/// Every wave-9 `localPty` descriptor row is a wire `TerminalRouter::route`
/// claims, so the router's `None` outcome is unreachable here; it still maps
/// to a documented error naming the wire.
async fn TerminalCommand(
	Context:&ExecutionContext::Struct,

	Wire:&str,

	arguments:Vec<Value>,
) -> Result<Value, String> {
	let RunTime = RequireRuntime(Context, Wire)?;

	let Handle = RequireHandle(Context, Wire)?;

	match TerminalRoute(RunTime, Handle, Wire, arguments).await {
		Some(Outcome) => Outcome,

		None => {
			Err(format!("{}: terminal router did not handle the wire", Wire))
		},
	}
}

/// Routes one `workspaces:*` command through the existing workspace router
/// verbatim.
///
/// Every wave-9 workspace descriptor row is a wire
/// `WorkSpacesRouter::route` claims, so the router's `None` outcome is
/// unreachable here; it still maps to a documented error naming the wire.
async fn WorkspacesCommand(
	Context:&ExecutionContext::Struct,

	Wire:&str,

	arguments:Vec<Value>,
) -> Result<Value, String> {
	let RunTime = RequireRuntime(Context, Wire)?;

	let Handle = RequireHandle(Context, Wire)?;

	match WorkspacesRoute(Handle, RunTime, Wire, arguments).await {
		Some(Outcome) => Outcome,

		None => {
			Err(format!("{}: workspaces router did not handle the wire", Wire))
		},
	}
}

/// Routes one `git:*` command through the existing Git router verbatim.
async fn GitCommand(
	Context:&ExecutionContext::Struct,

	Wire:&str,

	arguments:Vec<Value>,
) -> Result<Value, String> {
	let RunTime = RequireRuntime(Context, Wire)?;

	let Handle = RequireHandle(Context, Wire)?;

	Store::Foundation::Discard::Routed::Fn(
		GitRoute(Handle, RunTime, Wire, arguments).await,
		Wire,
	)
}

/// Routes one `tasks:*` command through the existing Task router verbatim.
///
/// Every `tasks:*` descriptor row is a colon wire the Task router claims
/// natively, so the router's `None` outcome is unreachable here; it still maps
/// to `Discard::Unhandled::Fn(Wire)` through `Discard::Routed::Fn`.
async fn TaskCommand(
	Context:&ExecutionContext::Struct,

	Wire:&str,

	Payload:Value,
) -> Result<Value, String> {
	let RunTime = RequireRuntime(Context, Wire)?;

	Store::Foundation::Discard::Routed::Fn(
		TaskRouteCommand(&RunTime, Wire, &[Payload]).await,
		Wire,
	)
}

/// The carried runtime, or a documented missing-context error naming `Wire`.
fn RequireRuntime(
	Context:&ExecutionContext::Struct,

	Wire:&str,
) -> Result<Arc<ApplicationRunTime>, String> {
	Context.RunTime().cloned().ok_or_else(|| {
		format!("{}: requires an application runtime context", Wire)
	})
}

/// The carried application handle, or a documented missing-context error
/// naming `Wire`.
fn RequireHandle(
	Context:&ExecutionContext::Struct,

	Wire:&str,
) -> Result<AppHandle<Wry>, String> {
	Context.ApplicationHandle().cloned().ok_or_else(|| {
		format!("{}: requires an application handle context", Wire)
	})
}

use std::sync::Arc;

use Common::{
	Debug::Trait as _,
	Environment::Requires::Trait as _,
	SourceControlManagement::Provider::Trait as _,
	Storage::Provider::Trait as _,
};
use serde_json::{Value, json};
use tauri::{AppHandle, Emitter, Manager, Wry};
use Store::Foundation::Vocabulary::IPC as Wire;

use crate::{
	IPC::WindServiceHandlers::{
		Dispatch::Commands::{
			Execute::Fn as CommandsExecute,
			GetAll::Fn as CommandsGetAll,
		},
		Editor::{
			Configuration::{
				Get::Fn as ConfigurationGet,
				Router::route::Fn as ConfigurationRoute,
				Update::Fn as ConfigurationUpdate,
				Workbench::Fn as WorkbenchConfiguration,
			},
			Output::{
				OutputAppendLine::Fn as OutputAppendLine,
				OutputClear::Fn as OutputClear,
				OutputCreate::Fn as OutputCreate,
				OutputDispose::Fn as OutputDispose,
				OutputReplace::Fn as OutputReplace,
				OutputShow::Fn as OutputShow,
			},
			Search::{
				FindFiles::Fn as SearchFindFiles,
				FindInFiles::Fn::Fn as SearchFindInFiles,
				SearchRouter::route as SearchRoute,
			},
			Storage::{
				Router::route as StorageRoute,
				StorageDelete::Fn as StorageDelete,
				StorageGet::Fn as StorageGet,
				StorageGetItems::Fn as StorageGetItems,
				StorageIsUsed::Fn::Fn as StorageIsUsed,
				StorageKeys::Fn as StorageKeys,
				StorageSet::Fn as StorageSet,
				StorageUpdateItems::Fn as StorageUpdateItems,
			},
			UI::{
				Decorations::{
					DecorationsClear::Fn as DecorationsClear,
					DecorationsGetMany::Fn as DecorationsGetMany,
					DecorationsSet::Fn as DecorationsSet,
				},
				Keybinding::{
					KeybindingAdd::Fn as KeybindingAdd,
					KeybindingEvaluateWhen::Fn as KeybindingEvaluateWhen,
					KeybindingGetAll::Fn as KeybindingGetAll,
					KeybindingLookup::Fn as KeybindingLookup,
					KeybindingRemove::Fn as KeybindingRemove,
					KeybindingResolve::Fn::Fn as KeybindingResolve,
				},
				Notification::{
					NotificationEndProgress::Fn as NotificationEndProgress,
					NotificationShow::Fn as NotificationShow,
					NotificationShowProgress::Fn as NotificationShowProgress,
					NotificationUpdateProgress::Fn as NotificationUpdateProgress,
				},
				Progress::{
					ProgressBegin::Fn as ProgressBegin,
					ProgressEnd::Fn as ProgressEnd,
				},
				Themes::{
					ThemesGetActive::Fn as ThemesGetActive,
					ThemesList::Fn as ThemesList,
					ThemesSet::Fn as ThemesSet,
				},
				WorkingCopy::{
					WorkingCopyGetAllDirty::Fn as WorkingCopyGetAllDirty,
					WorkingCopyGetDirtyCount::Fn as WorkingCopyGetDirtyCount,
					WorkingCopyIsDirty::Fn as WorkingCopyIsDirty,
					WorkingCopySetDirty::Fn as WorkingCopySetDirty,
				},
				Workspaces::{
					WorkSpacesAddFolder::Fn as WorkSpacesAddFolder,
					WorkSpacesGetFolders::Fn as WorkSpacesGetFolders,
					WorkSpacesGetName::Fn as WorkSpacesGetName,
					WorkSpacesRemoveFolder::Fn as WorkSpacesRemoveFolder,
				},
			},
			Workspaces::WorkSpacesRouter::route as WorkspacesRoute,
		},
		Native::Terminal::{
			LocalPTY::{
				AttachToProcess::Fn as AttachToProcess,
				DetachFromProcess::Fn as DetachFromProcess,
				LocalPTYCreateProcess::Fn as LocalPTYCreateProcess,
				LocalPTYGetDefaultShell::Fn as LocalPTYGetDefaultShell,
				LocalPTYGetEnvironment::Fn as LocalPTYGetEnvironment,
				LocalPTYGetProfiles::Fn as LocalPTYGetProfiles,
				LocalPTYResize::Fn as LocalPTYResize,
			},
			Session::{
				PTYMisc::{
					Acknowledge::Fn as PTYAcknowledge,
					Clear_Buffer::Fn as PTYClearBuffer,
					Get_Cwd::Fn as PTYGetCwd,
					Get_Initial_Cwd::Fn as PTYGetInitialCwd,
					Send_Signal::Fn as PTYSendSignal,
					Shutdown_All::Fn as PTYShutdownAll,
				},
				SerializeTerminalState::Fn as SerializeTerminalState,
				TerminalCreate::Fn as TerminalCreate,
				TerminalDispose::Fn as TerminalDispose,
				TerminalHide::Fn as TerminalHide,
				TerminalSendText::Fn as TerminalSendText,
				TerminalShow::Fn as TerminalShow,
			},
			TerminalRouter::route as TerminalRoute,
		},
		SourceControl::Git::Router::route as GitRoute,
		Workspace::Navigation::Label::LabelGetWorkSpace::Fn as LabelGetWorkSpace,
	},
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	Track::Effect::CreateEffectForRequest::Task::RouteCommand::Fn as TaskRouteCommand,
};
use super::super::{Command, ExecutionContext};
