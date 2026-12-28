//! # CreateEffectForRequest::MainThread::Families::MainThreadServices: stateful service families
//!
//! ## Contract
//!
//! - `Matches::Fn(&str) -> bool`: true for the MainThread service methods:
//!   power state and power-save blockers, tunnels and port candidates, MCP
//!   collections/servers/messages/state/logs/tokens, speech providers and
//!   events, timeline providers and change events, localization bundles,
//!   loggers/log entries, managed sockets, comment controllers/threads/views,
//!   link-presentation providers/watchers, automation providers/runs/state,
//!   browser tabs/CDP/network connections, extension locks and activation
//!   events, performance marks, URI openers, share providers, remote agent
//!   hosts, profile-content handlers, resource-label formatters, code-mapper
//!   providers, custom-editor/document events, `getExtension` and
//!   `computeDocumentDiff`.
//! - `CreateEffect::Fn<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for each claimed method, or returns `None`
//!   when the method is not in the set.
//! - `MUST` keep real state in `ApplicationState.Feature.MainThread.Services`.
//! - Power change events are pushed to the extension host: a background monitor
//!   (`StartPowerMonitor::Fn`/`Support::Power::EnsurePowerMonitor::Fn`) polls
//!   the OS every 5 s and sends
//!   `ExtHostPower$onDidChangeOnBatteryPower(isOnBattery)`,
//!   `ExtHostPower$onDidChangeThermalState(state)`,
//!   `ExtHostPower$onDidLockScreen()` and `ExtHostPower$onDidUnlockScreen()`
//!   when the snapshot changes, plus `ExtHostPower$onDidSuspend()` and
//!   `ExtHostPower$onDidResume()` from the Windows suspend/resume notification
//!   callback or, where no OS registration exists, when the wall clock jumps
//!   more than 45 s without the monotonic clock advancing (the host slept). The
//!   monitor is started by the `RunEvent::Ready` startup hook and is
//!   idempotent; the `isOnBatteryPower` and `getCurrentThermalState` probes
//!   publish the same snapshot before answering, so an on-demand probe also
//!   fires a pending change and starts the monitor if the startup hook did not
//!   run. `Entry::Run` calls `NotifyWillShutdown::Fn` before graceful shutdown,
//!   which sends `ExtHostPower$onWillShutdown()`;
//!   `Support::Power::NotifySpeedLimit::Fn(limit)` is the exposed
//!   `ExtHostPower$onDidChangeSpeedLimit(limit)` sender.
//! - Custom-editor relays (`onDidEdit`, `onContentChange`,
//!   `onDidChangeCustomEditorOutline`, `onDidChangeCustomTextEditorSelection`)
//!   append to `DocumentEvents` and drive the full document state in
//!   `Environment::CustomEditorProvider` (dirty/edit/outline/selection state,
//!   mirrored into `ApplicationState.Feature.Markers.ActiveCustomDocuments`),
//!   which emits the Sky document/UI updates.
//! - `onVirtualDocumentChange(<uri>, <content>)` MUST update the matching
//!   `OpenDocuments` entry (next version, full content, clean), emit
//!   `sky://editor/apply-text-edits` for the workbench, and send
//!   `$acceptModelChanged` (full-content replacement) to the sidecar that owns
//!   the text-document-content provider; unknown URIs and non-string content
//!   are logged and ignored.
//! - `MUST` answer awaited calls with typed values: `startPowerSaveBlocker`
//!   returns a numeric id, `stopPowerSaveBlocker`/`closeTab`-style booleans
//!   return real results, `getTunnels` returns stored tunnels, `getExtension`
//!   reads the extension registry through `ExtensionManagement::Trait` and maps
//!   it to the camelCase extension-description DTO extHost expects
//!   (`identifier`, `extensionLocation`, `engines`, ...),
//!   `fetchBuiltInBundleUri`/`fetchBundleContents` resolve the NLS bundle on
//!   disk, `openBrowserTab` returns a tab DTO with an id, and
//!   `computeDocumentDiff` computes a line-level diff from the open documents
//!   and answers the `IDocumentDiffResultDTO` shape (`identical`, `quitEarly`,
//!   `changes`, `moves`): one change per hunk between matched lines with
//!   per-line character inner changes, or a single coarse prefix/suffix change
//!   with `quitEarly: true` when the bounded LCS table or the
//!   `maxComputationTimeMs` deadline (0 = unbounded) is exceeded.
//! - Tunnel and browser state fan out to the ext host:
//!   `openTunnel`/`closeTunnel` send `ExtHostTunnelService$onDidTunnelsChange`,
//!   `closeTunnel` also sends `ExtHostTunnelService$closeTunnel(remote,
//!   silent)` to dispose the extension-side tunnel, and
//!   `setTunnelProvider`/`setRemoteTunnelService` send
//!   `ExtHostTunnelService$registerCandidateFinder(true)`. `openBrowserTab`
//!   sends `ExtHostBrowsers$onDidOpenBrowserTab(dto)` and
//!   `$onDidChangeActiveBrowserTab(id)`, `closeBrowserTab` sends
//!   `$onDidCloseBrowserTab(id)`, and `closeCDPSession` sends
//!   `$onCDPSessionClosed(sessionId)`. Failed Vine sends are logged and never
//!   fail the main-thread call.
//! - `MUST` fan logging out: `logExtensionHostMessage`, `publicLog`,
//!   `publicLog2`, `onUnexpectedError` and `log` append to the in-memory log
//!   entries and write through `dev_log!`; `publicLog`/`publicLog2` also emit
//!   one gated OTLP telemetry event (`telemetry:publicLog`) through the
//!   Mountain diagnostics pipe.
//! - `upsertMcpCollection` and `deleteMcpCollection` keep the MCP definition
//!   state in `MCPServers`/`MCPCollections` and send the stored
//!   definition-shaped servers (`launch` present) to Cocoon as
//!   `$onDidChangeMcpServerDefinitions` (`{ servers }`) so the extension host's
//!   `lm.mcpServerDefinitions` and its change event reflect the registry.
//! - Every comment mutation (`registerCommentController`,
//!   `unregisterCommentController`, `createCommentThread`,
//!   `updateCommentThread`, `deleteCommentThread`,
//!   `hideCommentThread`/`revealCommentThread`,
//!   `updateCommentControllerFeatures`, `updateCommentingRanges`,
//!   `createCommentThreadsView`, `disposeCommentThreadsView` and
//!   `runCommentThreadAction`) emits `sky://comments/threads-changed` with `{
//!   action, controllerHandle, threadHandle, thread? }` so Sky can mirror
//!   comment state. `updateCommentingRanges` forwards the ext host's
//!   `commentingRangeProvider.resourceHints` (`{ schemes }`) as `thread` when
//!   present so Sky can pass it to `ICommentService.updateCommentingRanges` and
//!   prefetch ranges for those schemes.
//! - Comment reverse callbacks (`$provideCommentingRanges`,
//!   `$createCommentThreadTemplate`, `$updateCommentThreadTemplate`,
//!   `$deleteCommentThread`, `$setActiveComment`, `$toggleReaction`) are sent
//!   by `Environment::CommentsProvider::Send*::Fn` or directly by Sky's
//!   `Bridge/InstallComments.ts` command events. The `createCommentThread` arm
//!   invokes `SendCreateCommentThreadTemplate` for a template thread,
//!   `updateCommentThread` invokes `SendUpdateCommentThreadTemplate` when a
//!   template thread's `range` changes and `SendUpdateCommentThread` for every
//!   non-empty `CommentThreadChanges` object, `deleteCommentThread` invokes
//!   `SendDeleteCommentThread`, and `revealCommentThread` invokes
//!   `SendSetActiveComment`; `$provideCommentingRanges` and `$toggleReaction`
//!   remain Sky/workbench-command driven (no MainThreadServices arm maps to
//!   them). `revealCommentThread`/`hideCommentThread` are handled here as
//!   `MainThreadComments` methods.
//! - Link presentation: `registerLinkPresentationProvider` records the
//!   provider, `unregisterLinkPresentationProvider` disposes every watcher
//!   backed by it and sends
//!   `ExtHostDataChannels$disposeLinkPresentationWatcher`,
//!   `createLinkPresentationWatcher` asks the ext host for the provider's
//!   initial presentation through
//!   `ExtHostDataChannels$createLinkPresentationWatcher` and delivers it with
//!   `ExtHostDataChannels$acceptLinkPresentation` (the same numeric handle is
//!   used for the consumer and provided watcher),
//!   `disposeLinkPresentationWatcher` removes the watcher and sends
//!   `$disposeLinkPresentationWatcher`, and
//!   `acceptLinkPresentationProviderData` stores the provider data and
//!   re-delivers it with `$acceptLinkPresentation`. When no extension provider
//!   matches the requested id, an error presentation is delivered instead.
//! - Profile content and LF helpers:
//!   `Support::ProfileContent::SendReadProfile::Fn`/`SendSaveProfile::Fn` send
//!   `ExtHostProfileContentHandlers$readProfile`/`$saveProfile` and store the
//!   reply in `ProfileContent` (no caller yet; see Limits);
//!   `SendSupportsAutomaticNewSymbolNamesTriggerKind::Fn` sends
//!   `ExtHostLanguageFeatures$supportsAutomaticNewSymbolNamesTriggerKind`;
//!   `SendSetWordDefinitions::Fn` and
//!   `SendInlineCompletionsUnificationState::Fn` send the matching
//!   `ExtHostLanguageFeatures` notifications and store the last accepted value
//!   in `ServiceState.WordDefinitions` / `InlineCompletionsUnificationState`.
//!   Callers: `SendSupportsAutomaticNewSymbolNamesTriggerKind::Fn` is invoked
//!   by `LanguageFeatures::provideNewSymbolNames` (answer stored in
//!   `MainThread.Services.NewSymbolNamesTriggerSupport[<handle>]`);
//!   `SendSetWordDefinitions::Fn` is invoked by
//!   `Languages::setLanguageConfiguration` when the configuration carries a
//!   `wordPattern`; `SendInlineCompletionsUnificationState::Fn` is invoked by
//!   `ConfigurationProvider/UpdateValue` when
//!   `chat.extensionUnification.enabled` changes. The former
//!   `LanguageFeatures::emitInlineCompletionsChange` caller is pruned (that
//!   Mountain arm is StockRenderer-owned and no longer forwarded).
//! - URI openers: `registerUriOpener` is the ext-host `MainThreadURIOpeners.
//!   $registerUriOpener(id, schemes, extensionId, label)` arm. It and
//!   `DispatchMatch`'s `url:registerExternalUriOpener` arm write the unified
//!   multi-opener registry `Feature.MainThread.Services.URIOpeners` (keyed by
//!   opener id, with `kind: "externalUriOpener"`, normalized `schemes`,
//!   `extensionId`, `label`, `options`, `priority` and `state: "Registered"`)
//!   and mirror one legacy scheme entry into `Feature.ExternalURIOpeners` for
//!   older readers. `unregisterUriOpener` removes both the unified entry and
//!   every legacy mirror row for that id. State machine: `Registered ->
//!   CandidateListed -> CanOpenEvaluated -> Opened` (the last three are
//!   recorded by `NativeHost/OpenExternal` in `Services.URIOpenAttempts`).
//!   Multiple openers per scheme are preserved; priority is evaluated at open
//!   time from `ExtHostURIOpeners.$canOpenUri` (`None=0`, `Option=1`,
//!   `Default=2`, `Preferred=3`).
//! - Refuses missing data by returning a typed default (`null`, `false`, `[]`,
//!   `0` or `"{}"`) (mechanism: `Option`/`unwrap_or`).
//!
//! ## Limits
//!
//! - Power idle/battery/thermal state is probed from the OS where a real API
//!   exists: on Windows `GetLastInputInfo`/`GetTickCount` give the idle time,
//!   `GetSystemPowerStatus` gives battery power and `sysinfo::Components` gives
//!   the hottest sensor temperature mapped to `nominal`/`fair`/
//!   `serious`/`critical` (no sensor or an unreadable probe answers
//!   `"unknown"`). Other platforms fall back to idle `0`, `"active"` and
//!   battery `false`. Screen lock is polled on Windows through
//!   `OpenInputDesktop`/`CloseDesktop` and is always unlocked elsewhere (the
//!   non-Windows fallback has no lock-screen probe). Power change events are
//!   polled every 5 s. On Windows suspend/resume is delivered by
//!   `PowerRegisterSuspendResumeNotification`; other platforms infer it from a
//!   wall-clock gap the monotonic clock did not see. `$onWillShutdown` is sent
//!   by `Entry::Run` on `RunEvent::ExitRequested` through
//!   `NotifyWillShutdown::Fn`; the shutdown hook lives in the launcher, not in
//!   this effect module. No OS speed-limit signal is probed, so
//!   `$onDidChangeSpeedLimit` is only sent by the exposed
//!   `Support::Power::NotifySpeedLimit::Fn` sender. The last-observed power
//!   snapshot lives in
//!   `ApplicationState.Feature.MainThread.Services.PowerState` (`"current"`).
//! - `computeDocumentDiff` matches lines with a bounded LCS table (at most
//!   4,000,000 cells); a larger document, or one whose computation passes
//!   `maxComputationTimeMs` (default 5000; 0 disables the deadline), falls back
//!   to one coarse prefix/suffix change block with `quitEarly: true`.
//!   `computeMoves: true` additionally reports exact contiguous line blocks
//!   deleted from one hunk and inserted into a different hunk as `{
//!   originalRange, modifiedRange, changes: [] }` rows, bounded by the same
//!   cell/deadline budget; exhausting that budget also sets `quitEarly: true`.
//!   `computeMoves: false` keeps `moves` as `[]`, and the coarse fallback has
//!   no moves. Inner changes are character ranges for the paired lines of each
//!   hunk (common prefix/suffix removed, UTF-16 columns; identical paired lines
//!   carry no inner change); a line inserted without a paired original line
//!   carries no inner change. When `ignoreTrimWhitespace` is true the lines are
//!   trimmed before diffing, so inner-change columns and move matching refer to
//!   the trimmed text.
//! - `getTokenForProviderId`/`getTokenFromServerMetadata` return a stored
//!   server token when present and `null` otherwise; Mountain performs no OAuth
//!   exchange.
//! - Mountain does not connect MCP servers: state/messages/logs reflect what
//!   the extension host reports. The transport reverse routes (`$startMcp`,
//!   `$stopMcp`, `$sendMessage`, `$resolveMcpLaunch`, `$substituteVariables`,
//!   `$expandEnvironmentVariables`, `$resolveMcpPolicyVariables`,
//!   `$waitForInitialCollectionProviders`) live in Cocoon's
//!   `Protocol/Reverse.ts` (Mountain does not start MCP servers); the
//!   workbench's own `MainThreadMCP` calls those ext-host callbacks over the
//!   renderer/ext-host RPC. The comment `sky://comments/threads-changed` mirror
//!   is a snapshot stream.
//! - Link presentation has no Sky link-preview UI: Mountain stores watcher
//!   presentation data and mirrors it to the ext host, but no Sky consumer
//!   paints a preview; Sky's `InstallEditorOperations` only relays
//!   data-channel/link-presentation DOM events and provider rules. Profile
//!   content is not wired end to end:
//!   `Support::ProfileContent::SendReadProfile::Fn` and
//!   `Support::ProfileContent::SendSaveProfile::Fn` have no caller in Mountain,
//!   and no Sky/workbench consumer invokes Cocoon's
//!   `profileContent.readProfile` / `profileContent.saveProfile` (or the
//!   `ExtHostProfileContentHandlers$*` aliases) routes.
//!   `$registerProfileContentHandler` only records handler metadata in
//!   `ProfileContentHandlers`; the workbench's
//!   `IUserDataProfileImportExportService.registerProfileContentHandler` bridge
//!   (vanilla `MainThreadProfileContentHandlers`) is not implemented, so
//!   extension profile content handlers cannot be reached from the workbench
//!   profile import/export UI. The LF helpers are called from the arms named in
//!   the contract above, so `$supportsAutomaticNewSymbolNamesTriggerKind` is
//!   consulted by the `provideNewSymbolNames` arm and word definitions /
//!   unification state are pushed to Cocoon. Trait-driven comment mutations in
//!   `Environment/CommentsProvider.rs` emit the same channel through the shared
//!   `CommentsProvider::Emit::EmitCommentsChanged::Fn` helper.
//! - Tunnel/port callbacks: no Mountain port scanner exists, so
//!   `ExtHostTunnelService$providePortAttributes` is only reachable through its
//!   Cocoon reverse route, and `setCandidateFilter` records
//!   `CandidateFilter.enabled` without asking the ext host for candidates.
//!   `onFoundNewCandidates` does call
//!   `ExtHostTunnelService$applyCandidateFilter` (2 s timeout, unfiltered list
//!   on failure, skipped when no tunnel provider is active) before recording
//!   the result.
//! - Browser CDP: `startCDPSession`/`sendCDPMessage` only record the session
//!   and outgoing messages in `CDPSessions`; there is no browser backend that
//!   produces `$onCDPSessionMessage`, so only `$onCDPSessionClosed` is sent
//!   from `closeCDPSession`. `sendCDPMessage` acknowledges without a reply
//!   message, and `openBrowserTab`/`closeBrowserTab`/`startCDPSession` keep
//!   state and notify the ext host but do not create a real browser view or
//!   debugger target.
//! - `unregisterProvider` is routed by Cocoon's generic-request dispatcher to
//!   `Route::UnregisterFileSystemProvider` (`FileSystem::UnregisterProvider`),
//!   which removes the matching scheme/handle entry from
//!   `Environment::FileSystemProvider::Registry` and also prunes the numeric
//!   handle from the speech/voice-live/automation, language-model and chat
//!   provider registries that share the bare wire name; it is not a MainThread
//!   claim, so pruning happens in the generic-request handler.
//! - URI opener registration does not validate scheme support beyond
//!   lowercasing/deduplicating: the ext host itself only accepts `http` and
//!   `https` in `ExtHostURIOpeners.registerExternalUriOpener`, and a legacy
//!   `url:registerExternalUriOpener` caller may still register another scheme;
//!   `OpenExternal` refuses `file` and empty schemes before consulting openers.
//!
//! ## Schema index
//!
//! - `Matches::Fn` and `CreateEffect::Fn`: service predicate and effect
//!   builder.
//! - `StartPowerMonitor::Fn`, `NotifyWillShutdown::Fn`: power startup/shutdown
//!   entry points.
//! - `SendInlineCompletionsUnificationState::Fn`, `SendSetWordDefinitions::Fn`,
//!   `SendSupportsAutomaticNewSymbolNamesTriggerKind::Fn`: language-feature
//!   senders.
//! - `Support`: category router for the remaining helpers:
//!   - `Support::Power`:
//!     `Probes::{SystemIdleSeconds,IsOnBatteryPower,CurrentThermalState,
//!     IsScreenLocked}::Fn`, `PowerSnapshot::Struct`,
//!     `PowerNotify::{Register,Take}::Fn`, `PublishPowerSnapshot::Fn`,
//!     `MonitorPowerEvents::Fn`, `EnsurePowerMonitor::Fn`,
//!     `NotifySpeedLimit::Fn`.
//!   - `Support::ProfileContent`: `SendReadProfile::Fn`, `SendSaveProfile::Fn`.
//!   - `Support::LinkPresentation`: `LinkPresentationProviderHandleOf::Fn`,
//!     `SendLinkPresentationCreateWatcher::Fn`,
//!     `SendLinkPresentationAccept::Fn`, `SendLinkPresentationDispose::Fn`.
//!   - `Support::URI`: `URIText::Fn`, `URIAt::Fn`, `URIOpenerSchemesOf::Fn`,
//!     `URIOpenerExtensionIDOf::Fn`, `URIOpenerPriorityOf::Fn`,
//!     `MirrorExternalURIOpener::Fn`.
//!   - `Support::CustomEditor`: `CustomEditorParameterAt::Fn`,
//!     `CustomEditorIntAt::Fn`, `CustomEditorResourceParameterAt::Fn`.
//!   - `Support::DocumentDiff`: `DocumentDiffChange::Fn`,
//!     `DocumentDiffLcs::Fn`, `DocumentDiffChanges::Fn`,
//!     `DocumentDiffCoarse::Fn`.
//!   - `Support::MCP`: `MCPDefinitionSnapshot::Fn`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Service method predicate.
#[path = "MainThreadServices/Matches.rs"]
pub mod Matches;

/// Service effect constructor.
#[path = "MainThreadServices/CreateEffect.rs"]
pub mod CreateEffect;

/// Startup hook: begins the OS power monitor before the first extension-host
/// service call.
#[path = "MainThreadServices/StartPowerMonitor.rs"]
pub mod StartPowerMonitor;

/// Sends `ExtHostPower$onWillShutdown()` to the extension host.
#[path = "MainThreadServices/NotifyWillShutdown.rs"]
pub mod NotifyWillShutdown;

/// Sends `ExtHostLanguageFeatures$acceptInlineCompletionsUnificationState`.
#[path = "MainThreadServices/SendInlineCompletionsUnificationState.rs"]
pub mod SendInlineCompletionsUnificationState;

/// Sends `ExtHostLanguageFeatures$setWordDefinitions`.
#[path = "MainThreadServices/SendSetWordDefinitions.rs"]
pub mod SendSetWordDefinitions;

/// Sends `ExtHostLanguageFeatures$supportsAutomaticNewSymbolNamesTriggerKind`.
#[path = "MainThreadServices/SendSupportsAutomaticNewSymbolNamesTriggerKind.rs"]
pub mod SendSupportsAutomaticNewSymbolNamesTriggerKind;

/// Shared service helpers grouped by concern.
#[path = "MainThreadServices/Support.rs"]
pub mod Support;
