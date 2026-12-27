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
//! - Each row's `wire` is the existing `Store::Foundation::Vocabulary::IPC`
//!   constant, its `channel` is the matching `Common::IPC::Channel::Enum`
//!   variant, its `lane` is derived from `channel.Priority()` and its `target`
//!   names the existing handler or router that owns the wire.
//! - Each row's `capability` is the stable `domain.verb` id of the native
//!   implementation; every row declares `Fallback::Legacy` so a missing
//!   capability returns `None` to the existing dispatcher.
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
//! - Rows MUST stay sorted by `wire`; `DescriptorsMatchChannels` asserts strict
//!   ascending order and a duplicate wire would break lookup.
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
//! - Provider-relay wires that cannot be served purely natively stay on the
//!   default dispatcher: `auth:*` (`auth:getSessions`, `:createSession`,
//!   `:removeSession`, `:validateToken`) forwards to Cocoon unconditionally;
//!   `scm:createSourceControl` forwards unconditionally; `debug:startDebugging`
//!   and `debug:stopDebugging` run their native effect and then always relay to
//!   Cocoon; `debug:getSessions` relays to Cocoon whenever the native provider
//!   tracks no sessions; `decorations:get` queries a Cocoon provider on a cache
//!   miss; `quickInput:showInputBox` and `quickInput:showQuickPick` await the
//!   user-interface provider roundtrip. `tasks:fetchTasks` and
//!   `tasks:taskExecutions` are claimed natively by the Task router but have no
//!   Vocabulary/Channel constant yet, so they have no row here. The
//!   high-frequency short-circuited wires (`output:append`, `progress:report`,
//!   `themes:getColorTheme`,
//!   `commands:registerCommand`/`unregisterCommand`/`onDidRegisterCommand`/
//!   `onDidExecuteCommand`, `logger:*`, `log:*`) have no row; they stay on the
//!   default dispatcher.

/// The descriptor-backed non-file command rows, sorted by wire.
const ROWS:&[CommandDescriptor::Struct] = &[
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Commands_Execute,

					channel:Common::IPC::Channel::Enum::CommandsExecute,

					args:&[ArgSpec::Struct {
						name:"command_id",

						source:ArgSource::Enum::Positional(0),

						kind:ArgKind::Enum::String,

						required:true,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"command result JSON (the executed command's return value)",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::CommandsExecute),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Dispatch::Commands::Execute::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("commands.execute"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Commands_Execute_Command,

					channel:Common::IPC::Channel::Enum::CommandsExecuteCommand,

					args:&[ArgSpec::Struct {
						name:"command_id",

						source:ArgSource::Enum::Positional(0),

						kind:ArgKind::Enum::String,

						required:true,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"command result JSON (the executed command's return value)",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::CommandsExecuteCommand),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Dispatch::Commands::Execute::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("commands.executeCommand"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Commands_Get_All,

					channel:Common::IPC::Channel::Enum::CommandsGetAll,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"string[] of registered command identifiers",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::CommandsGetAll),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Dispatch::Commands::GetAll::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("commands.getAll"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Commands_Get_Commands,

					channel:Common::IPC::Channel::Enum::CommandsGetCommands,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"string[] of registered command identifiers",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::CommandsGetCommands),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Dispatch::Commands::GetAll::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("commands.getCommands"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Configuration_Get,

					channel:Common::IPC::Channel::Enum::ConfigurationGet,

					args:&[ArgSpec::Struct {
						name:"configuration key",

						source:ArgSource::Enum::Positional(0),

						kind:ArgKind::Enum::Json,

						required:false,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"JSON configuration value (whole configuration when key is absent/null)",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::ConfigurationGet),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::Configuration::Get::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("configuration.get"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Configuration_Get_Value,

					channel:Common::IPC::Channel::Enum::ConfigurationGetValue,

					args:&[ArgSpec::Struct {
						name:"configuration key",

						source:ArgSource::Enum::Positional(0),

						kind:ArgKind::Enum::Json,

						required:false,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"JSON configuration value (whole configuration when key is absent/null)",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::ConfigurationGetValue),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::Configuration::Get::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("configuration.getValue"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Configuration_Inspect,

					channel:Common::IPC::Channel::Enum::ConfigurationInspect,

					args:&[
						ArgSpec::Struct {
							name:"configuration key",

							source:ArgSource::Enum::Positional(0),

							kind:ArgKind::Enum::Json,

							required:false,
						},
						ArgSpec::Struct {
							name:"overrides",

							source:ArgSource::Enum::Positional(1),

							kind:ArgKind::Enum::Json,

							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"{ value, defaultValue, userValue, workspaceValue, workspaceFolderValue, memoryValue }",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::ConfigurationInspect),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::Configuration::Router::route::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("configuration.inspect"),

					fallback:Fallback::Legacy,

					context:Context::Enum::RuntimeAndHandle,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Configuration_Lookup,

					channel:Common::IPC::Channel::Enum::ConfigurationLookup,

					args:&[ArgSpec::Struct {
						name:"configuration key",

						source:ArgSource::Enum::Positional(0),

						kind:ArgKind::Enum::Json,

						required:false,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"JSON configuration value (whole configuration when key is absent/null)",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::ConfigurationLookup),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::Configuration::Get::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("configuration.lookup"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Configuration_On_Did_Change,

					channel:Common::IPC::Channel::Enum::ConfigurationOnDidChange,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::ConfigurationOnDidChange),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::Configuration::Router::route::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("configuration.onDidChange"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Detached,

					contract:Contract::Event(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Configuration_Update,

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

							kind:ArgKind::Enum::Json,

							required:true,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::ConfigurationUpdate),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::Configuration::Update::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("configuration.update"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Configuration_Update_Value,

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

							kind:ArgKind::Enum::Json,

							required:true,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::ConfigurationUpdateValue),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::Configuration::Update::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("configuration.updateValue"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Debug_Add_Breakpoints,

					channel:Common::IPC::Channel::Enum::DebugAddBreakpoints,

					args:&[
						ArgSpec::Struct {
							name:"breakpoints",

							source:ArgSource::Enum::Positional(0),

							kind:ArgKind::Enum::Json,

							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"null (or the empty-list acknowledgement when no breakpoint is given)",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::DebugAddBreakpoints),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::SourceControl::Debug::route::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("debug.addBreakpoints"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Debug_As_Debug_Source_URI,

					channel:Common::IPC::Channel::Enum::DebugAsDebugSourceURI,

					args:&[
						ArgSpec::Struct {
							name:"source",
							source:ArgSource::Enum::Positional(0),
							kind:ArgKind::Enum::Json,
							required:false,
						},
						ArgSpec::Struct {
							name:"session",
							source:ArgSource::Enum::Positional(1),
							kind:ArgKind::Enum::Json,
							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"string file: URI, debug:sourceReference URI or null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::DebugAsDebugSourceURI),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::SourceControl::Debug::route::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("debug.asDebugSourceUri"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Detached,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Debug_Get_Breakpoints,

					channel:Common::IPC::Channel::Enum::DebugGetBreakpoints,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"JSON array of stored breakpoints",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::DebugGetBreakpoints),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::SourceControl::Debug::route::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("debug.getBreakpoints"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Debug_Remove_Breakpoints,

					channel:Common::IPC::Channel::Enum::DebugRemoveBreakpoints,

					args:&[
						ArgSpec::Struct {
							name:"breakpoints",

							source:ArgSource::Enum::Positional(0),

							kind:ArgKind::Enum::Json,

							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"null (or the empty-list acknowledgement when no breakpoint is given)",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::DebugRemoveBreakpoints),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::SourceControl::Debug::route::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("debug.removeBreakpoints"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Decorations_Clear,

					channel:Common::IPC::Channel::Enum::DecorationsClear,

					args:&[ArgSpec::Struct {
						name:"uri",

						source:ArgSource::Enum::Positional(0),

						kind:ArgKind::Enum::String,

						required:true,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::DecorationsClear),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::UI::Decorations::DecorationsClear::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("decorations.clear"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Decorations_Get_Many,

					channel:Common::IPC::Channel::Enum::DecorationsGetMany,

					args:&[ArgSpec::Struct {
						name:"uris",

						source:ArgSource::Enum::Positional(0),

						kind:ArgKind::Enum::Json,

						required:false,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"object mapping cached decoration URI to its decoration JSON",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::DecorationsGetMany),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::UI::Decorations::DecorationsGetMany::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("decorations.getMany"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Decorations_Set,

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

							kind:ArgKind::Enum::Json,

							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::DecorationsSet),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::UI::Decorations::DecorationsSet::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("decorations.set"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Environment_Get,

					channel:Common::IPC::Channel::Enum::EnvironmentGet,

					args:&[ArgSpec::Struct {
						name:"environment key",

						source:ArgSource::Enum::Positional(0),

						kind:ArgKind::Enum::String,

						required:true,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"string",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::EnvironmentGet),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::Configuration::EnvironmentGet::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("environment.get"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Detached,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Git_Cancel,

					channel:Common::IPC::Channel::Enum::GitCancel,

					args:&[ArgSpec::Struct {
						name:"operationId",

						source:ArgSource::Enum::Positional(0),

						kind:ArgKind::Enum::Json,

						required:false,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::GitCancel),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::SourceControl::Git::Router::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("git.cancel"),

					fallback:Fallback::Legacy,

					context:Context::Enum::RuntimeAndHandle,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Git_Checkout,

					channel:Common::IPC::Channel::Enum::GitCheckout,

					args:&[
						ArgSpec::Struct {
							name:"operationId",

							source:ArgSource::Enum::Positional(0),

							kind:ArgKind::Enum::Json,

							required:false,
						},
						ArgSpec::Struct {
							name:"repoPath",

							source:ArgSource::Enum::Positional(1),

							kind:ArgKind::Enum::Json,

							required:false,
						},
						ArgSpec::Struct {
							name:"treeish",

							source:ArgSource::Enum::Positional(2),

							kind:ArgKind::Enum::Json,

							required:false,
						},
						ArgSpec::Struct {
							name:"detached",

							source:ArgSource::Enum::Positional(3),

							kind:ArgKind::Enum::Json,

							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::GitCheckout),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::SourceControl::Git::Router::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("git.checkout"),

					fallback:Fallback::Legacy,

					context:Context::Enum::RuntimeAndHandle,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Git_Clone,

					channel:Common::IPC::Channel::Enum::GitClone,

					args:&[
						ArgSpec::Struct {
							name:"operationId",

							source:ArgSource::Enum::Positional(0),

							kind:ArgKind::Enum::Json,

							required:false,
						},
						ArgSpec::Struct {
							name:"cloneUrl",

							source:ArgSource::Enum::Positional(1),

							kind:ArgKind::Enum::Json,

							required:false,
						},
						ArgSpec::Struct {
							name:"targetPath",

							source:ArgSource::Enum::Positional(2),

							kind:ArgKind::Enum::Json,

							required:false,
						},
						ArgSpec::Struct {
							name:"branch",

							source:ArgSource::Enum::Positional(3),

							kind:ArgKind::Enum::Json,

							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::GitClone),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::SourceControl::Git::Router::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("git.clone"),

					fallback:Fallback::Legacy,

					context:Context::Enum::RuntimeAndHandle,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Git_Exec,

					channel:Common::IPC::Channel::Enum::GitExec,

					args:&[
						ArgSpec::Struct {
							name:"request or argv",

							source:ArgSource::Enum::Positional(0),

							kind:ArgKind::Enum::Json,

							required:false,
						},
						ArgSpec::Struct {
							name:"cwd",

							source:ArgSource::Enum::Positional(1),

							kind:ArgKind::Enum::Json,

							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"{ exitCode, stdout, stderr }",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::GitExec),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::SourceControl::Git::Router::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("git.exec"),

					fallback:Fallback::Legacy,

					context:Context::Enum::RuntimeAndHandle,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Git_Fetch,

					channel:Common::IPC::Channel::Enum::GitFetch,

					args:&[
						ArgSpec::Struct {
							name:"operationId",

							source:ArgSource::Enum::Positional(0),

							kind:ArgKind::Enum::Json,

							required:false,
						},
						ArgSpec::Struct {
							name:"repoPath",

							source:ArgSource::Enum::Positional(1),

							kind:ArgKind::Enum::Json,

							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::GitFetch),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::SourceControl::Git::Router::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("git.fetch"),

					fallback:Fallback::Legacy,

					context:Context::Enum::RuntimeAndHandle,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Git_Is_Available,

					channel:Common::IPC::Channel::Enum::GitIsAvailable,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"boolean",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::GitIsAvailable),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::SourceControl::Git::Router::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("git.isAvailable"),

					fallback:Fallback::Legacy,

					context:Context::Enum::RuntimeAndHandle,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Git_Pull,

					channel:Common::IPC::Channel::Enum::GitPull,

					args:&[
						ArgSpec::Struct {
							name:"operationId",

							source:ArgSource::Enum::Positional(0),

							kind:ArgKind::Enum::Json,

							required:false,
						},
						ArgSpec::Struct {
							name:"repoPath",

							source:ArgSource::Enum::Positional(1),

							kind:ArgKind::Enum::Json,

							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"boolean (whether HEAD changed)",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::GitPull),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::SourceControl::Git::Router::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("git.pull"),

					fallback:Fallback::Legacy,

					context:Context::Enum::RuntimeAndHandle,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Git_Push,

					channel:Common::IPC::Channel::Enum::GitPush,

					args:&[
						ArgSpec::Struct {
							name:"operationId",

							source:ArgSource::Enum::Positional(0),

							kind:ArgKind::Enum::Json,

							required:false,
						},
						ArgSpec::Struct {
							name:"repoPath",

							source:ArgSource::Enum::Positional(1),

							kind:ArgKind::Enum::Json,

							required:false,
						},
						ArgSpec::Struct {
							name:"arguments",

							source:ArgSource::Enum::Positional(2),

							kind:ArgKind::Enum::Json,

							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"true",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::GitPush),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::SourceControl::Git::Router::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("git.push"),

					fallback:Fallback::Legacy,

					context:Context::Enum::RuntimeAndHandle,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Git_Rev_List_Count,

					channel:Common::IPC::Channel::Enum::GitRevListCount,

					args:&[
						ArgSpec::Struct {
							name:"repoPath",

							source:ArgSource::Enum::Positional(0),

							kind:ArgKind::Enum::Json,

							required:false,
						},
						ArgSpec::Struct {
							name:"fromRef",

							source:ArgSource::Enum::Positional(1),

							kind:ArgKind::Enum::Json,

							required:false,
						},
						ArgSpec::Struct {
							name:"toRef",

							source:ArgSource::Enum::Positional(2),

							kind:ArgKind::Enum::Json,

							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"number (commit count)",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::GitRevListCount),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::SourceControl::Git::Router::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("git.revListCount"),

					fallback:Fallback::Legacy,

					context:Context::Enum::RuntimeAndHandle,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Git_Rev_Parse,

					channel:Common::IPC::Channel::Enum::GitRevParse,

					args:&[
						ArgSpec::Struct {
							name:"repoPath",

							source:ArgSource::Enum::Positional(0),

							kind:ArgKind::Enum::Json,

							required:false,
						},
						ArgSpec::Struct {
							name:"reference",

							source:ArgSource::Enum::Positional(1),

							kind:ArgKind::Enum::Json,

							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"string (resolved commit hash)",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::GitRevParse),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::SourceControl::Git::Router::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("git.revParse"),

					fallback:Fallback::Legacy,

					context:Context::Enum::RuntimeAndHandle,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Keybinding_Add,

					channel:Common::IPC::Channel::Enum::KeybindingAdd,

					args:&[
						ArgSpec::Struct {
							name:"commandId",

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

							kind:ArgKind::Enum::Json,

							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::KeybindingAdd),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::UI::Keybinding::KeybindingAdd::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("keybinding.add"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Keybinding_Evaluate_When,

					channel:Common::IPC::Channel::Enum::KeybindingEvaluateWhen,

					args:&[
						ArgSpec::Struct {
							name:"when clause",

							source:ArgSource::Enum::Positional(0),

							kind:ArgKind::Enum::Json,

							required:false,
						},
						ArgSpec::Struct {
							name:"context",

							source:ArgSource::Enum::Positional(1),

							kind:ArgKind::Enum::Json,

							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"boolean",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::KeybindingEvaluateWhen),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::UI::Keybinding::KeybindingEvaluateWhen::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("keybinding.evaluateWhen"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Keybinding_Get_All,

					channel:Common::IPC::Channel::Enum::KeybindingGetAll,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"array of dynamic keybinding entries [{ CommandID, Keybinding, When, Source? }]",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::KeybindingGetAll),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::UI::Keybinding::KeybindingGetAll::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("keybinding.getAll"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Keybinding_Lookup,

					channel:Common::IPC::Channel::Enum::KeybindingLookup,

					args:&[ArgSpec::Struct {
						name:"commandId",

						source:ArgSource::Enum::Positional(0),

						kind:ArgKind::Enum::String,

						required:true,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"string (stored key expression) or null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::KeybindingLookup),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::UI::Keybinding::KeybindingLookup::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("keybinding.lookup"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Keybinding_Remove,

					channel:Common::IPC::Channel::Enum::KeybindingRemove,

					args:&[ArgSpec::Struct {
						name:"commandId",

						source:ArgSource::Enum::Positional(0),

						kind:ArgKind::Enum::String,

						required:true,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::KeybindingRemove),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::UI::Keybinding::KeybindingRemove::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("keybinding.remove"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Keybinding_Resolve,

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

							kind:ArgKind::Enum::Json,

							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"winning keybinding rule JSON or null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::KeybindingResolve),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::UI::Keybinding::KeybindingResolve::Fn::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("keybinding.resolve"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Accept_Detach_Instance_Reply,

					channel:Common::IPC::Channel::Enum::LocalPTYAcceptDetachInstanceReply,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYAcceptDetachInstanceReply),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Acknowledge::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.acceptDetachInstanceReply"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Detached,

					contract:Contract::Notification(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Acknowledge_Data_Event,

					channel:Common::IPC::Channel::Enum::LocalPTYAcknowledgeDataEvent,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYAcknowledgeDataEvent),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.acknowledgeDataEvent"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Detached,

					contract:Contract::Notification(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Attach_To_Process,

					channel:Common::IPC::Channel::Enum::LocalPTYAttachToProcess,

					args:&[ArgSpec::Struct {
						name:"terminal id or options",
						source:ArgSource::Enum::Positional(0),
						kind:ArgKind::Enum::Json,
						required:false,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"{ id, pid } or null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYAttachToProcess),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::LocalPTY::AttachToProcess::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.attachToProcess"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Clear_Buffer,

					channel:Common::IPC::Channel::Enum::LocalPTYClearBuffer,

					args:&[
						ArgSpec::Struct {
							name:"terminal_id",
							source:ArgSource::Enum::Positional(0),
							kind:ArgKind::Enum::Json,
							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYClearBuffer),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Clear_Buffer::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.clearBuffer"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Detached,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Create_Process,

					channel:Common::IPC::Channel::Enum::LocalPTYCreateProcess,

					args:&[
						ArgSpec::Struct {
							name:"create options or positional arguments",
							source:ArgSource::Enum::Positional(0),
							kind:ArgKind::Enum::Json,
							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"number (bare positive terminal id)",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYCreateProcess),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::LocalPTY::LocalPTYCreateProcess::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.createProcess"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Detach_From_Process,

					channel:Common::IPC::Channel::Enum::LocalPTYDetachFromProcess,

					args:&[ArgSpec::Struct {
						name:"terminal id or options",
						source:ArgSource::Enum::Positional(0),
						kind:ArgKind::Enum::Json,
						required:false,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYDetachFromProcess),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::LocalPTY::DetachFromProcess::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.detachFromProcess"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::Notification(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Dispose,

					channel:Common::IPC::Channel::Enum::LocalPTYDispose,

					args:&[
						ArgSpec::Struct {
							name:"terminal_id",
							source:ArgSource::Enum::Positional(0),
							kind:ArgKind::Enum::Number,
							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYDispose),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::Session::TerminalDispose::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.dispose"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Free_Port_Kill_Process,

					channel:Common::IPC::Channel::Enum::LocalPTYFreePortKillProcess,

					args:&[ArgSpec::Struct {
						name:"port",
						source:ArgSource::Enum::Positional(0),
						kind:ArgKind::Enum::Json,
						required:false,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYFreePortKillProcess),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.freePortKillProcess"),

					fallback:Fallback::Legacy,

					context:Context::Enum::RuntimeAndHandle,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Backend_OS,

					channel:Common::IPC::Channel::Enum::LocalPTYGetBackendOS,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"number: 1 = macOS, 2 = Linux, 3 = Windows",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYGetBackendOS),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.getBackendOS"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Detached,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Cwd,

					channel:Common::IPC::Channel::Enum::LocalPTYGetCwd,

					args:&[
						ArgSpec::Struct {
							name:"terminal_id",
							source:ArgSource::Enum::Positional(0),
							kind:ArgKind::Enum::Json,
							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"string current working directory (live lsof on Unix, recorded cwd fallback) or null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYGetCwd),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Get_Cwd::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.getCwd"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Default_System_Shell,

					channel:Common::IPC::Channel::Enum::LocalPTYGetDefaultSystemShell,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"string (default shell path)",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYGetDefaultSystemShell),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::LocalPTY::LocalPTYGetDefaultShell::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.getDefaultSystemShell"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Detached,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Environment,

					channel:Common::IPC::Channel::Enum::LocalPTYGetEnvironment,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"object mapping environment variable names to values",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYGetEnvironment),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::LocalPTY::LocalPTYGetEnvironment::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.getEnvironment"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Detached,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Initial_Cwd,

					channel:Common::IPC::Channel::Enum::LocalPTYGetInitialCwd,

					args:&[
						ArgSpec::Struct {
							name:"terminal_id",
							source:ArgSource::Enum::Positional(0),
							kind:ArgKind::Enum::Json,
							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"string recorded working directory or null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYGetInitialCwd),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Get_Initial_Cwd::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.getInitialCwd"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Latency,

					channel:Common::IPC::Channel::Enum::LocalPTYGetLatency,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"array (always [])",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYGetLatency),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.getLatency"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Detached,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Performance_Marks,

					channel:Common::IPC::Channel::Enum::LocalPTYGetPerformanceMarks,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"array (always [])",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYGetPerformanceMarks),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.getPerformanceMarks"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Detached,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Profiles,

					channel:Common::IPC::Channel::Enum::LocalPTYGetProfiles,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"array of ITerminalProfile { profileName, path, args, env, icon, isDefault }",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYGetProfiles),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::LocalPTY::LocalPTYGetProfiles::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.getProfiles"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Detached,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Revived_PTY_New_ID,

					channel:Common::IPC::Channel::Enum::LocalPTYGetRevivedPTYNewID,

					args:&[
						ArgSpec::Struct {
							name:"workspace id",
							source:ArgSource::Enum::Positional(0),
							kind:ArgKind::Enum::Json,
							required:false,
						},
						ArgSpec::Struct {
							name:"old terminal id",
							source:ArgSource::Enum::Positional(1),
							kind:ArgKind::Enum::Json,
							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"number (new terminal id)",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYGetRevivedPTYNewID),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.getRevivedPtyNewId"),

					fallback:Fallback::Legacy,

					context:Context::Enum::RuntimeAndHandle,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Terminal_Layout_Info,

					channel:Common::IPC::Channel::Enum::LocalPTYGetTerminalLayoutInfo,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"stored terminal layout JSON, or null when absent/unreadable",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYGetTerminalLayoutInfo),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.getTerminalLayoutInfo"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Get_WSL_Path,

					channel:Common::IPC::Channel::Enum::LocalPTYGetWSLPath,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYGetWSLPath),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Acknowledge::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.getWslPath"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Detached,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Input,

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

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYInput),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::Session::TerminalSendText::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.input"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Install_Auto_Reply,

					channel:Common::IPC::Channel::Enum::LocalPTYInstallAutoReply,

					args:&[
						ArgSpec::Struct {
							name:"auto-reply rule or match",
							source:ArgSource::Enum::Positional(0),
							kind:ArgKind::Enum::Json,
							required:false,
						},
						ArgSpec::Struct {
							name:"reply",
							source:ArgSource::Enum::Positional(1),
							kind:ArgKind::Enum::Json,
							required:false,
						},
						ArgSpec::Struct {
							name:"useCustomAnswer",
							source:ArgSource::Enum::Positional(2),
							kind:ArgKind::Enum::Json,
							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYInstallAutoReply),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.installAutoReply"),

					fallback:Fallback::Legacy,

					context:Context::Enum::RuntimeAndHandle,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_List_Processes,

					channel:Common::IPC::Channel::Enum::LocalPTYListProcesses,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"array of IProcessDetails",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYListProcesses),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.listProcesses"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Orphan_Question_Reply,

					channel:Common::IPC::Channel::Enum::LocalPTYOrphanQuestionReply,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYOrphanQuestionReply),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.orphanQuestionReply"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Detached,

					contract:Contract::Notification(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Process_Binary,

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

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYProcessBinary),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::Session::TerminalSendText::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.processBinary"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Reduce_Connection_Grace_Time,

					channel:Common::IPC::Channel::Enum::LocalPTYReduceConnectionGraceTime,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYReduceConnectionGraceTime),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.reduceConnectionGraceTime"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Detached,

					contract:Contract::Notification(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Refresh_Property,

					channel:Common::IPC::Channel::Enum::LocalPTYRefreshProperty,

					args:&[
						ArgSpec::Struct {
							name:"terminal_id",
							source:ArgSource::Enum::Positional(0),
							kind:ArgKind::Enum::Json,
							required:false,
						},
						ArgSpec::Struct {
							name:"property_id",
							source:ArgSource::Enum::Positional(1),
							kind:ArgKind::Enum::Json,
							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"string cwd (property 0), number pid (property 1) or null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYRefreshProperty),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.refreshProperty"),

					fallback:Fallback::Legacy,

					context:Context::Enum::RuntimeAndHandle,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Request_Detach_Instance,

					channel:Common::IPC::Channel::Enum::LocalPTYRequestDetachInstance,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYRequestDetachInstance),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Acknowledge::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.requestDetachInstance"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Detached,

					contract:Contract::Notification(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Resize,

					channel:Common::IPC::Channel::Enum::LocalPTYResize,

					args:&[
						ArgSpec::Struct {
							name:"terminal id or options",
							source:ArgSource::Enum::Positional(0),
							kind:ArgKind::Enum::Json,
							required:false,
						},
						ArgSpec::Struct {
							name:"columns",
							source:ArgSource::Enum::Positional(1),
							kind:ArgKind::Enum::Json,
							required:false,
						},
						ArgSpec::Struct {
							name:"rows",
							source:ArgSource::Enum::Positional(2),
							kind:ArgKind::Enum::Json,
							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYResize),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::LocalPTY::LocalPTYResize::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.resize"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Revive_Terminal_Processes,

					channel:Common::IPC::Channel::Enum::LocalPTYReviveTerminalProcesses,

					args:&[
						ArgSpec::Struct {
							name:"states",
							source:ArgSource::Enum::Positional(0),
							kind:ArgKind::Enum::Json,
							required:false,
						},
						ArgSpec::Struct {
							name:"dateTimeFormatLocale",
							source:ArgSource::Enum::Positional(1),
							kind:ArgKind::Enum::Json,
							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYReviveTerminalProcesses),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.reviveTerminalProcesses"),

					fallback:Fallback::Legacy,

					context:Context::Enum::RuntimeAndHandle,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Send_Signal,

					channel:Common::IPC::Channel::Enum::LocalPTYSendSignal,

					args:&[
						ArgSpec::Struct {
							name:"terminal_id",
							source:ArgSource::Enum::Positional(0),
							kind:ArgKind::Enum::Json,
							required:false,
						},
						ArgSpec::Struct {
							name:"signal",
							source:ArgSource::Enum::Positional(1),
							kind:ArgKind::Enum::Json,
							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYSendSignal),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Send_Signal::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.sendSignal"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Serialize_Terminal_State,

					channel:Common::IPC::Channel::Enum::LocalPTYSerializeTerminalState,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"array of ISerializedTerminalState",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYSerializeTerminalState),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::Session::SerializeTerminalState::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.serializeTerminalState"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Set_Active,

					channel:Common::IPC::Channel::Enum::LocalPTYSetActive,

					args:&[ArgSpec::Struct {
						name:"terminal_id",
						source:ArgSource::Enum::Positional(0),
						kind:ArgKind::Enum::Json,
						required:false,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYSetActive),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.setActive"),

					fallback:Fallback::Legacy,

					context:Context::Enum::RuntimeAndHandle,

					contract:Contract::Notification(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Set_Cwd,

					channel:Common::IPC::Channel::Enum::LocalPTYSetCwd,

					args:&[
						ArgSpec::Struct {
							name:"terminal_id",
							source:ArgSource::Enum::Positional(0),
							kind:ArgKind::Enum::Json,
							required:false,
						},
						ArgSpec::Struct {
							name:"cwd",
							source:ArgSource::Enum::Positional(1),
							kind:ArgKind::Enum::Json,
							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYSetCwd),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.setCwd"),

					fallback:Fallback::Legacy,

					context:Context::Enum::RuntimeAndHandle,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Set_Interacted,

					channel:Common::IPC::Channel::Enum::LocalPTYSetInteracted,

					args:&[ArgSpec::Struct {
						name:"payload",
						source:ArgSource::Enum::Positional(0),
						kind:ArgKind::Enum::Json,
						required:false,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYSetInteracted),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.setInteracted"),

					fallback:Fallback::Legacy,

					context:Context::Enum::RuntimeAndHandle,

					contract:Contract::Notification(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Set_Next_Command_ID,

					channel:Common::IPC::Channel::Enum::LocalPTYSetNextCommandID,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYSetNextCommandID),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Acknowledge::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.setNextCommandId"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Detached,

					contract:Contract::Notification(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Set_Parent_Window,

					channel:Common::IPC::Channel::Enum::LocalPTYSetParentWindow,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYSetParentWindow),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Acknowledge::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.setParentWindow"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Detached,

					contract:Contract::Notification(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Set_Shell_Integration_Active,

					channel:Common::IPC::Channel::Enum::LocalPTYSetShellIntegrationActive,

					args:&[ArgSpec::Struct {
						name:"terminal_id",
						source:ArgSource::Enum::Positional(0),
						kind:ArgKind::Enum::Json,
						required:false,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYSetShellIntegrationActive),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.setShellIntegrationActive"),

					fallback:Fallback::Legacy,

					context:Context::Enum::RuntimeAndHandle,

					contract:Contract::Notification(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Set_Terminal_Layout_Info,

					channel:Common::IPC::Channel::Enum::LocalPTYSetTerminalLayoutInfo,

					args:&[
						ArgSpec::Struct {
							name:"layout payload",
							source:ArgSource::Enum::Positional(0),
							kind:ArgKind::Enum::Json,
							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYSetTerminalLayoutInfo),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.setTerminalLayoutInfo"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Set_Unicode_Version,

					channel:Common::IPC::Channel::Enum::LocalPTYSetUnicodeVersion,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYSetUnicodeVersion),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Acknowledge::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.setUnicodeVersion"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Detached,

					contract:Contract::Notification(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Shell_Execution_End,

					channel:Common::IPC::Channel::Enum::LocalPTYShellExecutionEnd,

					args:&[ArgSpec::Struct {
						name:"payload",
						source:ArgSource::Enum::Positional(0),
						kind:ArgKind::Enum::Json,
						required:false,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYShellExecutionEnd),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.shellExecutionEnd"),

					fallback:Fallback::Legacy,

					context:Context::Enum::RuntimeAndHandle,

					contract:Contract::Notification(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Shell_Execution_Start,

					channel:Common::IPC::Channel::Enum::LocalPTYShellExecutionStart,

					args:&[ArgSpec::Struct {
						name:"payload",
						source:ArgSource::Enum::Positional(0),
						kind:ArgKind::Enum::Json,
						required:false,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYShellExecutionStart),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.shellExecutionStart"),

					fallback:Fallback::Legacy,

					context:Context::Enum::RuntimeAndHandle,

					contract:Contract::Notification(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Shutdown,

					channel:Common::IPC::Channel::Enum::LocalPTYShutdown,

					args:&[
						ArgSpec::Struct {
							name:"terminal_id",
							source:ArgSource::Enum::Positional(0),
							kind:ArgKind::Enum::Number,
							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYShutdown),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::Session::TerminalDispose::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.shutdown"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Shutdown_All,

					channel:Common::IPC::Channel::Enum::LocalPTYShutdownAll,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYShutdownAll),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Shutdown_All::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.shutdownAll"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Spawn,

					channel:Common::IPC::Channel::Enum::LocalPTYSpawn,

					args:&[
						ArgSpec::Struct {
							name:"options",
							source:ArgSource::Enum::Positional(0),
							kind:ArgKind::Enum::Json,
							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"provider terminal response JSON { id, name, pid }",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYSpawn),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::Session::TerminalCreate::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.spawn"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Start,

					channel:Common::IPC::Channel::Enum::LocalPTYStart,

					args:&[ArgSpec::Struct {
						name:"terminal_id",
						source:ArgSource::Enum::Positional(0),
						kind:ArgKind::Enum::Json,
						required:false,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYStart),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.start"),

					fallback:Fallback::Legacy,

					context:Context::Enum::RuntimeAndHandle,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Uninstall_All_Auto_Replies,

					channel:Common::IPC::Channel::Enum::LocalPTYUninstallAllAutoReplies,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYUninstallAllAutoReplies),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.uninstallAllAutoReplies"),

					fallback:Fallback::Legacy,

					context:Context::Enum::RuntimeAndHandle,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Update_Icon,

					channel:Common::IPC::Channel::Enum::LocalPTYUpdateIcon,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYUpdateIcon),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.updateIcon"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Detached,

					contract:Contract::Notification(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Update_Property,

					channel:Common::IPC::Channel::Enum::LocalPTYUpdateProperty,

					args:&[
						ArgSpec::Struct {
							name:"terminal_id",
							source:ArgSource::Enum::Positional(0),
							kind:ArgKind::Enum::Json,
							required:false,
						},
						ArgSpec::Struct {
							name:"property_id",
							source:ArgSource::Enum::Positional(1),
							kind:ArgKind::Enum::Json,
							required:false,
						},
						ArgSpec::Struct {
							name:"value",
							source:ArgSource::Enum::Positional(2),
							kind:ArgKind::Enum::Json,
							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYUpdateProperty),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.updateProperty"),

					fallback:Fallback::Legacy,

					context:Context::Enum::RuntimeAndHandle,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Update_Title,

					channel:Common::IPC::Channel::Enum::LocalPTYUpdateTitle,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYUpdateTitle),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.updateTitle"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Detached,

					contract:Contract::Notification(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Local_PTY_Write,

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

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::LocalPTYWrite),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::Session::TerminalSendText::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("localPty.write"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Notification_End_Progress,

					channel:Common::IPC::Channel::Enum::NotificationEndProgress,

					args:&[
						ArgSpec::Struct {
							name:"id",

							source:ArgSource::Enum::Positional(0),

							kind:ArgKind::Enum::String,

							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::NotificationEndProgress),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::UI::Notification::NotificationEndProgress::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("notification.endProgress"),

					fallback:Fallback::Legacy,

					context:Context::Enum::ApplicationHandle,

					contract:Contract::Notification(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Notification_Show,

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

							kind:ArgKind::Enum::Json,

							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"minted notification id string",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::NotificationShow),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::UI::Notification::NotificationShow::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("notification.show"),

					fallback:Fallback::Legacy,

					context:Context::Enum::ApplicationHandle,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Notification_Show_Progress,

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

					result:ResultKind::Enum::Json,

					result_layout:"minted progress id string",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::NotificationShowProgress),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::UI::Notification::NotificationShowProgress::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("notification.showProgress"),

					fallback:Fallback::Legacy,

					context:Context::Enum::ApplicationHandle,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Notification_Update_Progress,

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

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::NotificationUpdateProgress),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::UI::Notification::NotificationUpdateProgress::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("notification.updateProgress"),

					fallback:Fallback::Legacy,

					context:Context::Enum::ApplicationHandle,

					contract:Contract::Notification(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Output_Append_Line,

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

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::OutputAppendLine),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::Output::OutputAppendLine::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("output.appendLine"),

					fallback:Fallback::Legacy,

					context:Context::Enum::ApplicationHandle,

					contract:Contract::Notification(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Output_Clear,

					channel:Common::IPC::Channel::Enum::OutputClear,

					args:&[
						ArgSpec::Struct {
							name:"channel",

							source:ArgSource::Enum::Positional(0),

							kind:ArgKind::Enum::String,

							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::OutputClear),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::Output::OutputClear::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("output.clear"),

					fallback:Fallback::Legacy,

					context:Context::Enum::ApplicationHandle,

					contract:Contract::Notification(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Output_Create,

					channel:Common::IPC::Channel::Enum::OutputCreate,

					args:&[
						ArgSpec::Struct {
							name:"channel",

							source:ArgSource::Enum::Positional(0),

							kind:ArgKind::Enum::String,

							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"{ channelName: string }",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::OutputCreate),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::Output::OutputCreate::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("output.create"),

					fallback:Fallback::Legacy,

					context:Context::Enum::ApplicationHandle,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Output_Dispose,

					channel:Common::IPC::Channel::Enum::OutputDispose,

					args:&[
						ArgSpec::Struct {
							name:"channel",

							source:ArgSource::Enum::Positional(0),

							kind:ArgKind::Enum::String,

							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::OutputDispose),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::Output::OutputDispose::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("output.dispose"),

					fallback:Fallback::Legacy,

					context:Context::Enum::ApplicationHandle,

					contract:Contract::Notification(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Output_Replace,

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

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::OutputReplace),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::Output::OutputReplace::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("output.replace"),

					fallback:Fallback::Legacy,

					context:Context::Enum::ApplicationHandle,

					contract:Contract::Notification(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Output_Show,

					channel:Common::IPC::Channel::Enum::OutputShow,

					args:&[
						ArgSpec::Struct {
							name:"channel",

							source:ArgSource::Enum::Positional(0),

							kind:ArgKind::Enum::String,

							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::OutputShow),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::Output::OutputShow::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("output.show"),

					fallback:Fallback::Legacy,

					context:Context::Enum::ApplicationHandle,

					contract:Contract::Notification(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Process_Get_Arch,

					channel:Common::IPC::Channel::Enum::ProcessGetArch,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"string: \"x64\" | \"arm64\" | \"ia32\"",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::ProcessGetArch),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("process.getArch"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Detached,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Process_Get_CPU_Info,

					channel:Common::IPC::Channel::Enum::ProcessGetCPUInfo,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"single-entry os.cpus() array [{ model, speed, times: { user, nice, sys, idle, irq } }]",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::ProcessGetCPUInfo),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("process.getCpuInfo"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Detached,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Process_Get_Exec_Path,

					channel:Common::IPC::Channel::Enum::ProcessGetExecPath,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"string (current executable path, empty when unavailable)",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::ProcessGetExecPath),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("process.getExecPath"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Detached,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Process_Get_Memory_Info,

					channel:Common::IPC::Channel::Enum::ProcessGetMemoryInfo,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"{ workingSetSize, peakWorkingSetSize, privateBytes, sharedBytes } in kilobytes",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::ProcessGetMemoryInfo),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("process.getMemoryInfo"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Detached,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Process_Get_Pid,

					channel:Common::IPC::Channel::Enum::ProcessGetPid,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"number (current process id)",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::ProcessGetPid),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("process.getPid"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Detached,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Process_Get_Platform,

					channel:Common::IPC::Channel::Enum::ProcessGetPlatform,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"string: \"win32\" | \"darwin\" | \"linux\"",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::ProcessGetPlatform),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("process.getPlatform"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Detached,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Progress_Begin,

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

					result:ResultKind::Enum::Json,

					result_layout:"minted progress id string",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::ProgressBegin),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::UI::Progress::ProgressBegin::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("progress.begin"),

					fallback:Fallback::Legacy,

					context:Context::Enum::ApplicationHandle,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Progress_End,

					channel:Common::IPC::Channel::Enum::ProgressEnd,

					args:&[
						ArgSpec::Struct {
							name:"id",

							source:ArgSource::Enum::Positional(0),

							kind:ArgKind::Enum::String,

							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::ProgressEnd),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::UI::Progress::ProgressEnd::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("progress.end"),

					fallback:Fallback::Legacy,

					context:Context::Enum::ApplicationHandle,

					contract:Contract::Notification(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Scm_Get_Source_Controls,

					channel:Common::IPC::Channel::Enum::SCMGetSourceControls,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"JSON array of registered SCM providers",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::SCMGetSourceControls),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("scm.getSourceControls"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Scm_Set_Active_Provider,

					channel:Common::IPC::Channel::Enum::SCMSetActiveProvider,

					args:&[
						ArgSpec::Struct {
							name:"handle",

							source:ArgSource::Enum::Positional(0),

							kind:ArgKind::Enum::Number,

							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::SCMSetActiveProvider),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("scm.setActiveProvider"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Search_Cancel,

					channel:Common::IPC::Channel::Enum::SearchCancel,

					args:&[ArgSpec::Struct {
						name:"search id",

						source:ArgSource::Enum::Positional(0),

						kind:ArgKind::Enum::Json,

						required:false,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::SearchCancel),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::Search::SearchRouter::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("search.cancel"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Search_Clear_Cache,

					channel:Common::IPC::Channel::Enum::SearchClearCache,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::SearchClearCache),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::Search::SearchRouter::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("search.clearCache"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Detached,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Search_File_Search,

					channel:Common::IPC::Channel::Enum::SearchFileSearch,

					args:&[ArgSpec::Struct {
						name:"include pattern",

						source:ArgSource::Enum::Positional(0),

						kind:ArgKind::Enum::Json,

						required:true,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"string[] of matching URIs",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::SearchFileSearch),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::Search::FindFiles::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("search.fileSearch"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Search_Find_Files,

					channel:Common::IPC::Channel::Enum::SearchFindFiles,

					args:&[ArgSpec::Struct {
						name:"include pattern",

						source:ArgSource::Enum::Positional(0),

						kind:ArgKind::Enum::Json,

						required:true,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"string[] of matching URIs",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::SearchFindFiles),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::Search::FindFiles::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("search.findFiles"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Search_Find_In_Files,

					channel:Common::IPC::Channel::Enum::SearchFindInFiles,

					args:&[ArgSpec::Struct {
						name:"query or pattern",

						source:ArgSource::Enum::Positional(0),

						kind:ArgKind::Enum::Json,

						required:true,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"search result JSON (provider shape), or [] when cancelled",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::SearchFindInFiles),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::Search::FindInFiles::Fn::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("search.findInFiles"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Search_On_Did_Change_Result,

					channel:Common::IPC::Channel::Enum::SearchOnDidChangeResult,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::SearchOnDidChangeResult),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::Search::SearchRouter::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("search.onDidChangeResult"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Detached,

					contract:Contract::Event(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Search_Search_File,

					channel:Common::IPC::Channel::Enum::SearchSearchFile,

					args:&[ArgSpec::Struct {
						name:"include pattern",

						source:ArgSource::Enum::Positional(0),

						kind:ArgKind::Enum::Json,

						required:true,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"string[] of matching URIs",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::SearchSearchFile),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::Search::FindFiles::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("search.searchFile"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Search_Search_Text,

					channel:Common::IPC::Channel::Enum::SearchSearchText,

					args:&[ArgSpec::Struct {
						name:"query or pattern",

						source:ArgSource::Enum::Positional(0),

						kind:ArgKind::Enum::Json,

						required:true,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"search result JSON (provider shape), or [] when cancelled",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::SearchSearchText),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::Search::FindInFiles::Fn::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("search.searchText"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Search_Text_Search,

					channel:Common::IPC::Channel::Enum::SearchTextSearch,

					args:&[ArgSpec::Struct {
						name:"query or pattern",

						source:ArgSource::Enum::Positional(0),

						kind:ArgKind::Enum::Json,

						required:true,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"search result JSON (provider shape), or [] when cancelled",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::SearchTextSearch),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::Search::FindInFiles::Fn::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("search.textSearch"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Storage_Close,

					channel:Common::IPC::Channel::Enum::StorageClose,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::StorageClose),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::Storage::Router::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("storage.close"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Detached,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Storage_Delete,

					channel:Common::IPC::Channel::Enum::StorageDelete,

					args:&[ArgSpec::Struct {
						name:"storage key",

						source:ArgSource::Enum::Positional(0),

						kind:ArgKind::Enum::String,

						required:true,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::StorageDelete),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::Storage::StorageDelete::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("storage.delete"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Storage_Get,

					channel:Common::IPC::Channel::Enum::StorageGet,

					args:&[ArgSpec::Struct {
						name:"storage key",

						source:ArgSource::Enum::Positional(0),

						kind:ArgKind::Enum::String,

						required:true,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"JSON value or null when the key is missing",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::StorageGet),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::Storage::StorageGet::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("storage.get"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Storage_Get_Items,

					channel:Common::IPC::Channel::Enum::StorageGetItems,

					args:&[ArgSpec::Struct {
						name:"request",

						source:ArgSource::Enum::Positional(0),

						kind:ArgKind::Enum::Json,

						required:false,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"array of [key, value] tuples",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::StorageGetItems),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::Storage::StorageGetItems::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("storage.getItems"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Storage_Is_Used,

					channel:Common::IPC::Channel::Enum::StorageIsUsed,

					args:&[ArgSpec::Struct {
						name:"request",

						source:ArgSource::Enum::Positional(0),

						kind:ArgKind::Enum::Json,

						required:false,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"boolean",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::StorageIsUsed),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::Storage::StorageIsUsed::Fn::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("storage.isUsed"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Storage_Keys,

					channel:Common::IPC::Channel::Enum::StorageKeys,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"string[] of global storage keys",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::StorageKeys),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::Storage::StorageKeys::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("storage.keys"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Storage_Log_Storage,

					channel:Common::IPC::Channel::Enum::StorageLogStorage,

					args:&[ArgSpec::Struct {
						name:"payload",

						source:ArgSource::Enum::Positional(0),

						kind:ArgKind::Enum::Json,

						required:false,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::StorageLogStorage),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::Storage::Router::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("storage.logStorage"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Detached,

					contract:Contract::Notification(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Storage_On_Did_Change_Items,

					channel:Common::IPC::Channel::Enum::StorageOnDidChangeItems,

					args:&[ArgSpec::Struct {
						name:"payload",

						source:ArgSource::Enum::Positional(0),

						kind:ArgKind::Enum::Json,

						required:false,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::StorageOnDidChangeItems),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::Storage::Router::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("storage.onDidChangeItems"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Detached,

					contract:Contract::Event(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Storage_Optimize,

					channel:Common::IPC::Channel::Enum::StorageOptimize,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::StorageOptimize),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::Storage::Router::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("storage.optimize"),

					fallback:Fallback::Legacy,

					context:Context::Enum::RuntimeAndHandle,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Storage_Set,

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

							kind:ArgKind::Enum::Json,

							required:true,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::StorageSet),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::Storage::StorageSet::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("storage.set"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Storage_Update_Items,

					channel:Common::IPC::Channel::Enum::StorageUpdateItems,

					args:&[ArgSpec::Struct {
						name:"request",

						source:ArgSource::Enum::Positional(0),

						kind:ArgKind::Enum::Json,

						required:false,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::StorageUpdateItems),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::Storage::StorageUpdateItems::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("storage.updateItems"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Tasks_Execute_Task,

					channel:Common::IPC::Channel::Enum::TasksExecuteTask,

					args:&[ArgSpec::Struct {
						name:"task",

						source:ArgSource::Enum::Positional(0),

						kind:ArgKind::Enum::Json,

						required:false,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"task execution JSON (local spawn result or provider response)",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::TasksExecuteTask),

					cancel:CancelPolicy::Enum::None,

					target:"Track::Effect::CreateEffectForRequest::Task::RouteCommand::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("tasks.executeTask"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Tasks_Get_Task_Execution,

					channel:Common::IPC::Channel::Enum::TasksGetTaskExecution,

					args:&[ArgSpec::Struct {
						name:"request",

						source:ArgSource::Enum::Positional(0),

						kind:ArgKind::Enum::Json,

						required:false,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"stored task execution JSON, or null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::TasksGetTaskExecution),

					cancel:CancelPolicy::Enum::None,

					target:"Track::Effect::CreateEffectForRequest::Task::RouteCommand::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("tasks.getTaskExecution"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Tasks_Get_Tasks,

					channel:Common::IPC::Channel::Enum::TasksGetTasks,

					args:&[ArgSpec::Struct {
						name:"filter",

						source:ArgSource::Enum::Positional(0),

						kind:ArgKind::Enum::Json,

						required:false,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"task[] from the registered task providers (stable `_id` per task)",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::TasksGetTasks),

					cancel:CancelPolicy::Enum::None,

					target:"Track::Effect::CreateEffectForRequest::Task::RouteCommand::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("tasks.getTasks"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Terminal_Create,

					channel:Common::IPC::Channel::Enum::TerminalCreate,

					args:&[
						ArgSpec::Struct {
							name:"options",
							source:ArgSource::Enum::Positional(0),
							kind:ArgKind::Enum::Json,
							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"provider terminal response JSON",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::TerminalCreate),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::Session::TerminalCreate::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("terminal.create"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Terminal_Dispose,

					channel:Common::IPC::Channel::Enum::TerminalDispose,

					args:&[
						ArgSpec::Struct {
							name:"terminal_id",
							source:ArgSource::Enum::Positional(0),
							kind:ArgKind::Enum::Number,
							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::TerminalDispose),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::Session::TerminalDispose::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("terminal.dispose"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Terminal_Hide,

					channel:Common::IPC::Channel::Enum::TerminalHide,

					args:&[
						ArgSpec::Struct {
							name:"terminal_id",
							source:ArgSource::Enum::Positional(0),
							kind:ArgKind::Enum::Number,
							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::TerminalHide),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::Session::TerminalHide::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("terminal.hide"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Terminal_Send_Text,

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

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::TerminalSendText),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::Session::TerminalSendText::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("terminal.sendText"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Terminal_Show,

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

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::TerminalShow),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Native::Terminal::Session::TerminalShow::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("terminal.show"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Themes_Get_Active,

					channel:Common::IPC::Channel::Enum::ThemesGetActive,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"{ id, kind, label, semanticHighlighting, type }",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::ThemesGetActive),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::UI::Themes::ThemesGetActive::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("themes.getActive"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Themes_List,

					channel:Common::IPC::Channel::Enum::ThemesList,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"array of built-in theme entries [{ id, label, kind }]",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::ThemesList),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::UI::Themes::ThemesList::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("themes.list"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Themes_Set,

					channel:Common::IPC::Channel::Enum::ThemesSet,

					args:&[ArgSpec::Struct {
						name:"themeId",

						source:ArgSource::Enum::Positional(0),

						kind:ArgKind::Enum::String,

						required:true,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::ThemesSet),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::UI::Themes::ThemesSet::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("themes.set"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Window_Get_Active_Window_Count,

					channel:Common::IPC::Channel::Enum::WindowGetActiveWindowCount,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"number (always 1)",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::WindowGetActiveWindowCount),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("window.getActiveWindowCount"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Detached,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Window_Set_Title,

					channel:Common::IPC::Channel::Enum::WindowSetTitle,

					args:&[
						ArgSpec::Struct {
							name:"title",

							source:ArgSource::Enum::Positional(0),

							kind:ArgKind::Enum::String,

							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::WindowSetTitle),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("window.setTitle"),

					fallback:Fallback::Legacy,

					context:Context::Enum::ApplicationHandle,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Workbench_Get_Configuration,

					channel:Common::IPC::Channel::Enum::WorkbenchGetConfiguration,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"merged workbench configuration JSON",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::WorkbenchGetConfiguration),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::Configuration::Workbench::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("workbench.getConfiguration"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Working_Copy_Get_All_Dirty,

					channel:Common::IPC::Channel::Enum::WorkingCopyGetAllDirty,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"string[] of dirty working-copy URIs",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::WorkingCopyGetAllDirty),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::UI::WorkingCopy::WorkingCopyGetAllDirty::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("workingCopy.getAllDirty"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Working_Copy_Get_Dirty_Count,

					channel:Common::IPC::Channel::Enum::WorkingCopyGetDirtyCount,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"number of dirty working copies",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::WorkingCopyGetDirtyCount),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::UI::WorkingCopy::WorkingCopyGetDirtyCount::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("workingCopy.getDirtyCount"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Working_Copy_Is_Dirty,

					channel:Common::IPC::Channel::Enum::WorkingCopyIsDirty,

					args:&[
						ArgSpec::Struct {
							name:"uri",

							source:ArgSource::Enum::Positional(0),

							kind:ArgKind::Enum::String,

							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"boolean (true when the URI is marked dirty)",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::WorkingCopyIsDirty),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::UI::WorkingCopy::WorkingCopyIsDirty::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("workingCopy.isDirty"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Working_Copy_Set_Dirty,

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

							kind:ArgKind::Enum::Json,

							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::WorkingCopySetDirty),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::UI::WorkingCopy::WorkingCopySetDirty::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("workingCopy.setDirty"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Workspaces_Add_Folder,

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

							kind:ArgKind::Enum::Json,

							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::WorkSpacesAddFolder),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::UI::Workspaces::WorkSpacesAddFolder::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("workspaces.addFolder"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Workspaces_Add_Recently_Opened,

					channel:Common::IPC::Channel::Enum::WorkSpacesAddRecentlyOpened,

					args:&[ArgSpec::Struct {
						name:"entries",
						source:ArgSource::Enum::Positional(0),
						kind:ArgKind::Enum::Json,
						required:false,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::WorkSpacesAddRecentlyOpened),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::Workspaces::WorkSpacesRouter::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("workspaces.addRecentlyOpened"),

					fallback:Fallback::Legacy,

					context:Context::Enum::RuntimeAndHandle,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Workspaces_Add_Work_Space_Folders,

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

							kind:ArgKind::Enum::Json,

							required:false,
						},
					],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::WorkSpacesAddWorkSpaceFolders),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::UI::Workspaces::WorkSpacesAddFolder::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("workspaces.addWorkSpaceFolders"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Workspaces_Clear_Recently_Opened,

					channel:Common::IPC::Channel::Enum::WorkSpacesClearRecentlyOpened,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::WorkSpacesClearRecentlyOpened),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::Workspaces::WorkSpacesRouter::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("workspaces.clearRecentlyOpened"),

					fallback:Fallback::Legacy,

					context:Context::Enum::RuntimeAndHandle,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Workspaces_Create_Untitled_Workspace,

					channel:Common::IPC::Channel::Enum::WorkSpacesCreateUntitledWorkSpace,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"{ configPath, id }",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::WorkSpacesCreateUntitledWorkSpace),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::Workspaces::WorkSpacesRouter::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("workspaces.createUntitledWorkspace"),

					fallback:Fallback::Legacy,

					context:Context::Enum::RuntimeAndHandle,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Workspaces_Delete_Untitled_Workspace,

					channel:Common::IPC::Channel::Enum::WorkSpacesDeleteUntitledWorkSpace,

					args:&[ArgSpec::Struct {
						name:"target",
						source:ArgSource::Enum::Positional(0),
						kind:ArgKind::Enum::Json,
						required:false,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::WorkSpacesDeleteUntitledWorkSpace),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::Workspaces::WorkSpacesRouter::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("workspaces.deleteUntitledWorkspace"),

					fallback:Fallback::Legacy,

					context:Context::Enum::RuntimeAndHandle,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Workspaces_Enter_Workspace,

					channel:Common::IPC::Channel::Enum::WorkSpacesEnterWorkSpace,

					args:&[ArgSpec::Struct {
						name:"target",
						source:ArgSource::Enum::Positional(0),
						kind:ArgKind::Enum::Json,
						required:false,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::WorkSpacesEnterWorkSpace),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::Workspaces::WorkSpacesRouter::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("workspaces.enterWorkspace"),

					fallback:Fallback::Legacy,

					context:Context::Enum::RuntimeAndHandle,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Workspaces_Get_Dirty_Workspaces,

					channel:Common::IPC::Channel::Enum::WorkSpacesGetDirtyWorkSpaces,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"string[] of dirty working-copy URIs",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::WorkSpacesGetDirtyWorkSpaces),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::Workspaces::WorkSpacesRouter::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("workspaces.getDirtyWorkspaces"),

					fallback:Fallback::Legacy,

					context:Context::Enum::RuntimeAndHandle,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Workspaces_Get_Folders,

					channel:Common::IPC::Channel::Enum::WorkSpacesGetFolders,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"[ { index, name, uri }, ... ]",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::WorkSpacesGetFolders),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::UI::Workspaces::WorkSpacesGetFolders::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("workspaces.getFolders"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Workspaces_Get_Name,

					channel:Common::IPC::Channel::Enum::WorkSpacesGetName,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"string or null when there is no folder",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::WorkSpacesGetName),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::UI::Workspaces::WorkSpacesGetName::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("workspaces.getName"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Workspaces_Get_Recently_Opened,

					channel:Common::IPC::Channel::Enum::WorkSpacesGetRecentlyOpened,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"{ \"files\": array, \"workspaces\": array }",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::WorkSpacesGetRecentlyOpened),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Shared::Utilities::Path::RecentlyOpened::Read::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("workspaces.getRecentlyOpened"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Detached,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Workspaces_Get_Work_Space_Name,

					channel:Common::IPC::Channel::Enum::WorkspacesGetWorkSpaceName,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"string label of the first workspace folder (empty string when none)",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::WorkspacesGetWorkSpaceName),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Workspace::Navigation::Label::LabelGetWorkSpace::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("workspaces.getWorkSpaceName"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Workspaces_Get_Workspace,

					channel:Common::IPC::Channel::Enum::WorkSpacesGetWorkSpace,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"[ { index, name, uri }, ... ]",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::WorkSpacesGetWorkSpace),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::UI::Workspaces::WorkSpacesGetFolders::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("workspaces.getWorkspace"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Workspaces_Get_Workspace_Folders,

					channel:Common::IPC::Channel::Enum::WorkSpacesGetWorkSpaceFolders,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"[ { index, name, uri }, ... ]",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::WorkSpacesGetWorkSpaceFolders),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::UI::Workspaces::WorkSpacesGetFolders::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("workspaces.getWorkspaceFolders"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Workspaces_Get_Workspace_Identifier,

					channel:Common::IPC::Channel::Enum::WorkSpacesGetWorkSpaceIdentifier,

					args:&[],

					result:ResultKind::Enum::Json,

					result_layout:"{ id, configPath, uri } or null when there is no folder",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::WorkSpacesGetWorkSpaceIdentifier),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::Workspaces::WorkSpacesRouter::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("workspaces.getWorkspaceIdentifier"),

					fallback:Fallback::Legacy,

					context:Context::Enum::RuntimeAndHandle,

					contract:Contract::ReadOnlyRequest(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Workspaces_Remove_Folder,

					channel:Common::IPC::Channel::Enum::WorkSpacesRemoveFolder,

					args:&[ArgSpec::Struct {
						name:"folder uri",

						source:ArgSource::Enum::Positional(0),

						kind:ArgKind::Enum::String,

						required:true,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::WorkSpacesRemoveFolder),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::UI::Workspaces::WorkSpacesRemoveFolder::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("workspaces.removeFolder"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Workspaces_Remove_Recently_Opened,

					channel:Common::IPC::Channel::Enum::WorkSpacesRemoveRecentlyOpened,

					args:&[ArgSpec::Struct {
						name:"uri",
						source:ArgSource::Enum::Positional(0),
						kind:ArgKind::Enum::Json,
						required:false,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::WorkSpacesRemoveRecentlyOpened),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::Workspaces::WorkSpacesRouter::route",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("workspaces.removeRecentlyOpened"),

					fallback:Fallback::Legacy,

					context:Context::Enum::RuntimeAndHandle,

					contract:Contract::Request(),
				},
				CommandDescriptor::Struct {
					wire:Store::Foundation::Vocabulary::IPC::Workspaces_Remove_Work_Space_Folders,

					channel:Common::IPC::Channel::Enum::WorkSpacesRemoveWorkSpaceFolders,

					args:&[ArgSpec::Struct {
						name:"folder uri",

						source:ArgSource::Enum::Positional(0),

						kind:ArgKind::Enum::String,

						required:true,
					}],

					result:ResultKind::Enum::Json,

					result_layout:"null",

					lane:Lane::Enum::From_Priority(Common::IPC::Channel::Enum::WorkSpacesRemoveWorkSpaceFolders),

					cancel:CancelPolicy::Enum::None,

					target:"IPC::WindServiceHandlers::Editor::UI::Workspaces::WorkSpacesRemoveFolder::Fn",

					feature_gate:Some("ReactorDomainCommands"),

					capability:Capability::new("workspaces.removeWorkSpaceFolders"),

					fallback:Fallback::Legacy,

					context:Context::Enum::Runtime,

					contract:Contract::Request(),
				},
];

/// Whether `Left` is byte-wise less than `Right`, the same order as
/// `str::cmp` for UTF-8 text.
const fn Bytes_Less(Left:&str, Right:&str) -> bool {
	let Left = Left.as_bytes();

	let Right = Right.as_bytes();

	let Shared = match Left.len() < Right.len() {
		true => Left.len(),

		false => Right.len(),
	};

	let mut Index = 0;

	while Index < Shared {
		if Left[Index] != Right[Index] {
			return Left[Index] < Right[Index];
		}

		Index += 1;
	}

	Left.len() < Right.len()
}

/// Whether `Left` and `Right` are byte-identical.
const fn Bytes_Equal(Left:&str, Right:&str) -> bool {
	let Left = Left.as_bytes();

	let Right = Right.as_bytes();

	if Left.len() != Right.len() {
		return false;
	}

	let mut Index = 0;

	while Index < Left.len() {
		if Left[Index] != Right[Index] {
			return false;
		}

		Index += 1;
	}

	true
}

/// Whether both lanes are the same variant.
const fn Same_Lane(Left:Lane::Enum, Right:Lane::Enum) -> bool {
	matches!(
		(Left, Right),
		(Lane::Enum::High, Lane::Enum::High)
			| (Lane::Enum::Normal, Lane::Enum::Normal)
			| (Lane::Enum::Low, Lane::Enum::Low)
	)
}

/// Compile-time invariants of the static descriptor table.
///
/// - `wire` equals the `Common::IPC::Channel` wire of the row's `channel`
///   variant, so a descriptor cannot name a different wire than the channel it
///   is derived from.
/// - `lane` equals `Lane::From_Priority(channel.Priority())`, so a row cannot
///   hard-code a lane that drifts from the Echo scheduler priority.
/// - Rows are in strict ascending `wire` order, so `Find::Fn`'s binary search
///   is sound (strict order also rules out duplicate wires).
const fn Valid(Descriptors:&[CommandDescriptor::Struct]) -> bool {
	let mut Index = 0;

	while Index < Descriptors.len() {
		let Row = &Descriptors[Index];

		if !Bytes_Equal(Row.wire, Row.channel.AsStr()) {
			return false;
		}

		if !Same_Lane(
			Row.lane,
			Lane::Enum::From_Priority(Row.channel.Priority()),
		) {
			return false;
		}

		if Index > 0 && !Bytes_Less(Descriptors[Index - 1].wire, Row.wire) {
			return false;
		}

		Index += 1;
	}

	true
}

/// The table invariants are checked by const evaluation: a mis-sorted row, a
/// wire/channel mismatch or a hard-coded lane is a compile error, not a test
/// failure.
const _:() = assert!(Valid(ROWS));

/// The static descriptor slice returned by `Fn()`.
pub static DESCRIPTORS:&[CommandDescriptor::Struct] = ROWS;

/// The descriptor table, sorted by wire.
pub fn Fn() -> &'static [CommandDescriptor::Struct] { DESCRIPTORS }

use Reactor::{
	Capability::{Capability, Fallback},
	Routing::Contract,
};

use super::{
	ArgKind,
	ArgSource,
	ArgSpec,
	CancelPolicy,
	CommandDescriptor,
	Context,
	Lane,
	ResultKind,
};
