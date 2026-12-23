//! # CreateEffectForRequest::MainThread::MainThreadServices: stateful service families
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: true for the MainThread service methods: power
//!   state and power-save blockers, tunnels and port candidates, MCP
//!   collections/servers/messages/state/logs/tokens, speech providers and
//!   events, timeline providers and change events, localization bundles,
//!   loggers/log entries, managed sockets, comment controllers/threads/views,
//!   link-presentation providers/watchers, automation providers/runs/state,
//!   browser tabs/CDP/network connections, extension locks and activation
//!   events, performance marks, URI openers, share providers, remote agent
//!   hosts, profile-content handlers, resource-label formatters, code-mapper
//!   providers, custom-editor/document events, `getExtension` and
//!   `computeDocumentDiff`.
//! - `CreateEffect<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for each claimed method, or returns `None`
//!   when the method is not in the set.
//! - `MUST` keep real state in `ApplicationState.Feature.MainThread.Services`.
//! - Power change events are pushed to the extension host: a background monitor
//!   (`StartPowerMonitor`/`EnsurePowerMonitor`) polls the OS every 5 s and
//!   sends `ExtHostPower$onDidChangeOnBatteryPower(isOnBattery)`,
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
//!   run. `Entry::Run` calls `NotifyWillShutdown` before graceful shutdown,
//!   which sends `ExtHostPower$onWillShutdown()`; `NotifySpeedLimit(limit)` is
//!   the exposed `ExtHostPower$onDidChangeSpeedLimit(limit)` sender.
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
//!   and answers the `IDocumentDiffResultDto` shape (`identical`, `quitEarly`,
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
//!   state in `McpServers`/`McpCollections` and send the stored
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
//!   by `Environment::CommentsProvider::Send*` or directly by Sky's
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
//! - Profile content and LF helpers: `SendReadProfile`/`SendSaveProfile` send
//!   `ExtHostProfileContentHandlers$readProfile`/`$saveProfile` and store the
//!   reply in `ProfileContent`;
//!   `SendSupportsAutomaticNewSymbolNamesTriggerKind` sends
//!   `ExtHostLanguageFeatures$supportsAutomaticNewSymbolNamesTriggerKind`;
//!   `SendSetWordDefinitions` and `SendInlineCompletionsUnificationState` send
//!   the matching `ExtHostLanguageFeatures` notifications and store the last
//!   accepted value in `ServiceState.WordDefinitions` /
//!   `InlineCompletionsUnificationState`. Callers:
//!   `SendSupportsAutomaticNewSymbolNamesTriggerKind` is invoked by
//!   `LanguageFeatures::provideNewSymbolNames` (answer stored in
//!   `MainThread.Services.NewSymbolNamesTriggerSupport[<handle>]`);
//!   `SendSetWordDefinitions` is invoked by
//!   `Languages::setLanguageConfiguration` when the configuration carries a
//!   `wordPattern`; `SendInlineCompletionsUnificationState` is invoked by
//!   `LanguageFeatures::emitInlineCompletionsChange` and by
//!   `ConfigurationProvider/UpdateValue` when
//!   `chat.extensionUnification.enabled` changes.
//! - URI openers: `registerUriOpener` is the ext-host `MainThreadUriOpeners.
//!   $registerUriOpener(id, schemes, extensionId, label)` arm. It and
//!   `DispatchMatch`'s `url:registerExternalUriOpener` arm write the unified
//!   multi-opener registry `Feature.MainThread.Services.UriOpeners` (keyed by
//!   opener id, with `kind: "externalUriOpener"`, normalized `schemes`,
//!   `extensionId`, `label`, `options`, `priority` and `state: "Registered"`)
//!   and mirror one legacy scheme entry into `Feature.ExternalURIOpeners` for
//!   older readers. `unregisterUriOpener` removes both the unified entry and
//!   every legacy mirror row for that id. State machine: `Registered ->
//!   CandidateListed -> CanOpenEvaluated -> Opened` (the last three are
//!   recorded by `NativeHost/OpenExternal` in `Services.UriOpenAttempts`).
//!   Multiple openers per scheme are preserved; priority is evaluated at open
//!   time from `ExtHostUriOpeners.$canOpenUri` (`None=0`, `Option=1`,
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
//!   by `Entry::Run` on `RunEvent::ExitRequested` through `NotifyWillShutdown`;
//!   the shutdown hook lives in the launcher, not in this effect module. No OS
//!   speed-limit signal is probed, so `$onDidChangeSpeedLimit` is only sent by
//!   the exposed `NotifySpeedLimit` sender. The last-observed power snapshot
//!   lives in `ApplicationState.Feature.MainThread.Services.PowerState`
//!   (`"current"`).
//! - `computeDocumentDiff` matches lines with a bounded LCS table (at most
//!   4,000,000 cells); a larger document, or one whose computation passes
//!   `maxComputationTimeMs` (default 5000; 0 disables the deadline), falls back
//!   to one coarse prefix/suffix change block with `quitEarly: true`.
//!   `computeMoves` is ignored: `moves` is always `[]`. Inner changes are
//!   character ranges for the paired lines of each hunk (common prefix/suffix
//!   removed, UTF-16 columns); a line inserted without a paired original line
//!   carries no inner change. When `ignoreTrimWhitespace` is true the lines are
//!   trimmed before diffing, so inner-change columns refer to the trimmed text.
//! - `getTokenForProviderId`/`getTokenFromServerMetadata` return a stored
//!   server token when present and `null` otherwise; Mountain performs no OAuth
//!   exchange.
//! - Mountain does not connect MCP servers: state/messages/logs reflect what
//!   the extension host reports. The transport reverse routes (`$startMcp`,
//!   `$stopMcp`, `$sendMessage`, `$resolveMcpLaunch`, `$substituteVariables`,
//!   `$expandEnvironmentVariables`, `$resolveMcpPolicyVariables`,
//!   `$waitForInitialCollectionProviders`) live in Cocoon's
//!   `Protocol/Reverse.ts` (Mountain does not start MCP servers); the
//!   workbench's own `MainThreadMcp` calls those ext-host callbacks over the
//!   renderer/ext-host RPC. The comment `sky://comments/threads-changed` mirror
//!   is a snapshot stream.
//! - Link presentation has no Sky link-preview UI: Mountain stores watcher
//!   presentation data and mirrors it to the ext host, but no Sky consumer
//!   paints a preview; Sky's `InstallEditorOperations` only relays
//!   data-channel/link-presentation DOM events and provider rules.
//!   Profile-content read/save still have no workbench caller in Mountain
//!   (their ext-host routes and senders are ready for Sky/workbench callers).
//!   The LF helpers are called from the arms named in the contract above, so
//!   `$supportsAutomaticNewSymbolNamesTriggerKind` is consulted by the
//!   `provideNewSymbolNames` arm and word definitions / unification state are
//!   pushed to Cocoon. Trait-driven comment mutations in
//!   `Environment/CommentsProvider.rs` emit the same channel through the shared
//!   `CommentsProvider::EmitCommentsChanged` helper.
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
//!   `https` in `ExtHostUriOpeners.registerExternalUriOpener`, and a legacy
//!   `url:registerExternalUriOpener` caller may still register another scheme;
//!   `OpenExternal` refuses `file` and empty schemes before consulting openers.

use std::sync::Arc;

use Common::{
	Environment::Requires::Trait as _,
	ExtensionManagement,
	ExtensionManagement::Trait as _,
	IPC,
	IPC::Provider::Trait as _,
	LanguageFeature::DTO::ProviderType,
};
use serde_json::{Value, json};
use tauri::Runtime;

use crate::{
	RunTime::ApplicationRunTime::ApplicationRunTime,
	Track::Effect::MappedEffectType::MappedEffect,
	dev_log,
};

/// Collects the stored MCP server definitions (objects carrying a `launch`)
/// in registry order for `$onDidChangeMcpServerDefinitions`.
fn McpDefinitionSnapshot(
	State:&crate::ApplicationState::State::FeatureState::MainThreadFeatures::ServiceState,
) -> Vec<Value> {
	let mut Definitions = Vec::new();

	for Key in State.McpServers.Keys() {
		let Some(Server) = State.McpServers.Get(&Key) else {
			continue;
		};

		if Server.get("launch").is_some()
			&& (Server.get("label").is_some() || Server.get("id").is_some())
		{
			Definitions.push(Server);
		}
	}

	Definitions
}

/// Emits one `sky://comments/threads-changed` snapshot so Sky can mirror
/// comment state instead of leaving it Mountain-only.
fn EmitCommentsChanged(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	Action:&str,

	ControllerHandle:&str,

	ThreadHandle:&str,

	Thread:Option<Value>,
) {
	crate::Environment::CommentsProvider::EmitCommentsChanged(
		Environment,
		Action,
		ControllerHandle,
		ThreadHandle,
		Thread,
	);
}

/// Finds the registered link-presentation provider handle whose provider id
/// (or registry key) matches `ProviderId`.
fn LinkPresentationProviderHandleOf(
	State:&crate::ApplicationState::State::FeatureState::MainThreadFeatures::ServiceState,

	ProviderId:&str,
) -> Option<u32> {
	if ProviderId.is_empty() {
		return None;
	}

	if let Ok(Handle) = ProviderId.parse::<u32>() {
		if State.LinkPresentationProviders.Contains(&ProviderId.to_string()) {
			return Some(Handle);
		}
	}

	for Key in State.LinkPresentationProviders.Keys() {
		let Matches = State
			.LinkPresentationProviders
			.Get(&Key)
			.and_then(|Provider| {
				Provider
					.get("id")
					.and_then(Value::as_str)
					.map(|ID| ID == ProviderId)
			})
			.unwrap_or(false);

		if Matches {
			if let Ok(Handle) = Key.parse::<u32>() {
				return Some(Handle);
			}
		}
	}

	None
}

/// Sends `ExtHostDataChannels$createLinkPresentationWatcher` and returns the
/// provider's initial presentation.
async fn SendLinkPresentationCreateWatcher(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	Handle:u32,

	ProviderHandle:u32,

	Resource:Value,
) -> Result<Value, String> {
	let _ = Environment;

	crate::Vine::Client::SendRequest::Fn(
		"cocoon-main",
		"ExtHostDataChannels$createLinkPresentationWatcher".to_string(),
		json!([Handle, ProviderHandle, Resource]),
		5000,
	)
	.await
	.map_err(|Error| format!("{:?}", Error))
}

/// Sends `ExtHostDataChannels$acceptLinkPresentation` for one watcher.
async fn SendLinkPresentationAccept(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	Handle:u32,

	Data:Value,
) -> Result<(), String> {
	let _ = Environment;

	crate::Vine::Client::SendNotification::Fn(
		"cocoon-main".to_string(),
		"ExtHostDataChannels$acceptLinkPresentation".to_string(),
		json!([Handle, Data]),
	)
	.await
	.map_err(|Error| format!("{:?}", Error))
}

/// Sends `ExtHostDataChannels$disposeLinkPresentationWatcher`.
async fn SendLinkPresentationDispose(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	Handle:u32,
) -> Result<(), String> {
	let _ = Environment;

	crate::Vine::Client::SendNotification::Fn(
		"cocoon-main".to_string(),
		"ExtHostDataChannels$disposeLinkPresentationWatcher".to_string(),
		json!([Handle]),
	)
	.await
	.map_err(|Error| format!("{:?}", Error))
}

/// Sends `ExtHostProfileContentHandlers$readProfile` and stores the returned
/// profile content under `ProfileContent[ID]`.
///
/// # Errors
///
/// Returns the transport error text when the extension host is unavailable.
pub async fn SendReadProfile(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	ID:&str,

	Target:Value,
) -> Result<Value, String> {
	if ID.is_empty() {
		return Err(
			"profileContent.readProfile requires a non-empty handler id"
				.to_string(),
		);
	}

	let Result = crate::Vine::Client::SendRequest::Fn(
		"cocoon-main",
		"ExtHostProfileContentHandlers$readProfile".to_string(),
		json!([ID, Target]),
		5000,
	)
	.await
	.map_err(|Error| format!("{:?}", Error))?;

	Environment
		.ApplicationState
		.Feature
		.MainThread
		.Services
		.ProfileContent
		.Insert(ID.to_string(), Result.clone());

	Ok(Result)
}

/// Sends `ExtHostProfileContentHandlers$saveProfile` and stores the saved
/// profile content under `ProfileContent[ID]`.
///
/// # Errors
///
/// Returns the transport error text when the extension host is unavailable.
pub async fn SendSaveProfile(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	ID:&str,

	Name:&str,

	Content:&str,
) -> Result<Value, String> {
	if ID.is_empty() {
		return Err(
			"profileContent.saveProfile requires a non-empty handler id"
				.to_string(),
		);
	}

	let Result = crate::Vine::Client::SendRequest::Fn(
		"cocoon-main",
		"ExtHostProfileContentHandlers$saveProfile".to_string(),
		json!([ID, Name, Content]),
		5000,
	)
	.await
	.map_err(|Error| format!("{:?}", Error))?;

	Environment
		.ApplicationState
		.Feature
		.MainThread
		.Services
		.ProfileContent
		.Insert(
			ID.to_string(),
			json!({ "content": Content, "name": Name, "result": Result }),
		);

	Ok(Result)
}

/// Sends `ExtHostLanguageFeatures$supportsAutomaticNewSymbolNamesTriggerKind`
/// for one new-symbol-names provider handle and returns the ext host's answer.
///
/// # Errors
///
/// Returns the transport error text when the extension host is unavailable.
pub async fn SendSupportsAutomaticNewSymbolNamesTriggerKind(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	Handle:u32,
) -> Result<Value, String> {
	let _ = Environment;

	crate::Vine::Client::SendRequest::Fn(
		"cocoon-main",
		"ExtHostLanguageFeatures$supportsAutomaticNewSymbolNamesTriggerKind"
			.to_string(),
		json!([Handle]),
		5000,
	)
	.await
	.map_err(|Error| format!("{:?}", Error))
}

/// Sends `ExtHostLanguageFeatures$setWordDefinitions` and stores the last
/// accepted list under `WordDefinitions`.
///
/// # Errors
///
/// Returns the transport error text when the extension host is unavailable.
pub async fn SendSetWordDefinitions(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	Definitions:Value,
) -> Result<(), String> {
	Environment
		.ApplicationState
		.Feature
		.MainThread
		.Services
		.WordDefinitions
		.Insert("current".to_string(), Definitions.clone());

	crate::Vine::Client::SendNotification::Fn(
		"cocoon-main".to_string(),
		"ExtHostLanguageFeatures$setWordDefinitions".to_string(),
		json!([Definitions]),
	)
	.await
	.map_err(|Error| format!("{:?}", Error))
}

/// Sends `ExtHostLanguageFeatures$acceptInlineCompletionsUnificationState` and
/// stores the last accepted state under `InlineCompletionsUnificationState`.
///
/// # Errors
///
/// Returns the transport error text when the extension host is unavailable.
pub async fn SendInlineCompletionsUnificationState(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	State:Value,
) -> Result<(), String> {
	Environment
		.ApplicationState
		.Feature
		.MainThread
		.Services
		.InlineCompletionsUnificationState
		.Insert("current".to_string(), State.clone());

	crate::Vine::Client::SendNotification::Fn(
		"cocoon-main".to_string(),
		"ExtHostLanguageFeatures$acceptInlineCompletionsUnificationState"
			.to_string(),
		json!([State]),
	)
	.await
	.map_err(|Error| format!("{:?}", Error))
}

/// Reads a handle-ish value (string, number or `{ external/value/path/id }`)
/// into its string form.
fn KeyText(Value:&Value) -> String {
	match Value {
		Value::String(Text) => Text.clone(),

		Value::Number(Number) => Number.to_string(),

		Value::Bool(Flag) => Flag.to_string(),

		Value::Object(Object) => {
			Object
				.get("external")
				.or_else(|| Object.get("value"))
				.or_else(|| Object.get("path"))
				.or_else(|| Object.get("fsPath"))
				.or_else(|| Object.get("id"))
				.or_else(|| Object.get("handle"))
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string()
		},

		_ => String::new(),
	}
}

/// Reads a URI-shaped value (bare string or `UriComponents` object) into its
/// canonical string form (`scheme://authority/path?query#fragment`).
fn URIText(Value:&Value) -> String {
	match Value {
		Value::String(Text) => Text.clone(),

		Value::Object(Object) => {
			if let Some(External) =
				Object.get("external").and_then(Value::as_str)
			{
				return External.to_string();
			}

			if let Some(Scheme) = Object.get("scheme").and_then(Value::as_str) {
				let Authority = Object
					.get("authority")
					.and_then(Value::as_str)
					.unwrap_or("");

				let Path =
					Object.get("path").and_then(Value::as_str).unwrap_or("");

				let Query =
					Object.get("query").and_then(Value::as_str).unwrap_or("");

				let Fragment = Object
					.get("fragment")
					.and_then(Value::as_str)
					.unwrap_or("");

				let mut Text = format!("{}://{}{}", Scheme, Authority, Path);

				if !Query.is_empty() {
					Text.push('?');

					Text.push_str(Query);
				}

				if !Fragment.is_empty() {
					Text.push('#');

					Text.push_str(Fragment);
				}

				return Text;
			}

			Object
				.get("value")
				.or_else(|| Object.get("path"))
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string()
		},

		_ => String::new(),
	}
}

/// Reads the positional argument at `Index` as text.
fn KeyAt(Parameters:&Value, Index:usize) -> String {
	KeyText(&Parameters.get(Index).cloned().unwrap_or(Value::Null))
}

/// Reads the positional argument at `Index` as a URI string.
fn URIAt(Parameters:&Value, Index:usize) -> String {
	URIText(&Parameters.get(Index).cloned().unwrap_or(Value::Null))
}

/// Reads a custom-editor relay argument by array position or named key.
fn CustomEditorParameterAt(Parameters:&Value, Index:usize, Key:&str) -> Value {
	let Source = match Parameters {
		Value::Object(Object) => {
			Object
				.get("args")
				.filter(|Value| Value.is_array())
				.or_else(|| {
					Object.get("parameters").filter(|Value| Value.is_array())
				})
				.unwrap_or(Parameters)
		},

		_ => Parameters,
	};

	match Source {
		Value::Array(Items) => Items.get(Index).cloned().unwrap_or(Value::Null),

		Value::Object(Object) => {
			Object.get(Key).cloned().unwrap_or(Value::Null)
		},

		_ => Value::Null,
	}
}

/// Reads a custom-editor relay argument as an integer.
fn CustomEditorIntAt(Parameters:&Value, Index:usize, Key:&str) -> i64 {
	match CustomEditorParameterAt(Parameters, Index, Key) {
		Value::Number(Number) => {
			Number
				.as_i64()
				.or_else(|| Number.as_f64().map(|Value| Value as i64))
				.unwrap_or(0)
		},

		Value::String(Text) => Text.parse::<i64>().unwrap_or(0),

		_ => 0,
	}
}

/// Reads a custom-editor resource argument (`resource`, `resourceComponents` or
/// `uri`) by array position or named key.
fn CustomEditorResourceParameterAt(Parameters:&Value, Index:usize) -> Value {
	for Key in ["resource", "resourceComponents", "uri"] {
		let Candidate = CustomEditorParameterAt(Parameters, Index, Key);

		if !Candidate.is_null() {
			return Candidate;
		}
	}

	Value::Null
}

/// Reads the positional argument at `Index` as an owned value.
fn ValueAt(Parameters:&Value, Index:usize) -> Value {
	Parameters.get(Index).cloned().unwrap_or(Value::Null)
}

/// Current wall-clock time in milliseconds since the Unix epoch.
fn NowMillis() -> u64 {
	std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|Duration| Duration.as_millis() as u64)
		.unwrap_or(0)
}

/// Normalizes an external-URI-opener schemes parameter (`"http"` or
/// `["http", "https"]`) into lowercase, deduplicated, non-empty scheme names.
fn UriOpenerSchemesOf(Value_:&Value) -> Vec<String> {
	let mut Schemes:Vec<String> = Vec::new();

	let mut Push = |Raw:&str| {
		let Scheme = Raw.trim().to_lowercase();

		if !Scheme.is_empty() && !Schemes.contains(&Scheme) {
			Schemes.push(Scheme);
		}
	};

	match Value_ {
		Value::String(Text) => Push(Text),

		Value::Array(Items) => {
			for Item in Items {
				if let Some(Text) = Item.as_str() {
					Push(Text);
				}
			}
		},

		Value::Object(Object) => {
			match Object.get("schemes") {
				Some(Value::String(Text)) => Push(Text),

				Some(Value::Array(Items)) => {
					for Item in Items {
						if let Some(Text) = Item.as_str() {
							Push(Text);
						}
					}
				},

				_ => {},
			}
		},

		_ => {},
	}

	Schemes
}

/// Reads an extension identifier (`"id"` or `{ "value": "id" }`) as text.
fn UriOpenerExtensionIDOf(Value_:&Value) -> String {
	match Value_ {
		Value::String(Text) => Text.clone(),

		Value::Object(Object) => {
			Object
				.get("value")
				.or_else(|| Object.get("id"))
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string()
		},

		_ => String::new(),
	}
}

/// Reads an optional numeric priority from an opener `options` object.
fn UriOpenerPriorityOf(Options:&Value) -> Option<i64> {
	Options.get("priority").and_then(Value::as_i64).or_else(|| {
		Options
			.get("priority")
			.and_then(Value::as_f64)
			.map(|Number| Number as i64)
	})
}

/// Mirrors one opener registration into the legacy scheme-keyed
/// `Feature.ExternalURIOpeners` index. `UriOpeners` stays the multi-opener
/// source of truth; the mirror keeps older readers working (last registration
/// per scheme wins there).
fn MirrorExternalURIOpener(
	RunTime:&Arc<ApplicationRunTime>,

	Schemes:&[String],

	ExtensionID:&str,

	OpenerID:&str,
) {
	use crate::ApplicationState::State::FeatureState::State::ExternalURIOpenerRegistration;

	let Openers =
		&RunTime.Environment.ApplicationState.Feature.ExternalURIOpeners;

	for Scheme in Schemes {
		let _ = Openers.insert(
			Scheme.to_string(),
			ExternalURIOpenerRegistration {
				Scheme:Scheme.to_string(),

				ExtensionID:ExtensionID.to_string(),

				OpenerID:OpenerID.to_string(),
			},
		);
	}
}

/// OS idle time in seconds since the last user input event.
#[cfg(target_os = "windows")]
fn SystemIdleSeconds() -> u64 {
	#[repr(C)]
	struct LastInputInfo {
		Size:u32,

		TickCount:u32,
	}

	#[link(name = "user32")]
	unsafe extern "system" {
		fn GetLastInputInfo(Info:*mut LastInputInfo) -> i32;
	}

	#[link(name = "kernel32")]
	unsafe extern "system" {
		fn GetTickCount() -> u32;
	}

	let mut Info = LastInputInfo {
		Size:std::mem::size_of::<LastInputInfo>() as u32,

		TickCount:0,
	};

	// SAFETY: `Info` is a valid, correctly sized `LASTINPUTINFO`; the call
	// only writes the last-input tick count into it.
	if unsafe { GetLastInputInfo(&mut Info) } == 0 {
		return 0;
	}

	// SAFETY: `GetTickCount` has no preconditions and only reads the clock.
	let Now = unsafe { GetTickCount() };

	Now.wrapping_sub(Info.TickCount) as u64 / 1000
}

/// Non-Windows fallback: no idle probe, report zero idle seconds.
#[cfg(not(target_os = "windows"))]
fn SystemIdleSeconds() -> u64 { 0 }

/// Whether the host is running on battery power.
#[cfg(target_os = "windows")]
fn IsOnBatteryPower() -> bool {
	#[repr(C)]
	struct SystemPowerStatus {
		ACLineStatus:u8,

		BatteryFlag:u8,

		BatteryLifePercent:u8,

		SystemStatusFlag:u8,

		BatteryLifeTime:u32,

		BatteryFullLifeTime:u32,
	}

	#[link(name = "kernel32")]
	unsafe extern "system" {
		fn GetSystemPowerStatus(Status:*mut SystemPowerStatus) -> i32;
	}

	let mut Status = SystemPowerStatus {
		ACLineStatus:255,

		BatteryFlag:0,

		BatteryLifePercent:255,

		SystemStatusFlag:0,

		BatteryLifeTime:0xFFFF_FFFF,

		BatteryFullLifeTime:0xFFFF_FFFF,
	};

	// SAFETY: `Status` is a valid, correctly sized `SYSTEM_POWER_STATUS`.
	let Success = unsafe { GetSystemPowerStatus(&mut Status) };

	Success != 0 && Status.ACLineStatus == 0
}

/// Non-Windows fallback: no battery probe, report mains power.
#[cfg(not(target_os = "windows"))]
fn IsOnBatteryPower() -> bool { false }

/// Maps the hottest readable sensor temperature to a VS Code thermal state.
fn CurrentThermalState() -> &'static str {
	let Ok(Components) = sysinfo::Components::new_with_refreshed_list() else {
		return "unknown";
	};

	let mut Hottest:f32 = 0.0;

	for Component in &Components {
		if let Some(Temperature) = Component.temperature() {
			if Temperature > Hottest {
				Hottest = Temperature;
			}
		}
	}

	if Hottest <= 0.0 {
		"unknown"
	} else if Hottest < 70.0 {
		"nominal"
	} else if Hottest < 85.0 {
		"fair"
	} else if Hottest < 95.0 {
		"serious"
	} else {
		"critical"
	}
}

/// Whether the interactive desktop is locked.
///
/// On Windows the input desktop belongs to Winlogon while the lock screen is
/// up, so `OpenInputDesktop` with `DESKTOP_SWITCHDESKTOP` answers null. Every
/// other platform has no probe here and reports unlocked.
#[cfg(target_os = "windows")]
fn IsScreenLocked() -> bool {
	#[link(name = "user32")]
	unsafe extern "system" {
		fn OpenInputDesktop(
			Flags:u32,

			Inherit:i32,

			DesiredAccess:u32,
		) -> *mut std::ffi::c_void;

		fn CloseDesktop(Desktop:*mut std::ffi::c_void) -> i32;
	}

	/// `DESKTOP_SWITCHDESKTOP`: access right needed to switch the desktop.
	const DESKTOP_SWITCHDESKTOP:u32 = 0x0100;

	// SAFETY: `OpenInputDesktop` takes plain flags and returns an owned
	// desktop handle (or null); the handle is closed exactly once below.
	let Desktop = unsafe { OpenInputDesktop(0, 0, DESKTOP_SWITCHDESKTOP) };

	if Desktop.is_null() {
		return true;
	}

	// SAFETY: `Desktop` is the live handle returned above.
	unsafe { CloseDesktop(Desktop) };

	false
}

/// Non-Windows fallback: no lock-screen probe, report unlocked.
#[cfg(not(target_os = "windows"))]
fn IsScreenLocked() -> bool { false }

/// Last observed power state used to detect changes for the ext-host events.
#[derive(Clone)]
struct PowerSnapshot {
	Battery:bool,

	Locked:bool,

	Thermal:String,
}

/// Windows suspend/resume notifications through
/// `PowerRegisterSuspendResumeNotification`.
///
/// The callback runs on a system thread and only flips atomic flags; the power
/// monitor consumes them on its next tick and sends `$onDidSuspend` /
/// `$onDidResume`. Other platforms have no registration and fall back to the
/// wall-clock versus monotonic-clock gap heuristic.
#[cfg(target_os = "windows")]
mod power_notify {
	use std::{
		ffi::c_void,
		sync::{
			Once,
			atomic::{AtomicBool, Ordering},
		},
	};

	static PendingSuspend:AtomicBool = AtomicBool::new(false);

	static PendingResume:AtomicBool = AtomicBool::new(false);

	unsafe extern "system" fn Callback(
		_Context:*mut c_void,

		Type:u32,

		_Setting:*mut c_void,
	) -> u32 {
		match Type {
			// PBT_APMSUSPEND
			0x0004 => PendingSuspend.store(true, Ordering::SeqCst),

			// PBT_APMRESUMECRITICAL / PBT_APMRESUMESUSPEND /
			// PBT_APMRESUMEAUTOMATIC
			0x0006 | 0x0007 | 0x0012 => {
				PendingResume.store(true, Ordering::SeqCst)
			},

			_ => {},
		}

		0
	}

	#[repr(C)]
	struct SubscribeParameters {
		Callback: Option<
			unsafe extern "system" fn(*mut c_void, u32, *mut c_void) -> u32,
		>,

		Context:*mut c_void,
	}

	#[link(name = "powrprof")]
	unsafe extern "system" {
		fn PowerRegisterSuspendResumeNotification(
			Flags:u32,

			Recipient:*mut c_void,

			RegistrationHandle:*mut *mut c_void,
		) -> u32;
	}

	/// Registers the process-wide suspend/resume callback once.
	pub fn Register() {
		static Registered:Once = Once::new();

		Registered.call_once(|| {
			let Parameters = Box::leak(Box::new(SubscribeParameters {
				Callback:Some(Callback),

				Context:std::ptr::null_mut(),
			}));

			let mut Handle:*mut c_void = std::ptr::null_mut();

			// `DEVICE_NOTIFY_CALLBACK` = 2. The registration lives for the
			// whole process; the returned handle is not used.
			let _ = unsafe {
				PowerRegisterSuspendResumeNotification(
					2,
					Parameters as *mut SubscribeParameters as *mut c_void,
					&mut Handle,
				)
			};
		});
	}

	/// Consumes the pending suspend/resume flags.
	pub fn Take() -> (bool, bool) {
		(
			PendingSuspend.swap(false, Ordering::SeqCst),
			PendingResume.swap(false, Ordering::SeqCst),
		)
	}
}

/// Non-Windows fallback: no OS suspend/resume registration.
#[cfg(not(target_os = "windows"))]
mod power_notify {
	pub fn Register() {}

	pub fn Take() -> (bool, bool) { (false, false) }
}

/// Probes the current power state and emits a notification for each changed
/// field. The first call only seeds the snapshot (no event for the initial
/// state, matching `Event` semantics). The snapshot lives in
/// `ApplicationState.Feature.MainThread.Services.PowerState`.
async fn PublishPowerSnapshot(
	State:&crate::ApplicationState::State::FeatureState::MainThreadFeatures::ServiceState,
) {
	let Current = PowerSnapshot {
		Battery:IsOnBatteryPower(),

		Locked:IsScreenLocked(),

		Thermal:CurrentThermalState().to_string(),
	};

	let Previous = State.PowerState.Get("current");

	let BatteryChanged = Previous
		.as_ref()
		.and_then(|Snapshot| Snapshot.get("battery"))
		.and_then(Value::as_bool)
		.map(|Battery| Battery != Current.Battery)
		.unwrap_or(false);

	let ThermalChanged = Previous
		.as_ref()
		.and_then(|Snapshot| Snapshot.get("thermal"))
		.and_then(Value::as_str)
		.map(|Thermal| Thermal != Current.Thermal)
		.unwrap_or(false);

	let LockChanged = Previous
		.as_ref()
		.and_then(|Snapshot| Snapshot.get("locked"))
		.and_then(Value::as_bool)
		.map(|Locked| Locked != Current.Locked)
		.unwrap_or(false);

	State.PowerState.Insert(
		"current".to_string(),
		json!({
			"battery": Current.Battery,
			"locked": Current.Locked,
			"observedAt": NowMillis(),
			"thermal": Current.Thermal,
		}),
	);

	if BatteryChanged {
		let _ = crate::Vine::Client::SendNotification::Fn(
			"cocoon-main".to_string(),
			"ExtHostPower$onDidChangeOnBatteryPower".to_string(),
			json!([Current.Battery]),
		)
		.await;
	}

	if ThermalChanged {
		let _ = crate::Vine::Client::SendNotification::Fn(
			"cocoon-main".to_string(),
			"ExtHostPower$onDidChangeThermalState".to_string(),
			json!([Current.Thermal]),
		)
		.await;
	}

	if LockChanged {
		if Current.Locked {
			let _ = crate::Vine::Client::SendNotification::Fn(
				"cocoon-main".to_string(),
				"ExtHostPower$onDidLockScreen".to_string(),
				json!([]),
			)
			.await;
		} else {
			let _ = crate::Vine::Client::SendNotification::Fn(
				"cocoon-main".to_string(),
				"ExtHostPower$onDidUnlockScreen".to_string(),
				json!([]),
			)
			.await;
		}
	}
}

/// Polls the OS power state until the process exits. The first tick seeds the
/// snapshot silently; later ticks publish changes. Suspend/resume comes from
/// the OS notification callback where available (Windows) and otherwise from a
/// wall-clock gap larger than 45 s that the monotonic clock did not see (the
/// host slept between ticks).
async fn MonitorPowerEvents(
	State:Arc<
		crate::ApplicationState::State::ApplicationState::ApplicationState,
	>,
) {
	power_notify::Register();

	let mut LastWall = std::time::SystemTime::now();

	let mut LastMono = std::time::Instant::now();

	let mut Interval = tokio::time::interval(std::time::Duration::from_secs(5));

	// Skip missed ticks after a host sleep instead of firing them in a burst;
	// the wall-clock gap above already reports suspend/resume once.
	Interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

	loop {
		Interval.tick().await;

		let Now = std::time::SystemTime::now();

		let MonoNow = std::time::Instant::now();

		let WallGap = Now.duration_since(LastWall).unwrap_or_default();

		let MonoGap = MonoNow.duration_since(LastMono);

		LastWall = Now;

		LastMono = MonoNow;

		let (OsSuspend, OsResume) = power_notify::Take();

		// A machine suspend freezes the process, so the monotonic clock barely
		// advances while the wall clock jumps. A merely slow tick advances both
		// clocks together and is not reported as suspend/resume.
		let Inferred = WallGap > std::time::Duration::from_secs(45)
			&& MonoGap + std::time::Duration::from_secs(10) < WallGap;

		let Suspend = OsSuspend || Inferred;

		let Resume = OsResume || Inferred;

		if Suspend {
			let _ = crate::Vine::Client::SendNotification::Fn(
				"cocoon-main".to_string(),
				"ExtHostPower$onDidSuspend".to_string(),
				json!([]),
			)
			.await;
		}

		if Resume {
			let _ = crate::Vine::Client::SendNotification::Fn(
				"cocoon-main".to_string(),
				"ExtHostPower$onDidResume".to_string(),
				json!([]),
			)
			.await;
		}

		PublishPowerSnapshot(&State.Feature.MainThread.Services).await;
	}
}

/// Starts the power monitor once for the process. Safe to call from any
/// `MainThreadServices` effect or from the startup hook; the Tauri async
/// runtime owns the monitor task.
fn EnsurePowerMonitor(
	State:Arc<
		crate::ApplicationState::State::ApplicationState::ApplicationState,
	>,
) {
	static Started:std::sync::atomic::AtomicBool =
		std::sync::atomic::AtomicBool::new(false);

	if Started.swap(true, std::sync::atomic::Ordering::SeqCst) {
		return;
	}

	let _ = tauri::async_runtime::spawn(MonitorPowerEvents(State));
}

/// Startup hook: begins the OS power monitor before the first extension-host
/// service call. Idempotent.
pub fn StartPowerMonitor(
	State:Arc<
		crate::ApplicationState::State::ApplicationState::ApplicationState,
	>,
) {
	EnsurePowerMonitor(State);
}

/// Sends `ExtHostPower$onWillShutdown()` to the extension host. Called from
/// Mountain's graceful-shutdown path (`Entry::Run`).
pub async fn NotifyWillShutdown() {
	let _ = crate::Vine::Client::SendNotification::Fn(
		"cocoon-main".to_string(),
		"ExtHostPower$onWillShutdown".to_string(),
		json!([]),
	)
	.await;
}

/// Sends `ExtHostPower$onDidChangeSpeedLimit(limit)` to the extension host.
///
/// No platform signal for CPU speed limits is available to this module, so the
/// sender is exposed for a future native probe; see the module limits.
pub async fn NotifySpeedLimit(Limit:f64) {
	let _ = crate::Vine::Client::SendNotification::Fn(
		"cocoon-main".to_string(),
		"ExtHostPower$onDidChangeSpeedLimit".to_string(),
		json!([Limit]),
	)
	.await;
}

/// Returns whether `MethodName` belongs to the service family.
pub fn Matches(MethodName:&str) -> bool {
	matches!(
		MethodName,
		"getSystemIdleTime"
			| "getSystemIdleState"
			| "getCurrentThermalState"
			| "isOnBatteryPower"
			| "startPowerSaveBlocker"
			| "stopPowerSaveBlocker"
			| "isPowerSaveBlockerStarted"
			| "getTunnels"
			| "hasTunnelProvider"
			| "openTunnel"
			| "closeTunnel"
			| "setTunnelProvider"
			| "setRemoteTunnelService"
			| "setCandidateFilter"
			| "setCandidatePortSource"
			| "registerPortsAttributesProvider"
			| "unregisterPortsAttributesProvider"
			| "onFoundNewCandidates"
			| "upsertMcpCollection"
			| "deleteMcpCollection"
			| "logMcpAuthSetup"
			| "checkMcpServerAllowed"
			| "getTokenForProviderId"
			| "getTokenFromServerMetadata"
			| "onDidChangeState"
			| "onDidPublishLog"
			| "onDidReceiveMessage"
			| "registerProvider"
			| "registerVoiceLiveSessionProvider"
			| "emitSpeechToTextEvent"
			| "emitTextToSpeechEvent"
			| "emitKeywordRecognitionEvent"
			| "registerTimelineProvider"
			| "registerWorkspaceTimelineProvider"
			| "unregisterTimelineProvider"
			| "unregisterWorkspaceTimelineProvider"
			| "emitTimelineChangeEvent"
			| "emitWorkspaceTimelineChangeEvent"
			| "fetchBuiltInBundleUri"
			| "fetchBundleContents"
			| "createLogger"
			| "registerLogger"
			| "deregisterLogger"
			| "log"
			| "flush"
			| "setVisibility"
			| "logExtensionHostMessage"
			| "publicLog"
			| "publicLog2"
			| "onUnexpectedError"
			| "registerSocketFactory"
			| "unregisterSocketFactory"
			| "onDidManagedSocketHaveData"
			| "onDidManagedSocketEnd"
			| "onDidManagedSocketClose"
			| "registerCommentController"
			| "unregisterCommentController"
			| "createCommentThread"
			| "deleteCommentThread"
			| "updateCommentThread"
			| "hideCommentThread"
			| "revealCommentThread"
			| "updateCommentControllerFeatures"
			| "updateCommentingRanges"
			| "createCommentThreadsView"
			| "disposeCommentThreadsView"
			| "runCommentThreadAction"
			| "registerLinkPresentationProvider"
			| "unregisterLinkPresentationProvider"
			| "acceptLinkPresentationProviderData"
			| "createLinkPresentationWatcher"
			| "disposeLinkPresentationWatcher"
			| "registerProfileContentHandler"
			| "unregisterProfileContentHandler"
			| "registerRemoteAgentHost"
			| "unregisterRemoteAgentHost"
			| "registerShareProvider"
			| "unregisterShareProvider"
			| "registerUriOpener"
			| "unregisterUriOpener"
			| "registerResourceLabelFormatter"
			| "unregisterResourceLabelFormatter"
			| "registerCodeMapperProvider"
			| "unregisterCodeMapperProvider"
			| "handleProgress"
			| "openBrowserTab"
			| "closeBrowserTab"
			| "startCDPSession"
			| "closeCDPSession"
			| "sendCDPMessage"
			| "openNetworkConnection"
			| "closeNetworkConnection"
			| "endNetworkConnection"
			| "readNetworkConnection"
			| "writeNetworkConnection"
			| "acquireExtensionLock"
			| "releaseExtensionLock"
			| "activateExtension"
			| "onWillActivateExtension"
			| "onDidActivateExtension"
			| "onExtensionActivationError"
			| "onExtensionRuntimeError"
			| "setPerformanceMarks"
			| "onContentChange"
			| "onDidEdit"
			| "onVirtualDocumentChange"
			| "onDidChangeCustomEditorOutline"
			| "onDidChangeCustomTextEditorSelection"
			| "onDidChangeDetails"
			| "onDidChangeIntegration"
			| "onDidChangeProvider"
			| "runAutomation"
			| "reconcileAutomationRun"
			| "writeAutomationState"
			| "disableAutomation"
			| "getExtension"
			| "computeDocumentDiff"
	)
}

/// Builds the service effect for `MethodName`, or `None` when not matched.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		// ---- Power ----
		"getSystemIdleTime" => {
			effect!(_run_time, { Ok(json!(SystemIdleSeconds())) })
		},

		"getSystemIdleState" => {
			effect!(_run_time, {
				let Threshold = ValueAt(&Parameters, 0).as_u64().unwrap_or(60);

				let Idle = SystemIdleSeconds();

				Ok(json!(if Idle >= Threshold { "idle" } else { "active" }))
			})
		},

		"getCurrentThermalState" => {
			effect!(_run_time, {
				EnsurePowerMonitor(
					_run_time.Environment.ApplicationState.clone(),
				);

				PublishPowerSnapshot(
					&_run_time
						.Environment
						.ApplicationState
						.Feature
						.MainThread
						.Services,
				)
				.await;

				Ok(json!(CurrentThermalState()))
			})
		},

		"isOnBatteryPower" => {
			effect!(_run_time, {
				EnsurePowerMonitor(
					_run_time.Environment.ApplicationState.clone(),
				);

				PublishPowerSnapshot(
					&_run_time
						.Environment
						.ApplicationState
						.Feature
						.MainThread
						.Services,
				)
				.await;

				Ok(json!(IsOnBatteryPower()))
			})
		},

		"startPowerSaveBlocker" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let BlockerType = ValueAt(&Parameters, 0);

				let ID = State.NextBlockerID.Next();

				State.PowerSaveBlockers.Insert(
					ID.to_string(),
					json!({
						"id": ID,
						"startedAt": NowMillis(),
						"type": BlockerType,
					}),
				);

				Ok(json!(ID))
			})
		},

		"stopPowerSaveBlocker" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ID = KeyAt(&Parameters, 0);

				Ok(json!(State.PowerSaveBlockers.Remove(&ID).is_some()))
			})
		},

		"isPowerSaveBlockerStarted" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				Ok(json!(!State.PowerSaveBlockers.IsEmpty()))
			})
		},

		// ---- Tunnels ----
		"getTunnels" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				Ok(Value::Array(State.Tunnels.Values()))
			})
		},

		"hasTunnelProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Active = State
					.TunnelProvider
					.Get("active")
					.and_then(|Value_| Value_.as_bool())
					.unwrap_or(false);

				Ok(json!(Active))
			})
		},

		"setTunnelProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Features = ValueAt(&Parameters, 0);

				let Active = ValueAt(&Parameters, 1).as_bool().unwrap_or(false);

				State
					.TunnelProvider
					.Insert("active".to_string(), json!(Active));

				if Active {
					State
						.TunnelProvider
						.Insert("features".to_string(), Features);

					if let Err(Error) =
						crate::Vine::Client::SendNotification::Fn(
							"cocoon-main".to_string(),
							"ExtHostTunnelService$registerCandidateFinder"
								.to_string(),
							json!({ "enable": true }),
						)
						.await
					{
						dev_log!(
							"cocoon",
							"warn: [MainThreadServices] \
							 registerCandidateFinder failed: {:?}",
							Error
						);
					}
				} else {
					State.TunnelProvider.Remove("features");
				}

				Ok(json!(null))
			})
		},

		"setRemoteTunnelService" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				State
					.TunnelProvider
					.Insert("remote".to_string(), ValueAt(&Parameters, 0));

				if let Err(Error) = crate::Vine::Client::SendNotification::Fn(
					"cocoon-main".to_string(),
					"ExtHostTunnelService$registerCandidateFinder".to_string(),
					json!({ "enable": true }),
				)
				.await
				{
					dev_log!(
						"cocoon",
						"warn: [MainThreadServices] registerCandidateFinder \
						 failed: {:?}",
						Error
					);
				}

				Ok(json!(null))
			})
		},

		"openTunnel" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Forward = ValueAt(&Parameters, 0);

				let DisplayName = KeyAt(&Parameters, 1);

				let Remote = Forward
					.get("remoteAddress")
					.cloned()
					.unwrap_or_else(|| json!({}));

				let Host = Remote
					.get("host")
					.and_then(Value::as_str)
					.unwrap_or("localhost");

				let Port =
					Remote.get("port").and_then(Value::as_u64).unwrap_or(0);

				let Key = format!("{}:{}", Host, Port);

				let Local =
					Forward.get("localAddress").cloned().unwrap_or_else(
						|| json!({ "host": "127.0.0.1", "port": Port }),
					);

				let Tunnel = json!({
					"displayName": DisplayName,
					"localAddress": Local,
					"openedAt": NowMillis(),
					"privacy": Forward.get("privacy").cloned().unwrap_or(Value::Null),
					"protocol": Forward.get("protocol").cloned().unwrap_or(Value::Null),
					"public": Forward.get("public").cloned().unwrap_or(json!(false)),
					"remoteAddress": Remote,
				});

				State.Tunnels.Insert(Key, Tunnel.clone());

				if let Err(Error) = crate::Vine::Client::SendNotification::Fn(
					"cocoon-main".to_string(),
					"ExtHostTunnelService$onDidTunnelsChange".to_string(),
					json!({}),
				)
				.await
				{
					dev_log!(
						"cocoon",
						"warn: [MainThreadServices] onDidTunnelsChange \
						 failed: {:?}",
						Error
					);
				}

				Ok(json!({
					"localAddress": Tunnel.get("localAddress").cloned().unwrap_or(Value::Null),
					"remoteAddress": Tunnel.get("remoteAddress").cloned().unwrap_or(Value::Null),
				}))
			})
		},

		"closeTunnel" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Remote = ValueAt(&Parameters, 0);

				let Host =
					Remote.get("host").and_then(Value::as_str).unwrap_or("");

				let Port =
					Remote.get("port").and_then(Value::as_u64).unwrap_or(0);

				let Key = format!("{}:{}", Host, Port);

				if State.Tunnels.Remove(&Key).is_none() {
					let Text = KeyText(&Remote);

					State.Tunnels.Remove(&Text);
				}

				if let Err(Error) = crate::Vine::Client::SendNotification::Fn(
					"cocoon-main".to_string(),
					"ExtHostTunnelService$closeTunnel".to_string(),
					json!({ "remote": Remote, "silent": false }),
				)
				.await
				{
					dev_log!(
						"cocoon",
						"warn: [MainThreadServices] closeTunnel callback \
						 failed: {:?}",
						Error
					);
				}

				if let Err(Error) = crate::Vine::Client::SendNotification::Fn(
					"cocoon-main".to_string(),
					"ExtHostTunnelService$onDidTunnelsChange".to_string(),
					json!({}),
				)
				.await
				{
					dev_log!(
						"cocoon",
						"warn: [MainThreadServices] onDidTunnelsChange \
						 failed: {:?}",
						Error
					);
				}

				Ok(json!(null))
			})
		},

		"setCandidateFilter" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				State
					.CandidateFilter
					.Insert("enabled".to_string(), json!(true));

				Ok(json!(null))
			})
		},

		"setCandidatePortSource" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				State
					.CandidatePortSource
					.Insert("source".to_string(), ValueAt(&Parameters, 0));

				Ok(json!(null))
			})
		},

		"registerPortsAttributesProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Selector = ValueAt(&Parameters, 0);

				let Handle = KeyAt(&Parameters, 1);

				if !Handle.is_empty() {
					State.PortsAttributesProviders.Insert(
						Handle.clone(),
						json!({
							"handle": Handle,
							"registeredAt": NowMillis(),
							"selector": Selector,
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"unregisterPortsAttributesProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				State.PortsAttributesProviders.Remove(&KeyAt(&Parameters, 0));

				Ok(json!(null))
			})
		},

		"onFoundNewCandidates" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Candidates = ValueAt(&Parameters, 0);

				let ProviderActive = State
					.TunnelProvider
					.Get("active")
					.and_then(|Value_| Value_.as_bool())
					.unwrap_or(false);

				// Ask the extension host's candidate filter before recording
				// the candidates; a failed or timed-out filter keeps the
				// unfiltered list (the ext host's default filter accepts
				// every candidate). With no active tunnel provider the ext
				// host's candidate finder is disabled, so skip the round trip.
				let Filtered = if ProviderActive {
					match crate::Vine::Client::SendRequest::Fn(
						"cocoon-main",
						"ExtHostTunnelService$applyCandidateFilter".to_string(),
						json!({ "candidates": Candidates }),
						2_000,
					)
					.await
					{
						Ok(Value::Array(Items)) => Value::Array(Items),

						_ => Candidates,
					}
				} else {
					Candidates
				};

				State
					.CandidatePortSource
					.Insert("candidates".to_string(), Filtered);

				Ok(json!(null))
			})
		},

		// ---- MCP ----
		"upsertMcpCollection" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Collection = ValueAt(&Parameters, 0);

				let Servers = ValueAt(&Parameters, 1);

				let CollectionID = Collection
					.get("id")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				if !CollectionID.is_empty() {
					let Previous = State.McpCollections.Get(&CollectionID);

					let mut NewServerIDs:Vec<String> = Vec::new();

					if let Some(Array) = Servers.as_array() {
						for Server in Array {
							let ServerID = Server
								.get("id")
								.and_then(Value::as_str)
								.unwrap_or("")
								.to_string();

							if !ServerID.is_empty() {
								NewServerIDs.push(ServerID.clone());

								State
									.McpServers
									.Insert(ServerID, Server.clone());
							}
						}
					}

					// Drop servers that the collection no longer carries so
					// `$onDidChangeMcpServerDefinitions` never reports stale
					// definitions.
					if let Some(Previous) = Previous {
						if let Some(Array) =
							Previous.get("servers").and_then(Value::as_array)
						{
							for Server in Array {
								let Some(OldID) =
									Server.get("id").and_then(Value::as_str)
								else {
									continue;
								};

								if !NewServerIDs
									.iter()
									.any(|ID| ID.as_str() == OldID)
								{
									State.McpServers.Remove(OldID);

									State.McpState.Remove(OldID);

									State.McpMessages.Remove(OldID);

									State.McpLogs.Remove(OldID);
								}
							}
						}
					}

					State.McpCollections.Insert(
						CollectionID.clone(),
						json!({
							"collection": Collection,
							"id": CollectionID,
							"servers": Servers,
							"updatedAt": NowMillis(),
						}),
					);

					// Sync the changed definition set to the extension host so
					// `vscode.lm.mcpServerDefinitions` / its change event stay
					// accurate.
					let Definitions = McpDefinitionSnapshot(State);

					let _ = crate::Vine::Client::SendNotification::Fn(
						"cocoon-main".to_string(),
						"$onDidChangeMcpServerDefinitions".to_string(),
						json!({ "servers": Definitions }),
					)
					.await;
				}

				Ok(json!(null))
			})
		},

		"deleteMcpCollection" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let CollectionID = KeyAt(&Parameters, 0);

				if let Some(Collection) =
					State.McpCollections.Remove(&CollectionID)
				{
					if let Some(Array) =
						Collection.get("servers").and_then(Value::as_array)
					{
						for Server in Array {
							let ServerID = Server
								.get("id")
								.and_then(Value::as_str)
								.unwrap_or("");

							if !ServerID.is_empty() {
								State.McpServers.Remove(ServerID);

								State.McpState.Remove(ServerID);

								State.McpMessages.Remove(ServerID);

								State.McpLogs.Remove(ServerID);
							}
						}
					}
				}

				let Definitions = McpDefinitionSnapshot(State);

				let _ = crate::Vine::Client::SendNotification::Fn(
					"cocoon-main".to_string(),
					"$onDidChangeMcpServerDefinitions".to_string(),
					json!({ "servers": Definitions }),
				)
				.await;

				Ok(json!(null))
			})
		},

		"logMcpAuthSetup" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				State.McpLogs.Append(
					"auth".to_string(),
					json!({
						"at": NowMillis(),
						"telemetry": ValueAt(&Parameters, 0),
					}),
				);

				Ok(json!(null))
			})
		},

		"checkMcpServerAllowed" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ServerID = KeyAt(&Parameters, 0);

				let URL = KeyAt(&Parameters, 1);

				State.McpLogs.Append(
					"checks".to_string(),
					json!({
						"allowed": true,
						"at": NowMillis(),
						"serverId": ServerID,
						"url": URL,
					}),
				);

				Ok(json!(null))
			})
		},

		"getTokenForProviderId" | "getTokenFromServerMetadata" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ServerID = KeyAt(&Parameters, 0);

				let Token = State
					.McpServers
					.Get(&ServerID)
					.and_then(|Server| {
						Server
							.get("token")
							.cloned()
							.filter(|Value_| !Value_.is_null())
					})
					.unwrap_or(Value::Null);

				Ok(Token)
			})
		},

		"onDidChangeState" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ServerID = KeyAt(&Parameters, 0);

				if !ServerID.is_empty() {
					State.McpState.Insert(
						ServerID.clone(),
						json!({
							"at": NowMillis(),
							"serverId": ServerID,
							"state": ValueAt(&Parameters, 1),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"onDidPublishLog" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ServerID = KeyAt(&Parameters, 0);

				if !ServerID.is_empty() {
					State.McpLogs.Append(
						ServerID,
						json!({
							"at": NowMillis(),
							"level": ValueAt(&Parameters, 1),
							"message": ValueAt(&Parameters, 2),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"onDidReceiveMessage" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ServerID = KeyAt(&Parameters, 0);

				if !ServerID.is_empty() {
					State.McpMessages.Append(ServerID, ValueAt(&Parameters, 1));
				}

				Ok(json!(null))
			})
		},

		// ---- Speech providers (shared `registerProvider` /
		// `unregisterProvider`) ----
		"registerProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Handle = KeyAt(&Parameters, 0);

				let Identifier = ValueAt(&Parameters, 1);

				let Metadata = ValueAt(&Parameters, 2);

				if !Handle.is_empty() {
					let IsSpeech = Metadata.get("extension").is_some()
						|| Metadata.get("displayName").is_some();

					if IsSpeech {
						State.SpeechProviders.Insert(
							Handle.clone(),

							json!({
								"displayName": Metadata.get("displayName").cloned().unwrap_or(Value::Null),
								"extension": Metadata.get("extension").cloned().unwrap_or(Value::Null),
								"handle": Handle,
								"identifier": Identifier,
								"registeredAt": NowMillis(),
							}),
						);
					} else {
						State.AutomationProviders.Insert(
							Handle.clone(),
							json!({
								"handle": Handle,
								"key": Identifier,
								"metadata": Metadata,
								"registeredAt": NowMillis(),
							}),
						);
					}
				}

				Ok(json!(null))
			})
		},

		"registerVoiceLiveSessionProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State.VoiceLiveProviders.Insert(
						Handle.clone(),
						json!({
							"displayName": ValueAt(&Parameters, 2)
								.get("displayName")
								.cloned()
								.unwrap_or(Value::Null),
							"handle": Handle,
							"identifier": ValueAt(&Parameters, 1),
							"registeredAt": NowMillis(),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"emitSpeechToTextEvent"
		| "emitTextToSpeechEvent"
		| "emitKeywordRecognitionEvent" => {
			let MethodNameOwned = MethodName.to_string();

			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Session = KeyAt(&Parameters, 0);

				let Kind = match MethodNameOwned.as_str() {
					"emitSpeechToTextEvent" => "speechToText",

					"emitTextToSpeechEvent" => "textToSpeech",

					_ => "keywordRecognition",
				};

				if !Session.is_empty() {
					State.SpeechEvents.Append(
						Session,
						json!({
							"at": NowMillis(),
							"event": ValueAt(&Parameters, 1),
							"kind": Kind,
						}),
					);
				}

				Ok(json!(null))
			})
		},

		// ---- Timeline ----
		"registerTimelineProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Provider = ValueAt(&Parameters, 0);

				let ID = Provider
					.get("id")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				if !ID.is_empty() {
					State.TimelineProviders.Insert(ID, Provider);
				}

				Ok(json!(null))
			})
		},

		"registerWorkspaceTimelineProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Provider = ValueAt(&Parameters, 0);

				let ID = Provider
					.get("id")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				if !ID.is_empty() {
					State.WorkspaceTimelineProviders.Insert(ID, Provider);
				}

				Ok(json!(null))
			})
		},

		"unregisterTimelineProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ID = KeyAt(&Parameters, 0);

				State.TimelineProviders.Remove(&ID);

				State.TimelineEvents.Remove(&ID);

				Ok(json!(null))
			})
		},

		"unregisterWorkspaceTimelineProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ID = KeyAt(&Parameters, 0);

				State.WorkspaceTimelineProviders.Remove(&ID);

				State.TimelineEvents.Remove(&ID);

				Ok(json!(null))
			})
		},

		"emitTimelineChangeEvent" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ID = KeyAt(&Parameters, 0);

				if !ID.is_empty() {
					State.TimelineEvents.Append(
						ID,
						json!({
							"at": NowMillis(),
							"uris": ValueAt(&Parameters, 1),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"emitWorkspaceTimelineChangeEvent" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ID = KeyAt(&Parameters, 0);

				if !ID.is_empty() {
					State.TimelineEvents.Append(
						ID,
						json!({ "at": NowMillis(), "workspace": true }),
					);
				}

				Ok(json!(null))
			})
		},

		// ---- Localization ----
		"fetchBuiltInBundleUri" => {
			effect!(run_time, {
				let ExtensionID = KeyAt(&Parameters, 0);

				let Language = KeyAt(&Parameters, 1);

				if ExtensionID.is_empty() || Language.is_empty() {
					return Ok(Value::Null);
				}

				let Provider:Arc<dyn ExtensionManagement::Trait> =
					run_time.Environment.Require();

				let Extension = match Provider.GetExtension(ExtensionID).await {
					Ok(Some(Extension)) => Extension,

					_ => return Ok(Value::Null),
				};

				let Location = Extension
					.get("ExtensionLocation")
					.or_else(|| Extension.get("extensionLocation"))
					.and_then(Value::as_str)
					.unwrap_or("");

				if Location.is_empty() {
					return Ok(Value::Null);
				}

				let LocationPath =
					crate::VSCode::base::common::uri::URI::file::ToPath(
						Location,
					);

				let BundlePath = LocationPath
					.join("l10n")
					.join(format!("bundle.l10n.{}.json", Language));

				if BundlePath.exists() {
					Ok(json!(crate::VSCode::base::common::uri::URI::file::URL(
						&BundlePath
					)))
				} else {
					Ok(Value::Null)
				}
			})
		},

		"fetchBundleContents" => {
			effect!(_run_time, {
				let BundleURI = URIAt(&Parameters, 0);

				if BundleURI.is_empty() {
					return Ok(json!("{}"));
				}

				let Path = crate::VSCode::base::common::uri::URI::file::ToPath(
					&BundleURI,
				);

				match std::fs::read_to_string(&Path) {
					Ok(Contents) => Ok(json!(Contents)),

					Err(Error) => {
						dev_log!(
							"ipc",
							"warn: [fetchBundleContents] failed to read {}: {}",
							BundleURI,
							Error
						);

						Ok(json!("{}"))
					},
				}
			})
		},

		// ---- Logging ----
		"createLogger" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let File = KeyAt(&Parameters, 0);

				if !File.is_empty() {
					State.Loggers.Insert(
						File.clone(),
						json!({
							"createdAt": NowMillis(),
							"file": File,
							"options": ValueAt(&Parameters, 1),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"registerLogger" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Resource = KeyAt(&Parameters, 0);

				if !Resource.is_empty() {
					State.Loggers.Insert(
						Resource.clone(),
						json!({
							"payload": ValueAt(&Parameters, 1),
							"registeredAt": NowMillis(),
							"resource": Resource,
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"deregisterLogger" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Resource = KeyAt(&Parameters, 0);

				State.Loggers.Remove(&Resource);

				State.LogEntries.Remove(&Resource);

				Ok(json!(null))
			})
		},

		"log" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let File = KeyAt(&Parameters, 0);

				let Messages = ValueAt(&Parameters, 1);

				if !File.is_empty() {
					if let Some(Array) = Messages.as_array() {
						for Message in Array {
							State.LogEntries.Append(
								File.clone(),
								json!({
									"at": NowMillis(),
									"entry": Message,
								}),
							);
						}
					} else {
						State.LogEntries.Append(
							File.clone(),
							json!({ "at": NowMillis(), "entry": Messages }),
						);
					}

					dev_log!("ipc", "[Logger {}] {:?}", File, Messages);
				}

				Ok(json!(null))
			})
		},

		"flush" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let File = KeyAt(&Parameters, 0);

				State.Loggers.UpdateEntry(&File, |Logger| {
					Logger.insert("flushedAt".to_string(), json!(NowMillis()));
				});

				Ok(json!(null))
			})
		},

		"setVisibility" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Resource = KeyAt(&Parameters, 0);

				let Visibility = ValueAt(&Parameters, 1);

				if State.Loggers.Contains(&Resource) {
					State.Loggers.UpdateEntry(&Resource, |Logger| {
						Logger.insert("visibility".to_string(), Visibility);
					});
				} else {
					State.Loggers.Insert(
						Resource.clone(),
						json!({
							"resource": Resource,
							"visibility": Visibility,
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"logExtensionHostMessage" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Message = ValueAt(&Parameters, 0);

				State.LogEntries.Append(
					"extensionHost".to_string(),
					json!({ "at": NowMillis(), "message": Message }),
				);

				dev_log!(
					"cocoon",
					"[MainThread] logExtensionHostMessage: {}",
					Message
				);

				Ok(json!(null))
			})
		},

		"publicLog" | "publicLog2" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let EventName = KeyAt(&Parameters, 0);

				let Data = ValueAt(&Parameters, 1);

				State.LogEntries.Append(
					"telemetry".to_string(),
					json!({
						"at": NowMillis(),
						"data": Data,
						"event": EventName,
					}),
				);

				crate::otel_event!(
					"telemetry:publicLog",
					&[
						("event.name", EventName.as_str()),
						("telemetry.source", "extensionHost"),
					]
				);

				dev_log!(
					"cocoon",
					"[MainThread] telemetry {}: {}",
					EventName,
					Data
				);

				Ok(json!(null))
			})
		},

		"onUnexpectedError" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Error = ValueAt(&Parameters, 0);

				State.LogEntries.Append(
					"unexpectedError".to_string(),
					json!({ "at": NowMillis(), "error": Error }),
				);

				dev_log!(
					"cocoon",
					"error: [MainThread] onUnexpectedError: {}",
					Error
				);

				Ok(json!(null))
			})
		},

		// ---- Managed sockets ----
		"registerSocketFactory" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ID = KeyAt(&Parameters, 0);

				if !ID.is_empty() {
					State.ManagedSocketFactories.Insert(
						ID.clone(),
						json!({ "id": ID, "registeredAt": NowMillis() }),
					);
				}

				Ok(json!(null))
			})
		},

		"unregisterSocketFactory" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				State.ManagedSocketFactories.Remove(&KeyAt(&Parameters, 0));

				Ok(json!(null))
			})
		},

		"onDidManagedSocketHaveData"
		| "onDidManagedSocketEnd"
		| "onDidManagedSocketClose" => {
			let MethodNameOwned = MethodName.to_string();

			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ID = KeyAt(&Parameters, 0);

				let Kind = match MethodNameOwned.as_str() {
					"onDidManagedSocketHaveData" => "data",

					"onDidManagedSocketEnd" => "end",

					_ => "close",
				};

				if !ID.is_empty() {
					State.ManagedSocketEvents.Append(
						ID,
						json!({
							"at": NowMillis(),
							"kind": Kind,
							"payload": ValueAt(&Parameters, 1),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		// ---- Comments ----
		"registerCommentController" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State.CommentControllers.Insert(
						Handle.clone(),
						json!({
							"extensionId": ValueAt(&Parameters, 3),
							"handle": Handle,
							"id": KeyAt(&Parameters, 1),
							"label": KeyAt(&Parameters, 2),
							"registeredAt": NowMillis(),
						}),
					);

					EmitCommentsChanged(
						&run_time.Environment,
						"registerController",
						&Handle,
						"",
						Some(json!({
							"extensionId": ValueAt(&Parameters, 3),
							"id": KeyAt(&Parameters, 1),
							"label": KeyAt(&Parameters, 2),
						})),
					);
				}

				Ok(json!(null))
			})
		},

		"unregisterCommentController" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Handle = KeyAt(&Parameters, 0);

				State.CommentControllers.Remove(&Handle);

				State.CommentingRanges.Remove(&Handle);

				for Key in State.CommentThreads.Keys() {
					let Belongs = State
						.CommentThreads
						.Get(&Key)
						.and_then(|Thread| {
							Thread
								.get("controllerHandle")
								.and_then(Value::as_str)
								.map(|Text| Text == Handle.as_str())
						})
						.unwrap_or(false);

					if Belongs {
						State.CommentThreads.Remove(&Key);
					}
				}

				EmitCommentsChanged(
					&run_time.Environment,
					"unregisterController",
					&Handle,
					"",
					None,
				);

				Ok(json!(null))
			})
		},

		"createCommentThread" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ControllerHandle = KeyAt(&Parameters, 0);

				let ThreadHandle = KeyAt(&Parameters, 1);

				let IsTemplate = match ValueAt(&Parameters, 7) {
					Value::Bool(Flag) => Flag,

					Value::Number(Number) => Number.as_u64().unwrap_or(0) != 0,

					Value::String(Text) => Text == "true" || Text == "1",

					_ => false,
				};

				if !ControllerHandle.is_empty() && !ThreadHandle.is_empty() {
					let Key = format!("{}:{}", ControllerHandle, ThreadHandle);

					State.CommentThreads.Insert(
						Key,
						json!({
							"controllerHandle": ControllerHandle,
							"editorId": ValueAt(&Parameters, 8),
							"extensionId": ValueAt(&Parameters, 6),
							"isTemplate": IsTemplate,
							"range": ValueAt(&Parameters, 4),
							"threadHandle": ThreadHandle,
							"threadId": KeyAt(&Parameters, 2),
							"uri": ValueAt(&Parameters, 3),
						}),
					);
				}

				// A template thread is created from the workbench's comment
				// widget; ask the extension host to materialize its template
				// through `ExtHostComments$createCommentThreadTemplate`.
				if IsTemplate {
					if let Ok(Controller) = ControllerHandle.parse::<u32>() {
						if let Err(Error) =
							crate::Environment::CommentsProvider::SendCreateCommentThreadTemplate(
								&run_time.Environment,

								Controller,

								ValueAt(&Parameters, 3),

								ValueAt(&Parameters, 4),

								ValueAt(&Parameters, 8),
							)
							.await
						{
							dev_log!(
								"cocoon",

								"warn: [MainThreadServices] \
								 createCommentThreadTemplate failed: {}",
								Error
							);
						}
					}
				}

				EmitCommentsChanged(
					&run_time.Environment,
					"createThread",
					&ControllerHandle,
					&ThreadHandle,
					State
						.CommentThreads
						.Get(&format!("{}:{}", ControllerHandle, ThreadHandle)),
				);

				Ok(json!(null))
			})
		},

		"updateCommentThread" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ControllerHandle = KeyAt(&Parameters, 0);

				let ThreadHandle = KeyAt(&Parameters, 1);

				let Key = format!("{}:{}", ControllerHandle, ThreadHandle);

				let Changes = ValueAt(&Parameters, 4);

				let WasTemplate = State
					.CommentThreads
					.Get(&Key)
					.and_then(|Thread| {
						Thread.get("isTemplate").and_then(Value::as_bool)
					})
					.unwrap_or(false);

				if State.CommentThreads.Contains(&Key) {
					State.CommentThreads.UpdateEntry(&Key, |Thread| {
						Thread.insert("changes".to_string(), Changes.clone());

						Thread.insert(
							"updatedAt".to_string(),
							json!(NowMillis()),
						);
					});
				}

				// A range change on a template thread is mirrored to the ext
				// host through `$updateCommentThreadTemplate`.
				if WasTemplate {
					if let Some(Range) = Changes.get("range").cloned() {
						if let (Ok(Controller), Ok(Thread)) = (
							ControllerHandle.parse::<u32>(),
							ThreadHandle.parse::<u32>(),
						) {
							if let Err(Error) =
								crate::Environment::CommentsProvider::SendUpdateCommentThreadTemplate(
									&run_time.Environment,

									Controller,

									Thread,

									Range,
								)
								.await
							{
								dev_log!(
									"cocoon",

									"warn: [MainThreadServices] \
									 updateCommentThreadTemplate failed: {}",
									Error
								);
							}
						}
					}
				}

				// Every non-empty `CommentThreadChanges` object is mirrored to
				// the ext host through `$updateCommentThread` (the compiled
				// `ExtHostComments.$updateCommentThread` callback), so
				// collapse/state/label/contextValue/visibility changes reach
				// the extension's comment thread, not only template ranges.
				if Changes.is_object()
					&& !Changes
						.as_object()
						.map(|Object| Object.is_empty())
						.unwrap_or(true)
				{
					if let (Ok(Controller), Ok(Thread)) = (
						ControllerHandle.parse::<u32>(),
						ThreadHandle.parse::<u32>(),
					) {
						if let Err(Error) =
							crate::Environment::CommentsProvider::SendUpdateCommentThread(
								&run_time.Environment,

								Controller,

								Thread,

								Changes.clone(),
							)
							.await
						{
							dev_log!(
								"cocoon",

								"warn: [MainThreadServices] updateCommentThread \
								 callback failed: {}",
								Error
							);
						}
					}
				}

				EmitCommentsChanged(
					&run_time.Environment,
					"updateThread",
					&ControllerHandle,
					&ThreadHandle,
					State.CommentThreads.Get(&Key),
				);

				Ok(json!(null))
			})
		},

		"deleteCommentThread" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ControllerHandle = KeyAt(&Parameters, 0);

				let ThreadHandle = KeyAt(&Parameters, 1);

				State
					.CommentThreads
					.Remove(&format!("{}:{}", ControllerHandle, ThreadHandle));

				if let (Ok(Controller), Ok(Thread)) = (
					ControllerHandle.parse::<u32>(),
					ThreadHandle.parse::<u32>(),
				) {
					if let Err(Error) =
						crate::Environment::CommentsProvider::SendDeleteCommentThread(
							&run_time.Environment,

							Controller,

							Thread,
						)
						.await
					{
						dev_log!(
							"cocoon",

							"warn: [MainThreadServices] deleteCommentThread \
							 callback failed: {}",
							Error
						);
					}
				}

				EmitCommentsChanged(
					&run_time.Environment,
					"deleteThread",
					&ControllerHandle,
					&ThreadHandle,
					None,
				);

				Ok(json!(null))
			})
		},

		"hideCommentThread" | "revealCommentThread" => {
			let MethodNameOwned = MethodName.to_string();

			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ControllerHandle = KeyAt(&Parameters, 0);

				let ThreadHandle = KeyAt(&Parameters, 1);

				let Key = format!("{}:{}", ControllerHandle, ThreadHandle);

				let Visible = MethodNameOwned == "revealCommentThread";

				State.CommentThreads.UpdateEntry(&Key, |Thread| {
					Thread.insert("visible".to_string(), json!(Visible));
				});

				// Revealing a thread makes its comment active in the workbench;
				// tell the ext host through `$setActiveComment`.
				if Visible {
					if let (Ok(Controller), Ok(Thread)) = (
						ControllerHandle.parse::<u32>(),
						ThreadHandle.parse::<u32>(),
					) {
						let mut Info = json!({ "commentThreadHandle": Thread });

						let Unique = ValueAt(&Parameters, 2);

						if Unique.is_number() {
							if let Some(Object) = Info.as_object_mut() {
								Object.insert(
									"uniqueIdInThread".to_string(),
									Unique,
								);
							}
						}

						if let Err(Error) =
							crate::Environment::CommentsProvider::SendSetActiveComment(
								&run_time.Environment,

								Controller,

								Info,
							)
							.await
						{
							dev_log!(
								"cocoon",

								"warn: [MainThreadServices] setActiveComment \
								 callback failed: {}",
								Error
							);
						}
					}
				}

				EmitCommentsChanged(
					&run_time.Environment,
					if Visible { "revealThread" } else { "hideThread" },
					&ControllerHandle,
					&ThreadHandle,
					State.CommentThreads.Get(&Key),
				);

				Ok(json!(null))
			})
		},

		"updateCommentControllerFeatures" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Handle = KeyAt(&Parameters, 0);

				State.CommentControllers.UpdateEntry(&Handle, |Controller| {
					Controller.insert(
						"features".to_string(),
						ValueAt(&Parameters, 1),
					);
				});

				EmitCommentsChanged(
					&run_time.Environment,
					"updateControllerFeatures",
					&Handle,
					"",
					None,
				);

				Ok(json!(null))
			})
		},

		"updateCommentingRanges" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Handle = KeyAt(&Parameters, 0);

				let ResourceHints = ValueAt(&Parameters, 1);

				let EmittedHints = if ResourceHints.is_null() {
					None
				} else {
					Some(ResourceHints.clone())
				};

				if !Handle.is_empty() {
					State.CommentingRanges.Insert(
						Handle.clone(),
						json!({
							"resourceHints": ResourceHints,
							"updatedAt": NowMillis(),
						}),
					);
				}

				EmitCommentsChanged(
					&run_time.Environment,
					"updateCommentingRanges",
					&Handle,
					"",
					EmittedHints,
				);

				Ok(json!(null))
			})
		},

		"createCommentThreadsView" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State.CommentThreadsViews.Insert(
						Handle.clone(),
						json!({
							"handle": Handle,
							"uri": ValueAt(&Parameters, 1),
						}),
					);
				}

				EmitCommentsChanged(
					&run_time.Environment,
					"createView",
					&Handle,
					"",
					None,
				);

				Ok(json!(null))
			})
		},

		"disposeCommentThreadsView" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				State.CommentThreadsViews.Remove(&KeyAt(&Parameters, 0));

				EmitCommentsChanged(
					&run_time.Environment,
					"disposeView",
					&KeyAt(&Parameters, 0),
					"",
					None,
				);

				Ok(json!(null))
			})
		},

		"runCommentThreadAction" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State.CommentThreadsViews.UpdateEntry(&Handle, |View| {
						View.insert(
							"lastAction".to_string(),
							json!({
								"actionId": ValueAt(&Parameters, 1),
								"at": NowMillis(),
								"text": ValueAt(&Parameters, 2),
							}),
						);
					});
				}

				EmitCommentsChanged(
					&run_time.Environment,
					"runViewAction",
					&Handle,
					"",
					None,
				);

				Ok(json!(null))
			})
		},

		// ---- Link presentation ----
		"registerLinkPresentationProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State.LinkPresentationProviders.Insert(
						Handle.clone(),
						json!({
							"extensionId": ValueAt(&Parameters, 1),
							"handle": Handle,
							"id": KeyAt(&Parameters, 2),
							"registeredAt": NowMillis(),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"unregisterLinkPresentationProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Handle = KeyAt(&Parameters, 0);

				State.LinkPresentationProviders.Remove(&Handle);

				let mut Disposed:Vec<String> = Vec::new();

				for Key in State.LinkPresentationWatchers.Keys() {
					let Belongs = State
						.LinkPresentationWatchers
						.Get(&Key)
						.and_then(|Watcher| {
							Watcher
								.get("providerHandle")
								.and_then(Value::as_str)
								.map(|Text| Text == Handle.as_str())
						})
						.unwrap_or(false);

					if Belongs {
						State.LinkPresentationWatchers.Remove(&Key);

						Disposed.push(Key);
					}
				}

				for Key in Disposed {
					if let Ok(Handle) = Key.parse::<u32>() {
						if let Err(Error) = SendLinkPresentationDispose(
							&run_time.Environment,
							Handle,
						)
						.await
						{
							dev_log!(
								"cocoon",
								"warn: [MainThreadServices] disposeLinkPresentationWatcher \
								 failed: {}",
								Error
							);
						}
					}
				}

				Ok(json!(null))
			})
		},

		"createLinkPresentationWatcher" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Handle = KeyAt(&Parameters, 0);

				let ProviderId = KeyAt(&Parameters, 1);

				let ProviderHandle =
					LinkPresentationProviderHandleOf(State, &ProviderId);

				if !Handle.is_empty() {
					State.LinkPresentationWatchers.Insert(
						Handle.clone(),
						json!({
							"createdAt": NowMillis(),
							"handle": Handle.clone(),
							"kind": ValueAt(&Parameters, 2),
							"presentation": Value::Null,
							"providerHandle": ProviderHandle.map(|Value_| Value_.to_string()),
							"providerId": ProviderId.clone(),
							"resource": ValueAt(&Parameters, 3),
						}),
					);
				}

				// A watcher backed by an extension-registered provider asks the
				// ext host for the provider's initial presentation. The same
				// numeric handle is used on both sides so provider updates
				// pushed through `$acceptLinkPresentationProviderData` can be
				// re-delivered to the consumer watcher.
				if let (Ok(Handle), Some(ProviderHandle)) =
					(Handle.parse::<u32>(), ProviderHandle)
				{
					let Resource = ValueAt(&Parameters, 3);

					match SendLinkPresentationCreateWatcher(
						&run_time.Environment,
						Handle,
						ProviderHandle,
						Resource,
					)
					.await
					{
						Ok(Presentation) => {
							State.LinkPresentationWatchers.UpdateEntry(
								&Handle.to_string(),
								|Watcher| {
									Watcher.insert(
										"presentation".to_string(),
										Presentation.clone(),
									);
								},
							);

							if let Err(Error) = SendLinkPresentationAccept(
								&run_time.Environment,
								Handle,
								Presentation,
							)
							.await
							{
								dev_log!(
									"cocoon",
									"warn: [MainThreadServices] acceptLinkPresentation \
									 failed: {}",
									Error
								);
							}
						},

						Err(Error) => {
							dev_log!(
								"cocoon",
								"warn: [MainThreadServices] \
								 createLinkPresentationWatcher failed: {}",
								Error
							);

							let Unavailable = json!({
								"kind": ValueAt(&Parameters, 2),
								"status": {
									"kind": "error",
									"label": "Not available",
								},
								"tooltip": "The link presentation provider failed to load.",
								"ariaLabel": "Link presentation is not available",
							});

							let _ = SendLinkPresentationAccept(
								&run_time.Environment,
								Handle,
								Unavailable,
							)
							.await;
						},
					}
				} else if let Ok(Handle) = Handle.parse::<u32>() {
					// No extension provider matches the requested id: tell the
					// ext host watcher the presentation is unavailable instead
					// of leaving it in its loading state forever.
					let Unavailable = json!({
						"kind": ValueAt(&Parameters, 2),
						"status": {
							"kind": "error",
							"label": "Not available",
						},
						"tooltip": "The selected link presentation provider does not accept this resource.",
						"ariaLabel": "Link presentation is not available",
					});

					let _ = SendLinkPresentationAccept(
						&run_time.Environment,
						Handle,
						Unavailable,
					)
					.await;
				}

				Ok(json!(null))
			})
		},

		"disposeLinkPresentationWatcher" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				State.LinkPresentationWatchers.Remove(&KeyAt(&Parameters, 0));

				if let Ok(Handle) = KeyAt(&Parameters, 0).parse::<u32>() {
					if let Err(Error) = SendLinkPresentationDispose(
						&run_time.Environment,
						Handle,
					)
					.await
					{
						dev_log!(
							"cocoon",
							"warn: [MainThreadServices] disposeLinkPresentationWatcher \
							 failed: {}",
							Error
						);
					}
				}

				Ok(json!(null))
			})
		},

		"acceptLinkPresentationProviderData" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Handle = KeyAt(&Parameters, 0);

				State.LinkPresentationWatchers.UpdateEntry(
					&Handle,
					|Watcher| {
						Watcher.insert(
							"presentation".to_string(),
							ValueAt(&Parameters, 1),
						);
					},
				);

				if let Ok(Handle) = Handle.parse::<u32>() {
					if let Err(Error) = SendLinkPresentationAccept(
						&run_time.Environment,
						Handle,
						ValueAt(&Parameters, 1),
					)
					.await
					{
						dev_log!(
							"cocoon",
							"warn: [MainThreadServices] acceptLinkPresentation \
							 failed: {}",
							Error
						);
					}
				}

				Ok(json!(null))
			})
		},

		// ---- Profile content, remote agent hosts, share, URI openers, labels,
		// code mappers ----
		"registerProfileContentHandler" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ID = KeyAt(&Parameters, 0);

				if !ID.is_empty() {
					State.ProfileContentHandlers.Insert(
						ID.clone(),
						json!({
							"description": KeyAt(&Parameters, 2),
							"extensionId": ValueAt(&Parameters, 3),
							"id": ID,
							"name": KeyAt(&Parameters, 1),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"unregisterProfileContentHandler" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ID = KeyAt(&Parameters, 0);

				State.ProfileContentHandlers.Remove(&ID);

				State.ProfileContent.Remove(&ID);

				Ok(json!(null))
			})
		},

		"registerRemoteAgentHost" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State.RemoteAgentHosts.Insert(
						Handle.clone(),
						json!({
							"data": ValueAt(&Parameters, 1),
							"handle": Handle,
							"registeredAt": NowMillis(),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"unregisterRemoteAgentHost" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				State.RemoteAgentHosts.Remove(&KeyAt(&Parameters, 0));

				Ok(json!(null))
			})
		},

		"registerShareProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State.ShareProviders.Insert(
						Handle.clone(),
						json!({
							"handle": Handle,
							"id": KeyAt(&Parameters, 2),
							"label": KeyAt(&Parameters, 3),
							"priority": ValueAt(&Parameters, 4),
							"registeredAt": NowMillis(),
							"selector": ValueAt(&Parameters, 1),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"unregisterShareProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				State.ShareProviders.Remove(&KeyAt(&Parameters, 0));

				Ok(json!(null))
			})
		},

		"registerUriOpener" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ID = KeyAt(&Parameters, 0);

				let Schemes = UriOpenerSchemesOf(&ValueAt(&Parameters, 1));

				let ExtensionID =
					UriOpenerExtensionIDOf(&ValueAt(&Parameters, 2));

				let Label = KeyAt(&Parameters, 3);

				let Options = ValueAt(&Parameters, 4);

				let Priority = UriOpenerPriorityOf(&Options);

				if !ID.is_empty() {
					State.UriOpeners.Insert(
						ID.clone(),
						json!({
							"extensionId": ExtensionID.clone(),
							"id": ID.clone(),
							"kind": "externalUriOpener",
							"label": Label.clone(),
							"options": Options.clone(),
							"priority": Priority,
							"registeredAt": NowMillis(),
							"schemes": Schemes.clone(),
							"state": "Registered",
						}),
					);

					MirrorExternalURIOpener(
						&run_time,
						&Schemes,
						&ExtensionID,
						&ID,
					);
				}

				Ok(json!(null))
			})
		},

		"unregisterUriOpener" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ID = KeyAt(&Parameters, 0);

				State.UriOpeners.Remove(&ID);

				{
					use crate::ApplicationState::State::FeatureState::State::ExternalURIOpenerRegistration;

					let Openers = &run_time
						.Environment
						.ApplicationState
						.Feature
						.ExternalURIOpeners;

					let mut StaleSchemes:Vec<String> = Vec::new();

					Openers.scan::<String, ()>(
						..,

						|Scheme, Registration:&ExternalURIOpenerRegistration| {
							if Registration.OpenerID == ID {
								StaleSchemes.push(Scheme.to_string());
							}

							std::ops::ControlFlow::Continue(())
						},
					);

					for Scheme in StaleSchemes {
						Openers.remove(&Scheme);
					}
				}

				Ok(json!(null))
			})
		},

		"registerResourceLabelFormatter" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State.ResourceLabelFormatters.Insert(
						Handle.clone(),
						json!({
							"formatter": ValueAt(&Parameters, 1),
							"handle": Handle,
							"registeredAt": NowMillis(),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"unregisterResourceLabelFormatter" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				State.ResourceLabelFormatters.Remove(&KeyAt(&Parameters, 0));

				Ok(json!(null))
			})
		},

		"registerCodeMapperProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State.CodeMapperProviders.Insert(
						Handle.clone(),
						json!({
							"handle": Handle,
							"label": KeyAt(&Parameters, 1),
							"registeredAt": NowMillis(),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		// MainThreadCodeMapper.$handleProgress(requestId, data): record the
		// streamed edit progress for a code-mapper request.
		"handleProgress" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let RequestID = KeyAt(&Parameters, 0);

				if !RequestID.is_empty() {
					State
						.CodeMapperProgress
						.Append(RequestID, ValueAt(&Parameters, 1));
				}

				Ok(json!(null))
			})
		},

		"unregisterCodeMapperProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				State.CodeMapperProviders.Remove(&KeyAt(&Parameters, 0));

				Ok(json!(null))
			})
		},

		// ---- Browsers, CDP and network connections ----
		"openBrowserTab" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let URL = KeyAt(&Parameters, 0);

				let ID =
					format!("browser-tab-{}", State.NextBrowserTabID.Next());

				let Tab = json!({
					"favicon": Value::Null,
					"id": ID,
					"openedAt": NowMillis(),
					"options": ValueAt(&Parameters, 2),
					"title": URL,
					"url": URL,
					"viewColumn": ValueAt(&Parameters, 1),
				});

				State.BrowserTabs.Insert(ID.clone(), Tab.clone());

				if let Err(Error) = crate::Vine::Client::SendNotification::Fn(
					"cocoon-main".to_string(),
					"ExtHostBrowsers$onDidOpenBrowserTab".to_string(),
					json!({ "dto": Tab }),
				)
				.await
				{
					dev_log!(
						"cocoon",
						"warn: [MainThreadServices] onDidOpenBrowserTab \
						 failed: {:?}",
						Error
					);
				}

				if let Err(Error) = crate::Vine::Client::SendNotification::Fn(
					"cocoon-main".to_string(),
					"ExtHostBrowsers$onDidChangeActiveBrowserTab".to_string(),
					json!({ "browserId": ID }),
				)
				.await
				{
					dev_log!(
						"cocoon",
						"warn: [MainThreadServices] \
						 onDidChangeActiveBrowserTab failed: {:?}",
						Error
					);
				}

				Ok(Tab)
			})
		},

		"closeBrowserTab" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let BrowserID = KeyAt(&Parameters, 0);

				State.BrowserTabs.Remove(&BrowserID);

				if let Err(Error) = crate::Vine::Client::SendNotification::Fn(
					"cocoon-main".to_string(),
					"ExtHostBrowsers$onDidCloseBrowserTab".to_string(),
					json!({ "browserId": BrowserID }),
				)
				.await
				{
					dev_log!(
						"cocoon",
						"warn: [MainThreadServices] onDidCloseBrowserTab \
						 failed: {:?}",
						Error
					);
				}

				Ok(json!(null))
			})
		},

		"startCDPSession" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let SessionID = KeyAt(&Parameters, 0);

				if !SessionID.is_empty() {
					State.CDPSessions.Insert(
						SessionID.clone(),
						json!({
							"browserId": KeyAt(&Parameters, 1),
							"messages": [],
							"sessionId": SessionID,
							"startedAt": NowMillis(),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"closeCDPSession" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let SessionID = KeyAt(&Parameters, 0);

				State.CDPSessions.Remove(&SessionID);

				if let Err(Error) = crate::Vine::Client::SendNotification::Fn(
					"cocoon-main".to_string(),
					"ExtHostBrowsers$onCDPSessionClosed".to_string(),
					json!({ "sessionId": SessionID }),
				)
				.await
				{
					dev_log!(
						"cocoon",
						"warn: [MainThreadServices] onCDPSessionClosed \
						 failed: {:?}",
						Error
					);
				}

				Ok(json!(null))
			})
		},

		"sendCDPMessage" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let SessionID = KeyAt(&Parameters, 0);

				if !SessionID.is_empty() {
					State.CDPSessions.UpdateEntry(&SessionID, |Session| {
						let Messages = Session
							.entry("messages".to_string())
							.or_insert_with(|| json!([]));

						if let Some(Array) = Messages.as_array_mut() {
							Array.push(ValueAt(&Parameters, 1));
						}
					});
				}

				Ok(json!(null))
			})
		},

		"openNetworkConnection" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ID = format!("network-{}", State.NextConnectionID.Next());

				State.NetworkConnections.Insert(
					ID.clone(),
					json!({
						"chunks": [],
						"id": ID,
						"openedAt": NowMillis(),
						"options": ValueAt(&Parameters, 0),
					}),
				);

				Ok(json!(ID))
			})
		},

		"closeNetworkConnection" | "endNetworkConnection" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				State.NetworkConnections.Remove(&KeyAt(&Parameters, 0));

				Ok(json!(null))
			})
		},

		"writeNetworkConnection" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ID = KeyAt(&Parameters, 0);

				if !ID.is_empty() {
					State.NetworkConnections.UpdateEntry(&ID, |Connection| {
						let Chunks = Connection
							.entry("chunks".to_string())
							.or_insert_with(|| json!([]));

						if let Some(Array) = Chunks.as_array_mut() {
							Array.push(ValueAt(&Parameters, 1));
						}
					});
				}

				Ok(json!(null))
			})
		},

		"readNetworkConnection" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ID = KeyAt(&Parameters, 0);

				let Chunks = State
					.NetworkConnections
					.Get(&ID)
					.and_then(|Connection| Connection.get("chunks").cloned())
					.unwrap_or_else(|| json!([]));

				if !ID.is_empty() {
					State.NetworkConnections.UpdateEntry(&ID, |Connection| {
						Connection.insert("chunks".to_string(), json!([]));
					});
				}

				Ok(Chunks)
			})
		},

		// ---- Extension locks, activation and performance ----
		"acquireExtensionLock" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let CallID = KeyAt(&Parameters, 0);

				let ExtensionID = KeyAt(&Parameters, 1);

				if !CallID.is_empty() {
					State.ExtensionLocks.Insert(
						CallID.clone(),
						json!({
							"acquiredAt": NowMillis(),
							"callId": CallID,
							"extensionId": ExtensionID,
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"releaseExtensionLock" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				State.ExtensionLocks.Remove(&KeyAt(&Parameters, 0));

				Ok(json!(null))
			})
		},

		"activateExtension" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ExtensionID = KeyAt(&Parameters, 0);

				if !ExtensionID.is_empty() {
					if !State.Extensions.Contains(&ExtensionID) {
						State.Extensions.Insert(
							ExtensionID.clone(),
							json!({ "extensionId": ExtensionID }),
						);
					}

					State.Extensions.UpdateEntry(&ExtensionID, |Extension| {
						Extension.insert("active".to_string(), json!(false));

						Extension.insert(
							"activateRequestedAt".to_string(),
							json!(NowMillis()),
						);

						Extension.insert(
							"reason".to_string(),
							ValueAt(&Parameters, 1),
						);

						Extension
							.insert("state".to_string(), json!("activating"));

						Extension.remove("error");

						Extension.remove("failedAt");

						Extension.remove("missingExtensionDependency");
					});
				}

				Ok(json!(null))
			})
		},

		"onWillActivateExtension" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ExtensionID = KeyText(&ValueAt(&Parameters, 0));

				if !ExtensionID.is_empty() {
					if !State.Extensions.Contains(&ExtensionID) {
						State.Extensions.Insert(
							ExtensionID.clone(),
							json!({ "extensionId": ExtensionID }),
						);
					}

					State.Extensions.UpdateEntry(&ExtensionID, |Extension| {
						Extension.insert("active".to_string(), json!(false));

						Extension
							.insert("state".to_string(), json!("activating"));

						Extension.insert(
							"willActivateAt".to_string(),
							json!(NowMillis()),
						);

						Extension.remove("error");

						Extension.remove("failedAt");

						Extension.remove("missingExtensionDependency");
					});
				}

				Ok(json!(null))
			})
		},

		"onDidActivateExtension" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ExtensionID = KeyText(&ValueAt(&Parameters, 0));

				if !ExtensionID.is_empty() {
					if !State.Extensions.Contains(&ExtensionID) {
						State.Extensions.Insert(
							ExtensionID.clone(),
							json!({ "extensionId": ExtensionID }),
						);
					}

					State.Extensions.UpdateEntry(&ExtensionID, |Extension| {
						Extension.insert("active".to_string(), json!(true));

						Extension
							.insert("state".to_string(), json!("activated"));

						Extension.insert(
							"activatedAt".to_string(),
							json!(NowMillis()),
						);

						Extension.insert(
							"activationTimes".to_string(),
							json!({
								"activateCallTime": ValueAt(&Parameters, 2),
								"activateResolvedTime": ValueAt(&Parameters, 3),
								"codeLoadingTime": ValueAt(&Parameters, 1),
							}),
						);

						Extension.insert(
							"reason".to_string(),
							ValueAt(&Parameters, 4),
						);

						Extension.remove("error");

						Extension.remove("failedAt");

						Extension.remove("missingExtensionDependency");
					});
				}

				Ok(json!(null))
			})
		},

		"onExtensionActivationError" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ExtensionID = KeyText(&ValueAt(&Parameters, 0));

				if !ExtensionID.is_empty() {
					if !State.Extensions.Contains(&ExtensionID) {
						State.Extensions.Insert(
							ExtensionID.clone(),
							json!({ "extensionId": ExtensionID }),
						);
					}

					State.Extensions.UpdateEntry(&ExtensionID, |Extension| {
						Extension.insert("active".to_string(), json!(false));

						Extension.insert("state".to_string(), json!("failed"));

						Extension.insert(
							"error".to_string(),
							ValueAt(&Parameters, 1),
						);

						Extension.insert(
							"missingExtensionDependency".to_string(),
							ValueAt(&Parameters, 2),
						);

						Extension
							.insert("failedAt".to_string(), json!(NowMillis()));
					});
				}

				Ok(json!(null))
			})
		},

		"onExtensionRuntimeError" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ExtensionID = KeyText(&ValueAt(&Parameters, 0));

				if !ExtensionID.is_empty() {
					if !State.Extensions.Contains(&ExtensionID) {
						State.Extensions.Insert(
							ExtensionID.clone(),
							json!({ "extensionId": ExtensionID }),
						);
					}

					State.Extensions.UpdateEntry(&ExtensionID, |Extension| {
						let Errors = Extension
							.entry("runtimeErrors".to_string())
							.or_insert_with(|| json!([]));

						if let Some(Array) = Errors.as_array_mut() {
							Array.push(json!({
								"at": NowMillis(),
								"error": ValueAt(&Parameters, 1),
							}));
						}
					});
				}

				Ok(json!(null))
			})
		},

		"setPerformanceMarks" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				State
					.PerformanceMarks
					.Insert("marks".to_string(), ValueAt(&Parameters, 0));

				Ok(json!(null))
			})
		},

		// ---- Custom editor / document events ----
		"onContentChange"
		| "onDidEdit"
		| "onDidChangeCustomEditorOutline"
		| "onDidChangeCustomTextEditorSelection" => {
			let MethodNameOwned = MethodName.to_string();

			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				State.DocumentEvents.Append(
					MethodNameOwned.clone(),
					json!({
						"at": NowMillis(),
						"parameters": Parameters.clone(),
					}),
				);

				// Full custom-editor document state lives in
				// `Environment::CustomEditorProvider` and is mirrored into
				// `ApplicationState.Feature.Markers.ActiveCustomDocuments`.
				// The ext-host relays carry no document text, so the Sky
				// document update is an `sky://editor/apply-text-edits` event
				// with the dirty/edit/outline/selection metadata and an empty
				// `edits` array; Sky's custom-editor working-copy model
				// consumes phase/editId/label/dirty, while the webview content
				// itself is pushed by the extension over the existing webview
				// channels.
				let ApplicationHandle = &run_time.Environment.ApplicationHandle;

				let Markers =
					&run_time.Environment.ApplicationState.Feature.Markers;

				let Mirror = |Document:Option<
					crate::Environment::CustomEditorProvider::CustomEditorDocumentState,
				>| {
					if let Some(Document) = Document {
						if let Some(DTO) =
							crate::Environment::CustomEditorProvider::CustomDocumentDTOOf(
								&Document,
							)

						{
							Markers.AddOrUpdateCustomDocument(
								crate::Environment::CustomEditorProvider::CustomEditorDocumentKey(
									&Document.ViewType,

									&Document.Resource,
								),

								DTO,
							);
						}
					}
				};

				match MethodNameOwned.as_str() {
					"onDidEdit" => {
						let Resource = URIText(
							&CustomEditorResourceParameterAt(&Parameters, 0),
						);

						let ViewType = KeyText(&CustomEditorParameterAt(
							&Parameters,
							1,
							"viewType",
						));

						let EditID = CustomEditorIntAt(&Parameters, 2, "editId")
							.max(0) as u32;

						let Label = KeyText(&CustomEditorParameterAt(
							&Parameters,
							3,
							"label",
						));

						if !Resource.is_empty() && !ViewType.is_empty() {
							Mirror(crate::Environment::CustomEditorProvider::NoteCustomEditorEdit(
								ApplicationHandle,

								&ViewType,

								&Resource,

								EditID,

								&Label,
							));
						}
					},

					"onContentChange" => {
						let Resource = URIText(
							&CustomEditorResourceParameterAt(&Parameters, 0),
						);

						let ViewType = KeyText(&CustomEditorParameterAt(
							&Parameters,
							1,
							"viewType",
						));

						if !Resource.is_empty() && !ViewType.is_empty() {
							Mirror(crate::Environment::CustomEditorProvider::NoteCustomEditorContentChange(
								ApplicationHandle,

								&ViewType,

								&Resource,
							));
						}
					},

					"onDidChangeCustomEditorOutline" => {
						let Handle = KeyText(&CustomEditorParameterAt(
							&Parameters,
							0,
							"handle",
						));

						let Version =
							CustomEditorIntAt(&Parameters, 1, "version");

						let Symbols =
							CustomEditorParameterAt(&Parameters, 2, "symbols");

						let Active =
							CustomEditorIntAt(&Parameters, 3, "active");

						if !Handle.is_empty() {
							Mirror(crate::Environment::CustomEditorProvider::NoteCustomEditorOutline(
								ApplicationHandle,

								&Handle,

								Version,

								Symbols,

								Active,
							));
						}
					},

					"onDidChangeCustomTextEditorSelection" => {
						let Handle = KeyText(&CustomEditorParameterAt(
							&Parameters,
							0,
							"handle",
						));

						let Selection = CustomEditorParameterAt(
							&Parameters,
							1,
							"selection",
						);

						if !Handle.is_empty() {
							Mirror(crate::Environment::CustomEditorProvider::NoteCustomEditorSelection(
								ApplicationHandle,

								&Handle,

								Selection,
							));
						}
					},

					_ => {},
				}

				Ok(json!(null))
			})
		},

		// A text-document-content provider fired `onDidChange`: replace the
		// open document's content, push the replacement to the workbench
		// (`sky://editor/apply-text-edits`) and tell the owning extension host
		// through the existing `$acceptModelChanged` full-content channel so
		// its document mirror sees the new version.
		"onVirtualDocumentChange" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				State.DocumentEvents.Append(
					"onVirtualDocumentChange".to_string(),
					json!({
						"at": NowMillis(),
						"parameters": Parameters.clone(),
					}),
				);

				let (UriValue, ContentValue) = match &Parameters {
					Value::Array(_) => {
						(ValueAt(&Parameters, 0), ValueAt(&Parameters, 1))
					},

					Value::Object(Object) => {
						(
							Object
								.get("uri")
								.or_else(|| Object.get("uriComponents"))
								.cloned()
								.unwrap_or(Value::Null),
							Object
								.get("value")
								.or_else(|| Object.get("content"))
								.cloned()
								.unwrap_or(Value::Null),
						)
					},

					_ => (Value::Null, Value::Null),
				};

				let Content = match ContentValue {
					Value::String(Text) => Text,

					_ => {
						dev_log!(
							"model",
							"warn: [MainThreadServices] onVirtualDocumentChange \
							 received no string content; ignoring"
						);

						return Ok(json!(null));
					},
				};

				let Uri = match crate::VSCode::base::common::uri::URI::from::Fn(
					&UriValue,
				) {
					Ok(Uri) => Uri,

					Err(Error) => {
						dev_log!(
							"model",
							"warn: [MainThreadServices] onVirtualDocumentChange \
							 received invalid URI: {}",
							Error
						);

						return Ok(json!(null));
					},
				};

				let mut UpdateOutcome = None;

				let mut NewVersion = 0i64;

				let mut FullRange = None;

				run_time
					.Environment
					.ApplicationState
					.Feature
					.Documents
					.OpenDocuments
					.update(Uri.as_str(), |_, Document| {
						let LastLine =
							Document.Lines.last().cloned().unwrap_or_default();

						let EndLine = Document.Lines.len().max(1);

						let EndColumn = LastLine.encode_utf16().count() + 1;

						let Version = Document.Version + 1;

						let Outcome = Document.ApplyChanges(
							Version,
							&Value::String(Content.clone()),
							false,
						);

						if Outcome.is_ok() {
							NewVersion = Version;

							FullRange = Some(json!({
								"endColumn": EndColumn,
								"endLineNumber": EndLine,
								"startColumn": 1,
								"startLineNumber": 1,
							}));
						}

						UpdateOutcome = Some(Outcome);
					});

				match UpdateOutcome {
					Some(Ok(Outcome)) if Outcome.ShouldNotify() => {},

					Some(Ok(_)) => {
						dev_log!(
							"model",
							"warn: [MainThreadServices] Ignoring stale virtual \
							 document change for {}",
							Uri
						);

						return Ok(json!(null));
					},

					Some(Err(Error)) => {
						dev_log!(
							"model",
							"warn: [MainThreadServices] Failed to apply virtual \
							 document change for {}: {}",
							Uri,
							Error
						);

						return Ok(json!(null));
					},

					None => {
						dev_log!(
							"model",
							"warn: [MainThreadServices] Received virtual document \
							 change for unknown document: {}",
							Uri
						);

						return Ok(json!(null));
					},
				}

				let URIString = Uri.to_string();

				if let Some(Range) = FullRange {
					match crate::IPC::SkyEmit::LogSkyEmit(
						&run_time.Environment.ApplicationHandle,
						Common::IPC::SkyEvent::Enum::EditorApplyTextEdits
							.AsStr(),
						json!({
							"edits": [{
								"range": Range,
								"text": Content.clone(),
							}],
							"uri": URIString.clone(),
						}),
					) {
						Err(Error) => {
							dev_log!(
								"model",
								"warn: [MainThreadServices] Failed to emit \
								 virtual document change: {}",
								Error
							);
						},

						Ok(_) => {},
					}
				}

				let SideCar = match crate::Environment::LanguageFeatureProvider::ProviderLookup::GetMatchingProvider(
					run_time.Environment.as_ref(),

					&Uri,

					ProviderType::Enum::TextDocumentContent,
				)
				.await
				{
					Ok(Some(Registration))

						if !Registration.SideCarIdentifier.is_empty() =>
					{
						Registration.SideCarIdentifier
					},

					_ => "cocoon-main".to_string(),
				};

				let Provider:Arc<dyn IPC::Provider::Trait> =
					run_time.Environment.Require();

				let ModelChanged = json!([
					{ "$mid": 1, "external": URIString },

					{
						"changes": [],
						"content": Content,
						"isDirty": false,
						"isRedoing": false,
						"isUndoing": false,
						"versionId": NewVersion,
					}
				]);

				match Provider
					.SendNotificationToSideCar(
						SideCar,
						"$acceptModelChanged".to_string(),
						ModelChanged,
					)
					.await
				{
					Err(Error) => {
						dev_log!(
							"model",
							"warn: [MainThreadServices] Failed to send \
							 $acceptModelChanged for virtual document {}: {}",
							Uri,
							Error
						);
					},

					Ok(_) => {},
				}

				Ok(json!(null))
			})
		},

		// ---- Automation ----
		"onDidChangeDetails" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State.AutomationStates.Insert(
						format!("details:{}", Handle),
						json!({
							"at": NowMillis(),
							"details": ValueAt(&Parameters, 1),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"onDidChangeIntegration" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Handle = KeyAt(&Parameters, 0);

				State.AutomationProviders.UpdateEntry(&Handle, |Provider| {
					Provider.insert(
						"integration".to_string(),
						ValueAt(&Parameters, 1),
					);

					Provider
						.insert("changedAt".to_string(), json!(NowMillis()));
				});

				Ok(json!(null))
			})
		},

		"onDidChangeProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Handle = KeyAt(&Parameters, 0);

				State.AutomationProviders.UpdateEntry(&Handle, |Provider| {
					Provider
						.insert("changedAt".to_string(), json!(NowMillis()));
				});

				Ok(json!(null))
			})
		},

		"runAutomation" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Handle = KeyAt(&Parameters, 0);

				let Request = ValueAt(&Parameters, 1);

				let RunID =
					format!("automation-run-{}", State.NextAutomationID.Next());

				let mut Run = Request;

				if let Some(Object) = Run.as_object_mut() {
					Object.insert("handle".to_string(), json!(Handle));

					Object.insert("id".to_string(), json!(RunID));

					Object.insert("startedAt".to_string(), json!(NowMillis()));

					Object.insert("state".to_string(), json!("running"));
				}

				State.AutomationRuns.Insert(RunID, Run.clone());

				Ok(Run)
			})
		},

		"reconcileAutomationRun" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Handle = KeyAt(&Parameters, 0);

				let RunID = KeyAt(&Parameters, 1);

				State.AutomationRuns.UpdateEntry(&RunID, |Run| {
					Run.insert("reconciledAt".to_string(), json!(NowMillis()));

					Run.insert("reconciledBy".to_string(), json!(Handle));
				});

				Ok(json!(null))
			})
		},

		"writeAutomationState" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Handle = KeyAt(&Parameters, 0);

				let ExpectedRevision =
					ValueAt(&Parameters, 1).as_u64().unwrap_or(0);

				let ValueText = KeyAt(&Parameters, 2);

				let Current = State
					.AutomationStates
					.Get(&Handle)
					.and_then(|Entry| {
						Entry.get("revision").and_then(Value::as_u64)
					})
					.unwrap_or(0);

				let Revision = if ExpectedRevision == Current {
					Current + 1
				} else {
					Current
				};

				State.AutomationStates.Insert(
					Handle.clone(),
					json!({
						"handle": Handle,
						"revision": Revision,
						"updatedAt": NowMillis(),
						"value": ValueText,
					}),
				);

				Ok(json!({
					"configuration": {},
					"revision": Revision,
					"runs": [],
					"state": {
						"revision": Revision,
						"value": ValueText,
					},
				}))
			})
		},

		"disableAutomation" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Handle = KeyAt(&Parameters, 0);

				State.AutomationStates.UpdateEntry(&Handle, |Entry| {
					Entry.insert(
						"disabled".to_string(),
						json!({
							"at": NowMillis(),
							"expectedRevision": ValueAt(&Parameters, 2),
							"optionId": KeyAt(&Parameters, 1),
							"reason": ValueAt(&Parameters, 3),
						}),
					);
				});

				Ok(json!(null))
			})
		},

		// ---- Extension service and document diff ----
		"getExtension" => {
			effect!(run_time, {
				let ID = KeyAt(&Parameters, 0);

				if ID.is_empty() {
					return Ok(Value::Null);
				}

				let Provider:Arc<dyn ExtensionManagement::Trait> =
					run_time.Environment.Require();

				let Extension = match Provider.GetExtension(ID).await {
					Ok(Some(Extension)) => Extension,

					_ => return Ok(Value::Null),
				};

				let Name = Extension
					.get("Name")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				let Publisher = Extension
					.get("Publisher")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				let Version = Extension
					.get("Version")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				let ExplicitIdentifier = Extension
					.get("Identifier")
					.and_then(|Identifier| Identifier.get("value"))
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				let Identifier = if ExplicitIdentifier.is_empty() {
					if Publisher.is_empty() {
						Name.clone()
					} else {
						format!("{}.{}", Publisher, Name)
					}
				} else {
					ExplicitIdentifier
				};

				let LocationText = match Extension.get("ExtensionLocation") {
					Some(Value::String(Text)) => Text.clone(),

					Some(Value::Object(Object)) => {
						Object
							.get("external")
							.or_else(|| Object.get("path"))
							.and_then(Value::as_str)
							.unwrap_or("")
							.to_string()
					},

					_ => String::new(),
				};

				let Location = if LocationText.is_empty() {
					Value::Null
				} else {
					crate::VSCode::base::common::uri::URI::parse::Fn(
						&LocationText,
					)
				};

				let mut Description = serde_json::Map::new();

				Description.insert(
					"identifier".to_string(),
					json!({ "value": Identifier }),
				);

				Description.insert("name".to_string(), json!(Name));

				Description.insert("displayName".to_string(), json!(Name));

				Description.insert("publisher".to_string(), json!(Publisher));

				Description.insert("version".to_string(), json!(Version));

				Description.insert(
					"engines".to_string(),
					Extension
						.get("Engines")
						.cloned()
						.unwrap_or_else(|| json!({ "vscode": "*" })),
				);

				Description.insert("extensionLocation".to_string(), Location);

				Description.insert(
					"isBuiltin".to_string(),
					Extension
						.get("IsBuiltin")
						.cloned()
						.unwrap_or_else(|| json!(false)),
				);

				Description.insert(
					"isUnderDevelopment".to_string(),
					Extension
						.get("IsUnderDevelopment")
						.cloned()
						.unwrap_or_else(|| json!(false)),
				);

				if let Some(Main) =
					Extension.get("Main").and_then(Value::as_str)
				{
					Description.insert("main".to_string(), json!(Main));
				}

				if let Some(Browser) =
					Extension.get("Browser").and_then(Value::as_str)
				{
					Description.insert("browser".to_string(), json!(Browser));
				}

				if let Some(ModuleType) =
					Extension.get("ModuleType").and_then(Value::as_str)
				{
					Description
						.insert("moduleType".to_string(), json!(ModuleType));
				}

				if let Some(ActivationEvents) =
					Extension.get("ActivationEvents").cloned()
				{
					Description.insert(
						"activationEvents".to_string(),
						ActivationEvents,
					);
				}

				if let Some(Contributes) = Extension.get("Contributes").cloned()
				{
					Description.insert("contributes".to_string(), Contributes);
				}

				Ok(Value::Object(Description))
			})
		},

		"computeDocumentDiff" => {
			effect!(run_time, {
				let OriginalURI = URIAt(&Parameters, 0);

				let ModifiedURI = URIAt(&Parameters, 1);

				let IgnoreTrimWhitespace =
					ValueAt(&Parameters, 2).as_bool().unwrap_or(false);

				let MaxComputationTimeMs =
					ValueAt(&Parameters, 3).as_u64().unwrap_or(5000);

				// `computeMoves` is accepted but not evaluated: `moves` stays
				// empty (see the Limits section of the module contract).
				let _ComputeMoves =
					ValueAt(&Parameters, 4).as_bool().unwrap_or(false);

				let Documents =
					&run_time.Environment.ApplicationState.Feature.Documents;

				let Some(Original) = Documents.Get(&OriginalURI) else {
					return Ok(Value::Null);
				};

				let Some(Modified) = Documents.Get(&ModifiedURI) else {
					return Ok(Value::Null);
				};

				let Normalize = |Line:&String| -> String {
					if IgnoreTrimWhitespace {
						Line.trim().to_string()
					} else {
						Line.clone()
					}
				};

				let OriginalLines:Vec<String> =
					Original.Lines.iter().map(|Line| Normalize(Line)).collect();

				let ModifiedLines:Vec<String> =
					Modified.Lines.iter().map(|Line| Normalize(Line)).collect();

				let Deadline = match MaxComputationTimeMs {
					// Upstream treats 0 as an unbounded computation time.
					0 => None,

					Ms => {
						Some(
							std::time::Instant::now()
								+ std::time::Duration::from_millis(Ms),
						)
					},
				};

				let (Changes, QuitEarly) = match DocumentDiffLcs(
					&OriginalLines,
					&ModifiedLines,
					4_000_000,
					Deadline,
				) {
					Some(Pairs) => {
						(
							DocumentDiffChanges(
								&OriginalLines,
								&ModifiedLines,
								&Pairs,
							),
							false,
						)
					},

					None => {
						(
							DocumentDiffCoarse(&OriginalLines, &ModifiedLines),
							true,
						)
					},
				};

				let Identical = Changes.is_empty();

				Ok(json!({
					"changes": Changes,
					"identical": Identical,
					"moves": [],
					"quitEarly": QuitEarly,
				}))
			})
		},

		_ => None,
	}
}

/// Builds one `IDocumentDiffLineChangeDto`-shaped change for the line ranges
/// `[OriginalStart, OriginalEnd)` and `[ModifiedStart, ModifiedEnd)`. Inner
/// changes are character ranges (UTF-16 columns) for the paired lines of the
/// hunk with their common prefix/suffix removed.
fn DocumentDiffChange(
	OriginalLines:&[String],

	ModifiedLines:&[String],

	OriginalStart:usize,

	OriginalEnd:usize,

	ModifiedStart:usize,

	ModifiedEnd:usize,
) -> Value {
	let mut InnerChanges:Vec<Value> = Vec::new();

	let Paired = (OriginalEnd - OriginalStart).min(ModifiedEnd - ModifiedStart);

	for Offset in 0..Paired {
		let OriginalLine = &OriginalLines[OriginalStart + Offset];

		let ModifiedLine = &ModifiedLines[ModifiedStart + Offset];

		let OriginalChars:Vec<char> = OriginalLine.chars().collect();

		let ModifiedChars:Vec<char> = ModifiedLine.chars().collect();

		let mut Prefix = 0usize;

		while Prefix < OriginalChars.len()
			&& Prefix < ModifiedChars.len()
			&& OriginalChars[Prefix] == ModifiedChars[Prefix]
		{
			Prefix += 1;
		}

		let mut Suffix = 0usize;

		while Suffix < OriginalChars.len().saturating_sub(Prefix)
			&& Suffix < ModifiedChars.len().saturating_sub(Prefix)
			&& OriginalChars[OriginalChars.len() - 1 - Suffix]
				== ModifiedChars[ModifiedChars.len() - 1 - Suffix]
		{
			Suffix += 1;
		}

		let OriginalStartColumn:usize = OriginalChars[..Prefix]
			.iter()
			.map(|Character| Character.len_utf16())
			.sum::<usize>()
			+ 1;

		let ModifiedStartColumn:usize = ModifiedChars[..Prefix]
			.iter()
			.map(|Character| Character.len_utf16())
			.sum::<usize>()
			+ 1;

		let OriginalEndColumn:usize = OriginalChars
			[..OriginalChars.len() - Suffix]
			.iter()
			.map(|Character| Character.len_utf16())
			.sum::<usize>()
			+ 1;

		let ModifiedEndColumn:usize = ModifiedChars
			[..ModifiedChars.len() - Suffix]
			.iter()
			.map(|Character| Character.len_utf16())
			.sum::<usize>()
			+ 1;

		InnerChanges.push(json!({
			"modifiedRange": {
				"endColumn": ModifiedEndColumn,
				"endLineNumber": ModifiedStart + Offset + 1,
				"startColumn": ModifiedStartColumn,
				"startLineNumber": ModifiedStart + Offset + 1,
			},
			"originalRange": {
				"endColumn": OriginalEndColumn,
				"endLineNumber": OriginalStart + Offset + 1,
				"startColumn": OriginalStartColumn,
				"startLineNumber": OriginalStart + Offset + 1,
			},
		}));
	}

	json!({
		"innerChanges": InnerChanges,
		"modifiedRange": {
			"endColumn": 1,
			"endLineNumber": ModifiedEnd + 1,
			"startColumn": 1,
			"startLineNumber": ModifiedStart + 1,
		},
		"originalRange": {
			"endColumn": 1,
			"endLineNumber": OriginalEnd + 1,
			"startColumn": 1,
			"startLineNumber": OriginalStart + 1,
		},
	})
}

/// Matches line indices with a bounded LCS table. Returns `None` when the table
/// would exceed `MaxCells` or the optional `Deadline` passes, so the caller
/// falls back to the coarse prefix/suffix change with `quitEarly: true`.
fn DocumentDiffLcs(
	Original:&[String],

	Modified:&[String],

	MaxCells:usize,

	Deadline:Option<std::time::Instant>,
) -> Option<Vec<(usize, usize)>> {
	let Rows = Original.len();

	let Columns = Modified.len();

	if Rows == 0 || Columns == 0 {
		return Some(Vec::new());
	}

	if Rows.saturating_mul(Columns) > MaxCells {
		return None;
	}

	let Width = Columns + 1;

	let mut Table = vec![0u32; (Rows + 1) * Width];

	for Row in (0..Rows).rev() {
		if Row % 64 == 0
			&& Deadline
				.is_some_and(|Deadline| std::time::Instant::now() >= Deadline)
		{
			return None;
		}

		for Column in (0..Columns).rev() {
			if Column % 4096 == 0
				&& Deadline.is_some_and(|Deadline| {
					std::time::Instant::now() >= Deadline
				}) {
				return None;
			}

			Table[Row * Width + Column] = if Original[Row] == Modified[Column] {
				Table[(Row + 1) * Width + Column + 1] + 1
			} else {
				Table[(Row + 1) * Width + Column]
					.max(Table[Row * Width + Column + 1])
			};
		}
	}

	let mut Pairs:Vec<(usize, usize)> = Vec::new();

	let mut Row = 0usize;

	let mut Column = 0usize;

	while Row < Rows && Column < Columns {
		if Original[Row] == Modified[Column] {
			Pairs.push((Row, Column));

			Row += 1;

			Column += 1;
		} else if Table[(Row + 1) * Width + Column]
			>= Table[Row * Width + Column + 1]
		{
			Row += 1;
		} else {
			Column += 1;
		}
	}

	Some(Pairs)
}

/// Turns matched line pairs into one change per hunk between matches.
fn DocumentDiffChanges(
	Original:&[String],

	Modified:&[String],

	Pairs:&[(usize, usize)],
) -> Vec<Value> {
	let mut Changes:Vec<Value> = Vec::new();

	let mut OriginalStart = 0usize;

	let mut ModifiedStart = 0usize;

	for &(OriginalMatch, ModifiedMatch) in Pairs {
		if OriginalStart < OriginalMatch || ModifiedStart < ModifiedMatch {
			Changes.push(DocumentDiffChange(
				Original,
				Modified,
				OriginalStart,
				OriginalMatch,
				ModifiedStart,
				ModifiedMatch,
			));
		}

		OriginalStart = OriginalMatch + 1;

		ModifiedStart = ModifiedMatch + 1;
	}

	if OriginalStart < Original.len() || ModifiedStart < Modified.len() {
		Changes.push(DocumentDiffChange(
			Original,
			Modified,
			OriginalStart,
			Original.len(),
			ModifiedStart,
			Modified.len(),
		));
	}

	Changes
}

/// Coarse fallback: one change block with the common prefix and suffix removed.
fn DocumentDiffCoarse(Original:&[String], Modified:&[String]) -> Vec<Value> {
	let mut Prefix = 0usize;

	while Prefix < Original.len()
		&& Prefix < Modified.len()
		&& Original[Prefix] == Modified[Prefix]
	{
		Prefix += 1;
	}

	let mut Suffix = 0usize;

	while Suffix < Original.len().saturating_sub(Prefix)
		&& Suffix < Modified.len().saturating_sub(Prefix)
		&& Original[Original.len() - 1 - Suffix]
			== Modified[Modified.len() - 1 - Suffix]
	{
		Suffix += 1;
	}

	let OriginalEnd = Original.len() - Suffix;

	let ModifiedEnd = Modified.len() - Suffix;

	if Prefix == OriginalEnd && Prefix == ModifiedEnd {
		return Vec::new();
	}

	vec![DocumentDiffChange(
		Original,
		Modified,
		Prefix,
		OriginalEnd,
		Prefix,
		ModifiedEnd,
	)]
}

#[cfg(test)]
mod Test {
	use super::Matches;

	/// Power-save-blocker, tunnel and service methods stay in the MainThread
	/// service family.
	#[test]
	fn matches_power_and_tunnel_handlers() {
		for Method in [
			"startPowerSaveBlocker",
			"stopPowerSaveBlocker",
			"isPowerSaveBlockerStarted",
			"getTunnels",
			"openTunnel",
			"closeTunnel",
		] {
			assert!(Matches(Method), "{Method}");
		}

		assert!(!Matches("notAMainThreadServiceMethod"));
	}
}
