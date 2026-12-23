//! # LibraryMountain::Environment::TerminalProvider: `Terminal::Provider::Trait` over native PTYs
//!
//! ## Contract
//!
//! - `CreateTerminal(<Options>) -> Result<Value, Error_Common::Enum>`:
//!   allocates a terminal id, resolves the default shell profile through
//!   `EnvironmentProvider::ResolveTerminalProfiles`
//!   (`terminal.integrated.shell`,
//!   `terminal.integrated.defaultProfile`/`profiles`, then platform defaults:
//!   `pwsh` -> `powershell` -> `cmd`/`%COMSPEC%` on Windows and `$SHELL` ->
//!   `bash` -> `zsh` -> `fish` -> `sh` elsewhere), applies the resolved
//!   profile's `args` when the launch options carry neither `shellPath` nor
//!   `shellArgs`, opens a PTY with `portable-pty`, spawns the shell with the
//!   inherited environment minus `VSCODE_*`/`ELECTRON_*`, applies the
//!   `TerminalEnvironmentCollection` mutations, sets the terminal identity keys
//!   (`TERM=xterm-256color` on Unix, `TERM_PROGRAM`, `COLORTERM=truecolor`),
//!   shell integration (bash/zsh/fish/PowerShell script injection) and a
//!   per-terminal `VSCODE_NONCE` nonce, stores the state in `ActiveTerminals`,
//!   and returns `{ id, name, pid }`. The `sky://terminal/create` payload
//!   carries `shellIntegrationNonce` so Sky can mark OSC 633 env reports
//!   trusted only when their nonce matches.
//! - `CreateTerminal` accepts the workbench `extHostTerminalId` (injected into
//!   the launch options by `Track::Effect::CreateEffectForRequest::Terminal`)
//!   and reuses the existing host terminal id when a `localPty:createProcess`
//!   follow-up for the same ext host terminal arrives. It emits
//!   `$acceptDefaultProfile` (default shell path/args) and
//!   `$acceptTerminalOpened` with `extHostTerminalId` plus the launch-config
//!   fields (`executable`, `args`, `cwd`, `env`, `hideFromUser`,
//!   `titleTemplate`) before returning, so the ext host resolves its
//!   `ExtHostTerminal._id` before the create RPC completes.
//! - `CreateTerminal` detects `isExtensionCustomPtyTerminal`: it allocates an
//!   id in `ExtensionTerminals` (no native PTY is spawned and the terminal is
//!   not placed in `ActiveTerminals`), sends `$acceptTerminalOpened` with
//!   `extHostTerminalId`, calls `$startExtensionTerminal` (request) so
//!   `Pseudoterminal.open` runs, emits `sky://terminal/create` with `{ id,
//!   name, pid: 0, isExtensionTerminal: true, extHostTerminalId }`, and returns
//!   `{ id, name, pid: 0 }`.
//! - `CreateTerminal` starts input, output (blocking read, coalesced chunks
//!   fanned out to Cocoon `$acceptTerminalProcessData` and Sky
//!   `sky://terminal/data`, kept in a 64 KB replay buffer) and exit tasks;
//!   `sky://terminal/create` is emitted about 20 ms after spawn; exit removes
//!   the state, drops the replay buffer and emits `sky://terminal/exit` plus
//!   Cocoon notifications.
//! - Auto-reply rules installed through `localPty:installAutoReply` are
//!   consulted on every output chunk: matching rules with `UseCustomAnswer:
//!   true` win over default rules, and only custom rules are sent when any
//!   custom rule matches; otherwise every matching default rule writes its
//!   `Answer` to the PTY input.
//! - `$acceptDefaultProfile` carries the resolved default and automation
//!   profiles as `[{ path, args, name }, { path, args, name }]`. The compiled
//!   `extHostTerminalService.js` stores both and fires `env.onDidChangeShell`
//!   only when the default profile's `path` differs from the previous one, so
//!   re-sending an unchanged profile is idempotent.
//! - `SendDefaultProfileAtInit` is called once the Cocoon gRPC connection is
//!   established (alongside the telemetry init notification), so the ext host
//!   starts with the real default shell instead of waiting for the first
//!   terminal create. `SendDefaultProfileChanged` is called by the
//!   configuration writer after a `terminal.integrated.*` update; it
//!   re-resolves the profiles and sends `$acceptDefaultProfile` only when the
//!   default shell path changed, which makes the ext host fire
//!   `env.onDidChangeShell`.
//! - Default-profile state machine: `ShellResolved` (the shell/profile path was
//!   resolved from configuration or platform defaults) -> `ProfileSelected`
//!   (the default and automation profiles were selected) -> `ChangedNotified`
//!   (`$acceptDefaultProfile` was accepted by Cocoon). A failed send stays at
//!   `ProfileSelected`; `DefaultProfilePhase` exposes the current phase.
//! - `CreateContributedProfileTerminal` answers the built-in `land.default`
//!   profile id by creating a native terminal with the resolved default profile
//!   and a generated ext-host terminal id (no
//!   `$createContributedProfileTerminal` request to the extension host); that
//!   is the provider registered in the workbench for the default shell.
//! - Before `$acceptDefaultProfile`, `CreateTerminal` seeds the extension host
//!   with the registered `TerminalEnvironmentCollection` snapshot as
//!   `$initEnvironmentVariableCollections` (only when at least one collection
//!   has mutations), so `vscode.window.environmentVariableCollection` reflects
//!   collections persisted across a Cocoon restart.
//! - `RegisterTerminalProfileProvider` / `RegisterTerminalLinkProvider` store a
//!   `ProviderRegistrationDTO` (`ProviderType::TerminalProfile` /
//!   `TerminalLink`) under the supplied `ProviderHandle` in
//!   `ApplicationState.Extension.ProviderRegistration.LanguageProviders`;
//!   `RegisterTerminalQuickFixProvider` / `RegisterTerminalCompletionProvider`
//!   store `{ handle, sidecar }` under the handle in
//!   `Feature.MainThread.Services.{TerminalQuickFixProviders,`
//!   `TerminalCompletionProviders}`.
//! - `ProvideTerminalLinks`, `ActivateTerminalLink`,
//!   `ProvideTerminalCompletions`, `ProvideTerminalQuickFixes` and
//!   `CreateContributedProfileTerminal` send the matching
//!   `$provideLinks`/`$activateLink`/`$provideTerminalCompletions`/
//!   `$provideTerminalQuickFixes`/`$createContributedProfileTerminal` calls to
//!   `cocoon-main` (30 s request timeout) and track the `ProviderRegistered ->
//!   Requested -> Reply -> Activated` phase in a process-wide map read by
//!   `TerminalProviderPhasesSnapshot`. Completion and quick-fix callbacks end
//!   at `Reply` (no activation callback); `ActivateTerminalLink` and
//!   `CreateContributedProfileTerminal` record `Activated`. A missing
//!   completion/quick-fix/profile registration is refused with
//!   `InvalidArgument`; `ProvideTerminalLinks` answers `[]` when no link
//!   provider is registered, matching the ext host's empty-provider answer. The
//!   built-in `land.default` id is the one exception: it is handled locally as
//!   described above.
//! - `SendTextToTerminal(<ID>, <Text>)`, `DisposeTerminal(<ID>)`,
//!   `ShowTerminal(<ID>, <PreserveFocus>)`, `HideTerminal(<ID>)`,
//!   `GetTerminalProcessID(<ID>)` and `ResizeTerminal(<ID>, <Columns>, <Rows>)`
//!   implement the trait surface. For an extension-owned pseudoterminal these
//!   forward to the extension host instead of a native PTY:
//!   `SendTextToTerminal` -> `$acceptProcessInput([id, text])`,
//!   `ResizeTerminal` -> `$acceptProcessResize([id, cols, rows])` and
//!   `$acceptTerminalDimensions([id, cols, rows])`, `DisposeTerminal` ->
//!   `$acceptProcessShutdown([id, true])`, `$acceptTerminalClosed({ id })` and
//!   `$closeTerminal([id])`.
//! - `MUST` strip `VSCODE_*` and `ELECTRON_*` variables from the child
//!   environment (mechanism: `filter` on `std::env::vars()`).
//! - Refuses a missing terminal id, missing input channel or missing PTY master
//!   with `IPCError`; `ResizeTerminal` refuses zero columns or rows with
//!   `InvalidArgument`; setup failures return `IPCError`, `FileSystemIO` or
//!   `ConfigurationLoad` (mechanism: `Result`).
//! - Refuses a terminal provider registration with a zero `ProviderHandle` with
//!   `InvalidArgument`.
//! - `MUST` treat `DisposeTerminal` as idempotent: an unknown id returns
//!   `Ok(())` (mechanism: `match` on the removed entry).
//!
//! ## Limits
//!
//! - `ShowTerminal` and `HideTerminal` only emit events; they do not check that
//!   the terminal exists.
//! - `DisposeTerminal` removes state and drops the handle; it does not await
//!   process exit.
//! - Output fan-out and exit notifications log and continue on failure.
//! - `ResizeTerminal` returns `IPCError` for a disposed or unknown terminal;
//!   resize is not tolerated.
//! - Auto-reply rules match by substring on each output chunk.
//! - Native terminals install shell integration through
//!   `Environment::Terminal::Compute` (bash/zsh/fish scripts plus the
//!   PowerShell script) and pass the generated `VSCODE_NONCE` to the shell; the
//!   scripts must emit that nonce on OSC 633 env sequences for Sky to mark them
//!   trusted. Shells other than those six names (e.g. `bash.exe` on Windows)
//!   still get no injection.
//! - `SendDefaultProfileAtInit`/`SendDefaultProfileChanged` only know about
//!   changes made through `ConfigurationProvider::UpdateConfigurationValue`; a
//!   settings file edited externally is picked up on the next terminal create
//!   or config write.
//! - The built-in `land.default` profile provider is not stored in
//!   `ProviderRegistration`; it is resolved from the `defaultProfile` field of
//!   `Terminal.GetProviders` by the Sky bridge, so it does not appear in the
//!   extension provider list and cannot be unregistered.
//! - The PowerShell script emits prompt/cwd/env sequences with the nonce but
//!   does not install command-execution (`C`/`D`) hooks; bash/zsh/fish emit
//!   those through their shell hooks.
//! - This file also holds the replay-buffer helpers (`AppendTerminalOutput`,
//!   `Fn`, `RemoveTerminalOutputBuffer`) and their statics beside the trait
//!   impl.
//! - Terminal profile, link, quick-fix and completion registrations and their
//!   callback phases are process-local and are not persisted; a restart loses
//!   them until the extension host re-registers.
//! - Phase entries are cleared by the matching unregister arms and by
//!   `ClearTerminalProviderPhases`, which `OrphanProvider::Clear_On_Reconnect`
//!   calls when a new Cocoon channel opens, so a restart does not leave stale
//!   rows from the dead extension host.
//! - Terminal state and process events are delivered out-of-band
//!   (`$acceptTerminal*` to Cocoon and `sky://terminal/*` to Sky); the
//!   `window.onDid*Terminal` subscriptions live in `WindowProvider` and record
//!   handles in the reserved `SubscriptionProvider` registry (bookkeeping only,
//!   no delivery).
//! - Extension-owned pseudoterminals have no OS process: they stay out of
//!   `ActiveTerminals` and the native PTY replay buffer, so
//!   `GetTerminalProcessID` returns `None`, `localPty:listProcesses` does not
//!   list them and `DisposeTerminal` is the only native-path operation that
//!   touches the registry. `sky://terminal/create` for extension terminals
//!   still uses the 20 ms deferral so the workbench `_ptys.set` wins the ready
//!   race; the `$acceptTerminalOpened` notification is sent synchronously
//!   instead.
//! - Selection, title, shell-type and cwd-change notifications are emitted by
//!   `IPC::WindServiceHandlers::Terminal::TerminalRouter` (native terminal
//!   property updates) and the Sky bridge (`onAnyInstanceSelectionChange`);
//!   this provider only owns the process input/resize/shutdown path.
//! - This provider does not send `$acceptProcessAckDataEvent` or
//!   `$acceptProcessRequestLatency`: the compiled
//!   `mainThreadTerminalService.js` has no caller for either. The Sky terminal
//!   bridge forwards `$acceptProcessAckDataEvent` for custom-PTY extension
//!   terminals; `$acceptProcessRequestLatency` remains unsent.

use std::{
	io::Write,
	sync::{Arc, OnceLock},
};

use bbtree::BBTreeMap;
use Common::{
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{Provider::Trait as _, SkyEvent},
	LanguageFeature::DTO::ProviderType,
	Terminal,
	Terminal::Provider::Trait as _,
};
use async_trait::async_trait;
use parking_lot::Mutex;
use portable_pty::{
	CommandBuilder,
	MasterPty,
	NativePtySystem,
	PtySize,
	PtySystem,
};
use serde_json::{Value, json};
use tauri::Emitter;
use tokio::sync::mpsc as TokioMPSC;

use super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::{
	ApplicationState::DTO::{
		ProviderRegistrationDTO::ProviderRegistrationDTO,
		TerminalStateDTO::TerminalStateDTO,
	},
	IPC::SkyEmit::LogSkyEmit,
	dev_log,
};

// Per-terminal recent-output buffer. The PTY reader task races SkyBridge's
// `listen("sky://terminal/data", ...)` install: in the bundled-electron
// profile, the shell's first prompt + any startup chatter (zsh's MOTD,
// `direnv` exports, fish's greeting, ...) fires within ~50 ms of
// `localPty:createProcess` while Sky's bundle is still parsing for ~1500 ms.
// Without buffering, those bytes vanish and the user sees an empty pane
// until they type something to coax fresh output. We buffer up to
// `MaxBufferedBytes` per terminal and replay on `sky:replay-events`.
// The buffer is bounded; on overflow we drop oldest bytes (keep the most
// recent suffix). 64 KB is enough for ~600 lines of typical zsh/bash
// startup; tail-cropping preserves the prompt the user actually needs to
// see.
/// Maximum bytes kept per terminal in the replay buffer.
const MaxBufferedBytes:usize = 64 * 1024;

/// Process-wide replay buffers keyed by terminal id.
static OutputBuffer:OnceLock<BBTreeMap<u64, Vec<u8>>> = OnceLock::new();

/// Returns the initialised replay-buffer map.
fn TerminalOutputBuffer() -> &'static BBTreeMap<u64, Vec<u8>> {
	OutputBuffer.get_or_init(BBTreeMap::new)
}

/// Appends `Bytes` to the terminal's replay buffer, dropping the oldest bytes
/// when the buffer exceeds `MaxBufferedBytes`.
pub(crate) fn AppendTerminalOutput(TerminalID:u64, Bytes:&[u8]) {
	let Map = TerminalOutputBuffer();

	let _ = Map.update_or_insert(TerminalID, Vec::new(), |_, Entry, _| {
		Entry.extend_from_slice(Bytes);

		// Drop oldest if over cap. Keep the trailing MaxBufferedBytes so
		// the prompt + most-recent context survive.
		if Entry.len() > MaxBufferedBytes {
			let DropCount = Entry.len() - MaxBufferedBytes;

			Entry.drain(..DropCount);
		}
	});
}

/// Returns all buffered terminal output for replay - each entry is a
/// `(terminal_id, bytes)` pair. Called on `sky:replay-events` to
/// recover output that arrived before SkyBridge's listener was installed.
pub fn Fn() -> Vec<(u64, Vec<u8>)> {
	TerminalOutputBuffer().range_cloned::<u64, _>(..).collect()
}

/// Drops the replay buffer for `TerminalID`.
pub(crate) fn RemoveTerminalOutputBuffer(TerminalID:u64) {
	TerminalOutputBuffer().remove(&TerminalID);
}

/// One extension-owned pseudoterminal (no native PTY is spawned).
#[derive(Clone)]
struct ExtensionTerminal {
	/// The extension host's UUID terminal id, when supplied.
	ExtHostTerminalId:Option<String>,
}

/// Extension-owned pseudoterminals keyed by the host terminal id.
static ExtensionTerminals:OnceLock<BBTreeMap<u64, ExtensionTerminal>> =
	OnceLock::new();

/// Maps an ext host terminal id to the host terminal id that already owns it.
static ExtHostTerminalOwners:OnceLock<BBTreeMap<String, u64>> = OnceLock::new();

/// Returns the extension-pseudoterminal registry.
fn ExtensionTerminalMap() -> &'static BBTreeMap<u64, ExtensionTerminal> {
	ExtensionTerminals.get_or_init(BBTreeMap::new)
}

/// Returns the ext-host-id -> host-id ownership map.
fn ExtHostTerminalOwnerMap() -> &'static BBTreeMap<String, u64> {
	ExtHostTerminalOwners.get_or_init(BBTreeMap::new)
}

/// Whether `TerminalID` is an extension-owned pseudoterminal.
fn IsExtensionTerminal(TerminalID:u64) -> bool {
	ExtensionTerminalMap().read(&TerminalID, |_, _| ()).is_some()
}

/// Returns the host terminal id already owned by `ExtHostTerminalId`.
fn HostIdForExtHostTerminal(ExtHostTerminalId:&str) -> Option<u64> {
	if ExtHostTerminalId.is_empty() {
		return None;
	}

	ExtHostTerminalOwnerMap().read(&ExtHostTerminalId.to_string(), |_, ID| *ID)
}

/// Records the ext-host-id -> host-id ownership mapping.
fn RememberExtHostTerminal(ExtHostTerminalId:&str, TerminalID:u64) {
	if !ExtHostTerminalId.is_empty() {
		let _ = ExtHostTerminalOwnerMap()
			.insert(ExtHostTerminalId.to_string(), TerminalID);
	}
}

/// Drops the ext-host-id ownership mapping for one terminal.
fn ForgetExtHostTerminal(ExtHostTerminalId:Option<&str>) {
	if let Some(ExtHostTerminalId) = ExtHostTerminalId {
		if !ExtHostTerminalId.is_empty() {
			let _ = ExtHostTerminalOwnerMap()
				.remove(&ExtHostTerminalId.to_string());
		}
	}
}

/// Removes an extension terminal from the registry; returns whether it existed.
pub(crate) fn RemoveExtensionTerminal(TerminalID:u64) -> bool {
	match ExtensionTerminalMap().remove(&TerminalID) {
		Some(Entry) => {
			ForgetExtHostTerminal(Entry.ExtHostTerminalId.as_deref());

			true
		},

		None => false,
	}
}

/// Builds the `$acceptTerminalOpened` payload from creation options.
fn OpenedPayloadOf(
	TerminalID:u64,

	Name:&str,

	Pid:Option<i64>,

	ExtHostTerminalId:Option<&str>,

	OptionsValue:&Value,
) -> Value {
	let mut Payload:serde_json::Map<String, Value> = serde_json::Map::new();

	Payload.insert("id".to_string(), json!(TerminalID));

	Payload.insert("name".to_string(), json!(Name));

	if let Some(Pid) = Pid {
		if Pid != 0 {
			Payload.insert("pid".to_string(), json!(Pid));
		}
	}

	if let Some(ExtHostTerminalId) = ExtHostTerminalId {
		if !ExtHostTerminalId.is_empty() {
			Payload.insert(
				"extHostTerminalId".to_string(),
				json!(ExtHostTerminalId),
			);
		}
	}

	if let Some(Value) =
		OptionsValue.get("shellPath").or_else(|| OptionsValue.get("executable"))
	{
		Payload.insert("executable".to_string(), Value.clone());
	}

	if let Some(Value) =
		OptionsValue.get("shellArgs").or_else(|| OptionsValue.get("args"))
	{
		Payload.insert("args".to_string(), Value.clone());
	}

	for (Target, Source) in [
		("cwd", "cwd"),
		("env", "env"),
		("hideFromUser", "hideFromUser"),
		("titleTemplate", "titleTemplate"),
	] {
		if let Some(Value) = OptionsValue.get(Source) {
			Payload.insert(Target.to_string(), Value.clone());
		}
	}

	Value::Object(Payload)
}

/// Sends one reverse notification to Cocoon through the IPC provider.
async fn SendCocoonNotification(
	Provider:&Arc<dyn IPC::Provider::Trait>,

	Method:&str,

	Payload:Value,
) {
	if let Err(Error) = Provider
		.SendNotificationToSideCar(
			"cocoon-main".to_string(),
			Method.to_string(),
			Payload,
		)
		.await
	{
		dev_log!(
			"terminal",
			"warn: [TerminalProvider] {} notify failed: {}",
			Method,
			Error
		);
	}
}

/// Sends the default and automation terminal profiles.
///
/// Returns whether the notification was accepted by Cocoon. The ext host fires
/// `env.onDidChangeShell` only when the default profile path changed.
async fn SendDefaultProfile(
	Provider:&Arc<dyn IPC::Provider::Trait>,

	DefaultProfile:&super::Terminal::ResolvedProfile,

	AutomationProfile:&super::Terminal::ResolvedProfile,
) -> bool {
	let Payload = json!([
		{
			"args": DefaultProfile.Args,
			"name": DefaultProfile.Name,
			"path": DefaultProfile.Path
		},

		{
			"args": AutomationProfile.Args,
			"name": AutomationProfile.Name,
			"path": AutomationProfile.Path
		}
	]);

	match Provider
		.SendNotificationToSideCar(
			"cocoon-main".to_string(),
			"$acceptDefaultProfile".to_string(),
			Payload,
		)
		.await
	{
		Ok(()) => true,

		Err(Error) => {
			dev_log!(
				"terminal",
				"warn: [TerminalProvider] $acceptDefaultProfile notify failed: {}",
				Error
			);

			false
		},
	}
}

/// Process-wide phase of the default-profile state machine
/// (`ShellResolved -> ProfileSelected -> ChangedNotified`).
static DefaultProfilePhaseStore:OnceLock<BBTreeMap<String, String>> =
	OnceLock::new();

/// Returns the default-profile phase map.
fn DefaultProfilePhaseMap() -> &'static BBTreeMap<String, String> {
	DefaultProfilePhaseStore.get_or_init(BBTreeMap::new)
}

/// Records the current default-profile state-machine phase.
pub(crate) fn MarkDefaultProfilePhase(Phase:&str) {
	let _ = DefaultProfilePhaseMap()
		.insert("defaultProfile".to_string(), Phase.to_string());
}

/// Returns the current default-profile phase, if any.
pub(crate) fn DefaultProfilePhase() -> Option<String> {
	DefaultProfilePhaseMap()
		.read(&"defaultProfile".to_string(), |_, Phase| Phase.clone())
}

/// Shell path last accepted by Cocoon through `$acceptDefaultProfile`.
static LastNotifiedShell:OnceLock<Mutex<Option<String>>> = OnceLock::new();

/// Returns the last-notified-shell slot.
fn LastNotifiedShellSlot() -> &'static Mutex<Option<String>> {
	LastNotifiedShell.get_or_init(|| Mutex::new(None))
}

/// Advances the state machine and sends `$acceptDefaultProfile`.
///
/// When `OnlyWhenChanged` is true the notification is skipped (and
/// `ChangedNotified` is not recorded) when the resolved default shell path
/// matches the last one Cocoon accepted.
async fn AnnounceDefaultProfile(
	Environment:&MountainEnvironment,

	DefaultProfile:&super::Terminal::ResolvedProfile,

	AutomationProfile:&super::Terminal::ResolvedProfile,

	OnlyWhenChanged:bool,
) -> bool {
	MarkDefaultProfilePhase("ShellResolved");

	MarkDefaultProfilePhase("ProfileSelected");

	if OnlyWhenChanged {
		let Same = LastNotifiedShellSlot().lock().as_deref()
			== Some(DefaultProfile.Path.as_str());

		if Same {
			return false;
		}
	}

	let Provider:Arc<dyn IPC::Provider::Trait> = Environment.Require();

	let Sent =
		SendDefaultProfile(&Provider, DefaultProfile, AutomationProfile).await;

	if Sent {
		*LastNotifiedShellSlot().lock() = Some(DefaultProfile.Path.clone());

		MarkDefaultProfilePhase("ChangedNotified");
	}

	Sent
}

/// Announces the resolved default and automation profiles at Cocoon init.
///
/// Called once the gRPC connection is established so the ext host has a real
/// default shell before the first terminal is created. Returns whether the
/// notification was accepted.
pub(crate) async fn SendDefaultProfileAtInit(
	Environment:&MountainEnvironment,
) -> bool {
	let (DefaultProfile, AutomationProfile) =
		super::MountainEnvironment::EnvironmentProvider::ResolveTerminalProfiles(
			Environment,
		)
		.await;

	AnnounceDefaultProfile(
		Environment,
		&DefaultProfile,
		&AutomationProfile,
		false,
	)
	.await
}

/// Re-resolves the default profile after a `terminal.integrated.*`
/// configuration change and announces it when the shell changed.
///
/// The ext host's `$acceptDefaultProfile` fires `env.onDidChangeShell` for a
/// changed default profile path. Returns whether a notification was sent.
pub(crate) async fn SendDefaultProfileChanged(
	Environment:&MountainEnvironment,
) -> bool {
	let (DefaultProfile, AutomationProfile) =
		super::MountainEnvironment::EnvironmentProvider::ResolveTerminalProfiles(
			Environment,
		)
		.await;

	AnnounceDefaultProfile(
		Environment,
		&DefaultProfile,
		&AutomationProfile,
		true,
	)
	.await
}

/// Seeds the extension host with the registered environment-variable
/// collections (`$initEnvironmentVariableCollections`) when any exist.
async fn SendEnvironmentVariableCollections(
	Provider:&Arc<dyn IPC::Provider::Trait>,
) {
	let Collections = super::TerminalEnvironmentCollection::Serialize();

	let HasEntries =
		Collections.as_array().map(|Items| !Items.is_empty()).unwrap_or(false);

	if HasEntries {
		SendCocoonNotification(
			Provider,
			"$initEnvironmentVariableCollections",
			Collections,
		)
		.await;
	}
}

/// Sends `$startExtensionTerminal` and awaits the ext host's acknowledgement.
async fn StartExtensionTerminal(
	Provider:&Arc<dyn IPC::Provider::Trait>,

	TerminalID:u64,
) {
	if let Err(Error) = Provider
		.SendRequestToSideCar(
			"cocoon-main".to_string(),
			"$startExtensionTerminal".to_string(),
			json!([TerminalID]),
			5000,
		)
		.await
	{
		dev_log!(
			"terminal",
			"warn: [TerminalProvider] $startExtensionTerminal failed ID={}: {}",
			TerminalID,
			Error
		);
	}
}

/// Refuses a zero provider handle for a terminal provider registration.
fn RequireProviderHandle(ProviderHandle:u32) -> Result<(), Error_Common::Enum> {
	if ProviderHandle == 0 {
		return Err(Error_Common::Enum::InvalidArgument {
			ArgumentName:"ProviderHandle".into(),
			Reason:
				"A terminal provider registration requires a non-zero handle"
					.into(),
		});
	}

	Ok(())
}

/// Process-wide lifecycle phases for the terminal provider callback families.
///
/// The state machine is `ProviderRegistered -> Requested -> Reply ->
/// Activated`: registration is recorded by the `Terminal.Register*Provider` /
/// `Terminal.StartLinkProvider` Track arms, `Requested` when a `$provide*`
/// sender starts a Cocoon request, `Reply` when the ext host answers, and
/// `Activated` for the callbacks that have a follow-up activation step
/// (`$activateLink` and `$createContributedProfileTerminal`). Completion and
/// quick-fix callbacks have no activation callback, so they end at `Reply`.
static TerminalProviderPhaseStore:OnceLock<BBTreeMap<String, String>> =
	OnceLock::new();

/// Returns the process-wide provider phase map.
fn TerminalProviderPhaseMap() -> &'static BBTreeMap<String, String> {
	TerminalProviderPhaseStore.get_or_init(BBTreeMap::new)
}

/// Returns the stable phase key for one terminal provider callback family.
pub(crate) fn TerminalProviderPhaseKey(Kind:&str, ProviderID:&str) -> String {
	if ProviderID.is_empty() {
		Kind.to_string()
	} else {
		format!("{}:{}", Kind, ProviderID)
	}
}

/// Records one phase transition for a terminal provider callback family.
pub(crate) fn MarkTerminalProviderPhase(Key:&str, Phase:&str) {
	let _ =
		TerminalProviderPhaseMap().insert(Key.to_string(), Phase.to_string());
}

/// Drops a provider's phase entry when the registration is removed.
pub(crate) fn ForgetTerminalProviderPhase(Key:&str) {
	let _ = TerminalProviderPhaseMap().remove(&Key.to_string());
}

/// Drops every terminal-provider phase row.
///
/// Called when a new Cocoon channel opens: the restarted extension host owns
/// no registrations yet, so any remaining row belongs to the dead host and
/// would otherwise survive until that provider re-registers or unregisters.
pub(crate) fn ClearTerminalProviderPhases() {
	let Keys:Vec<String> = TerminalProviderPhaseMap()
		.range_cloned::<String, _>(..)
		.map(|(Key, _)| Key)
		.collect();

	for Key in Keys {
		let _ = TerminalProviderPhaseMap().remove(&Key);
	}
}

/// Returns every tracked provider phase as `[{ key, phase }]` in key order.
pub(crate) fn TerminalProviderPhasesSnapshot() -> Vec<Value> {
	TerminalProviderPhaseMap()
		.range_cloned::<String, _>(..)
		.map(|(Key, Phase)| json!({ "key": Key, "phase": Phase }))
		.collect()
}

/// Returns whether any terminal-link provider is registered.
fn HasTerminalLinkProvider(Environment:&MountainEnvironment) -> bool {
	Environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.GetProviders()
		.values()
		.any(|Dto| matches!(Dto.ProviderType, ProviderType::Enum::TerminalLink))
}

/// Returns whether a terminal-profile provider is registered for `ProviderID`.
fn HasTerminalProfileProvider(
	Environment:&MountainEnvironment,

	ProviderID:&str,
) -> bool {
	Environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.GetProviders()
		.values()
		.any(|Dto| {
			matches!(Dto.ProviderType, ProviderType::Enum::TerminalProfile)
				&& Dto
					.Options
					.as_ref()
					.and_then(|Options| Options.get("providerId"))
					.and_then(Value::as_str)
					== Some(ProviderID)
		})
}

/// Returns whether a terminal-completion provider is registered for
/// `ProviderID`.
fn HasTerminalCompletionProvider(
	Environment:&MountainEnvironment,

	ProviderID:&str,
) -> bool {
	Environment
		.ApplicationState
		.Feature
		.MainThread
		.Services
		.TerminalCompletionProviders
		.Values()
		.iter()
		.any(|Entry| {
			Entry.get("providerId").and_then(Value::as_str) == Some(ProviderID)
		})
}

/// Returns whether a terminal quick-fix provider is registered for
/// `ProviderID`.
fn HasTerminalQuickFixProvider(
	Environment:&MountainEnvironment,

	ProviderID:&str,
) -> bool {
	Environment
		.ApplicationState
		.Feature
		.MainThread
		.Services
		.TerminalQuickFixProviders
		.Values()
		.iter()
		.any(|Entry| {
			Entry.get("providerId").and_then(Value::as_str) == Some(ProviderID)
		})
}

/// Sends one terminal provider callback request to `cocoon-main` and awaits
/// the ext host's reply.
async fn SendTerminalProviderRequest(
	Environment:&MountainEnvironment,

	Method:&str,

	Parameters:Value,
) -> Result<Value, Error_Common::Enum> {
	let Provider:Arc<dyn IPC::Provider::Trait> = Environment.Require();

	Provider
		.SendRequestToSideCar(
			"cocoon-main".to_string(),
			Method.to_string(),
			Parameters,
			30_000,
		)
		.await
}

/// Forwards `$provideLinks(terminalId, line)` to the extension host.
///
/// Returns `[]` when no terminal-link provider is registered (the workbench
/// sees the same empty answer it would get from an ext host with zero link
/// providers); a transport failure is returned as `IPCError`.
pub(crate) async fn ProvideTerminalLinks(
	Environment:&MountainEnvironment,

	TerminalID:u64,

	Line:String,
) -> Result<Value, Error_Common::Enum> {
	if !HasTerminalLinkProvider(Environment) {
		return Ok(json!([]));
	}

	let Key = TerminalProviderPhaseKey("link", "");

	MarkTerminalProviderPhase(&Key, "Requested");

	let Reply = SendTerminalProviderRequest(
		Environment,
		"$provideLinks",
		json!([TerminalID, Line]),
	)
	.await?;

	MarkTerminalProviderPhase(&Key, "Reply");

	Ok(Reply)
}

/// Forwards `$activateLink(terminalId, linkId)` to the extension host.
pub(crate) async fn ActivateTerminalLink(
	Environment:&MountainEnvironment,

	TerminalID:u64,

	LinkID:u64,
) -> Result<(), Error_Common::Enum> {
	if !HasTerminalLinkProvider(Environment) {
		return Err(Error_Common::Enum::InvalidArgument {
			ArgumentName:"TerminalLinkProvider".into(),
			Reason:"no terminal link provider is registered".into(),
		});
	}

	let Key = TerminalProviderPhaseKey("link", "");

	MarkTerminalProviderPhase(&Key, "Requested");

	let Provider:Arc<dyn IPC::Provider::Trait> = Environment.Require();

	Provider
		.SendNotificationToSideCar(
			"cocoon-main".to_string(),
			"$activateLink".to_string(),
			json!([TerminalID, LinkID]),
		)
		.await?;

	MarkTerminalProviderPhase(&Key, "Reply");

	MarkTerminalProviderPhase(&Key, "Activated");

	Ok(())
}

/// Forwards `$provideTerminalCompletions(providerId, options)` to the
/// extension host.
pub(crate) async fn ProvideTerminalCompletions(
	Environment:&MountainEnvironment,

	ProviderID:String,

	Options:Value,
) -> Result<Value, Error_Common::Enum> {
	if !HasTerminalCompletionProvider(Environment, &ProviderID) {
		return Err(Error_Common::Enum::InvalidArgument {
			ArgumentName:"TerminalCompletionProvider".into(),
			Reason:format!(
				"no terminal completion provider is registered for id '{}'",
				ProviderID
			),
		});
	}

	let Key = TerminalProviderPhaseKey("completion", &ProviderID);

	MarkTerminalProviderPhase(&Key, "Requested");

	let Reply = SendTerminalProviderRequest(
		Environment,
		"$provideTerminalCompletions",
		json!([ProviderID, Options]),
	)
	.await?;

	MarkTerminalProviderPhase(&Key, "Reply");

	Ok(Reply)
}

/// Forwards `$provideTerminalQuickFixes(providerId, matchResult)` to the
/// extension host.
pub(crate) async fn ProvideTerminalQuickFixes(
	Environment:&MountainEnvironment,

	ProviderID:String,

	MatchResult:Value,
) -> Result<Value, Error_Common::Enum> {
	if !HasTerminalQuickFixProvider(Environment, &ProviderID) {
		return Err(Error_Common::Enum::InvalidArgument {
			ArgumentName:"TerminalQuickFixProvider".into(),
			Reason:format!(
				"no terminal quick-fix provider is registered for id '{}'",
				ProviderID
			),
		});
	}

	let Key = TerminalProviderPhaseKey("quickFix", &ProviderID);

	MarkTerminalProviderPhase(&Key, "Requested");

	let Reply = SendTerminalProviderRequest(
		Environment,
		"$provideTerminalQuickFixes",
		json!([ProviderID, MatchResult]),
	)
	.await?;

	MarkTerminalProviderPhase(&Key, "Reply");

	Ok(Reply)
}

/// Forwards `$createContributedProfileTerminal(providerId, options)` to the
/// extension host and marks the profile provider `Activated` once the ext
/// host accepted the request.
pub(crate) async fn CreateContributedProfileTerminal(
	Environment:&MountainEnvironment,

	ProviderID:String,

	Options:Value,
) -> Result<Value, Error_Common::Enum> {
	// Built-in default profile: the workbench registers `land.default` as its
	// internal default profile provider, so resolve the shell here instead of
	// forwarding to the extension host (which has no such provider).
	if ProviderID == "land.default" {
		let Key = TerminalProviderPhaseKey("profile", &ProviderID);

		MarkTerminalProviderPhase(&Key, "ProviderRegistered");

		MarkTerminalProviderPhase(&Key, "Requested");

		let (DefaultProfile, _) =
			super::MountainEnvironment::EnvironmentProvider::ResolveTerminalProfiles(
				Environment,
			)
			.await;

		// A generated ext-host terminal id lets the Sky bridge create the
		// workbench instance for the native terminal (the same path a native
		// extension terminal takes); the later `localPty:createProcess` for
		// that id reuses this host terminal instead of spawning a second PTY.
		let ExtHostTerminalId =
			format!("land.default.{}", uuid::Uuid::new_v4());

		let Reply = Environment
			.CreateTerminal(json!({
				"extHostTerminalId": ExtHostTerminalId,
				"name": DefaultProfile.Name,
				"shellArgs": DefaultProfile.Args,
				"shellPath": DefaultProfile.Path,
			}))
			.await?;

		MarkTerminalProviderPhase(&Key, "Reply");

		MarkTerminalProviderPhase(&Key, "Activated");

		return Ok(Reply);
	}

	if !HasTerminalProfileProvider(Environment, &ProviderID) {
		return Err(Error_Common::Enum::InvalidArgument {
			ArgumentName:"TerminalProfileProvider".into(),
			Reason:format!(
				"no terminal profile provider is registered for id '{}'",
				ProviderID
			),
		});
	}

	let Key = TerminalProviderPhaseKey("profile", &ProviderID);

	MarkTerminalProviderPhase(&Key, "Requested");

	let Reply = SendTerminalProviderRequest(
		Environment,
		"$createContributedProfileTerminal",
		json!([ProviderID, Options]),
	)
	.await?;

	MarkTerminalProviderPhase(&Key, "Reply");

	MarkTerminalProviderPhase(&Key, "Activated");

	Ok(Reply)
}

// Still pending: terminal profile resolution + env var management beyond the
// EnvironmentVariableCollection pass, colour schemes, bell / visual
// notifications, in-pane search, reconnect for crashed processes, tab +
// split-view, process tree, font config. Implemented below: PTY spawn with
// shell integration (OSC 633), env inheritance + collection application,
// input/output/exit tasks, replay buffer, resize (PtySize) and exit
// notification.
#[async_trait]
impl Terminal::Provider::Trait for MountainEnvironment {
	/// Creates a new terminal instance, spawns a PTY, and manages its I/O.
	async fn CreateTerminal(
		&self,

		OptionsValue:Value,
	) -> Result<Value, Error_Common::Enum> {
		let (DefaultProfile, AutomationProfile) =
			super::MountainEnvironment::EnvironmentProvider::ResolveTerminalProfiles(
				self,
			)
			.await;

		let DefaultShell = DefaultProfile.Path.clone();

		// Apply the configured default profile's args when the launch options
		// do not pin their own shell or arguments.
		let mut StateOptions = OptionsValue.clone();

		if StateOptions.get("shellPath").is_none()
			&& StateOptions.get("shellArgs").is_none()
			&& !DefaultProfile.Args.is_empty()
		{
			if let Some(Object) = StateOptions.as_object_mut() {
				Object.insert(
					"shellArgs".to_string(),
					json!(DefaultProfile.Args),
				);
			}
		}

		let Name = M!(OptionsValue |> Key("name") |> Texted |> Or("terminal") |> Genic);

		let ExtHostTerminalId:Option<String> = M!(OptionsValue
			|> Key("extHostTerminalId")
			|> Texted
			|> Map(|Each| Each.to_string()));

		let IsExtensionCustomPty = M!(OptionsValue |> Key("isExtensionCustomPtyTerminal") |> Flagged |> Or(false));

		let IPCProvider:Arc<dyn IPC::Provider::Trait> = self.Require();

		// A `localPty:createProcess` follow-up for a terminal the ext host
		// already created carries the same `extHostTerminalId`; reuse the host
		// id instead of spawning a second PTY or emitting a second open.
		if let Some(ExtHostId) = ExtHostTerminalId.as_deref() {
			if let Some(ExistingID) = HostIdForExtHostTerminal(ExtHostId) {
				let ExistingPid = self
					.ApplicationState
					.Feature
					.Terminals
					.with_active(|Map| {
						Map.read(&ExistingID, |_, Entry| {
							Entry.lock().OSProcessIdentifier
						})
					})
					.flatten();

				dev_log!(
					"terminal",
					"[TerminalProvider] Reusing terminal ID {} for ext host terminal {}",
					ExistingID,
					ExtHostId
				);

				return Ok(json!({
					"id": ExistingID,
					"name": &Name,
					"pid": ExistingPid,
				}));
			}
		}

		// Extension-owned pseudoterminal: no native PTY is spawned. The ext
		// host owns the process; this provider only forwards input/resize/
		// shutdown to it and mirrors output through the existing Sky channels.
		if IsExtensionCustomPty {
			let ExtensionID = self.ApplicationState.GetNextTerminalIdentifier();

			let _ = ExtensionTerminalMap().insert(
				ExtensionID,
				ExtensionTerminal {
					ExtHostTerminalId:ExtHostTerminalId.clone(),
				},
			);

			if let Some(ExtHostId) = ExtHostTerminalId.as_deref() {
				RememberExtHostTerminal(ExtHostId, ExtensionID);
			}

			SendEnvironmentVariableCollections(&IPCProvider).await;

			AnnounceDefaultProfile(
				self,
				&DefaultProfile,
				&AutomationProfile,
				false,
			)
			.await;

			SendCocoonNotification(
				&IPCProvider,
				"$acceptTerminalOpened",
				OpenedPayloadOf(
					ExtensionID,
					&Name,
					Some(-1),
					ExtHostTerminalId.as_deref(),
					&OptionsValue,
				),
			)
			.await;

			StartExtensionTerminal(&IPCProvider, ExtensionID).await;

			let CreateAppHandle = self.ApplicationHandle.clone();

			let CreateTermID = ExtensionID;

			let CreateName = Name.clone();

			let CreateExtHostId = ExtHostTerminalId.clone();

			tokio::spawn(async move {
				tokio::time::sleep(std::time::Duration::from_millis(20)).await;

				let CreatePayload = json!({
					"extHostTerminalId": CreateExtHostId,
					"id": CreateTermID,
					"isExtensionTerminal": true,
					"name": CreateName,
					"pid": 0,
				});

				match LogSkyEmit(
					&CreateAppHandle,
					SkyEvent::Enum::TerminalCreate.AsStr(),
					CreatePayload,
				) {
					Err(Error) => {
						dev_log!(
							"terminal",
							"warn: [TerminalProvider] sky://terminal/create emit \
							 failed for extension terminal ID {}: {}",
							CreateTermID,
							Error
						);
					},

					Ok(_) => {},
				}
			});

			dev_log!(
				"terminal",
				"[TerminalProvider] extension terminal created ID: {}, Name: '{}'",
				ExtensionID,
				Name
			);

			return Ok(json!({ "id": ExtensionID, "name": &Name, "pid": 0 }));
		}

		let TerminalIdentifier =
			self.ApplicationState.GetNextTerminalIdentifier();

		dev_log!(
			"terminal",
			"[TerminalProvider] Creating terminal ID: {}, Name: '{}'",
			TerminalIdentifier,
			Name
		);

		let mut TerminalState = TerminalStateDTO::Create(
			TerminalIdentifier,
			Name.clone(),
			&StateOptions,
			DefaultShell.clone(),
		)
		.map_err(|e| {
			Error_Common::Enum::ConfigurationLoad {
				Description:format!("Failed to create terminal state: {}", e),
			}
		})?;

		let PtySystem = NativePtySystem::default();

		let PtyPair =
			PtySystem.openpty(PtySize::default()).map_err(|Error| {
				Error_Common::Enum::IPCError {
					Description:format!("Failed to open PTY: {}", Error),
				}
			})?;

		let mut Command = CommandBuilder::new(&TerminalState.ShellPath);

		// Inherit the parent process environment so the spawned shell
		// sees `PATH`, `HOME`, etc. unchanged from Mountain's view. The
		// EnvironmentVariableCollection pass below then mutates on top
		// of this snapshot, matching upstream's `mergedCollection.apply`
		// behaviour where extension-supplied env stacks on the
		// inherited base.
		//
		// Filter out internal VS Code / Electron host variables that are
		// meaningful only inside the extension-host process and would
		// confuse or break child programs that inherit them:
		//   VSCODE_*        - extension-host IPC sockets, auth tokens, PID
		//   ELECTRON_*      - Chromium/Electron renderer flags, node paths
		//   ELECTRON_RUN_AS_NODE - makes Electron behave as plain Node.js
		// These are stripped here so a user-facing terminal shell starts
		// clean, the same way VS Code's upstream ptyService filters them
		// before spawning shells (ptyService.ts § `getEnvironment`).
		let mut MergedEnvironment:std::collections::HashMap<String, String> =
			std::env::vars()
				.filter(|(Key, _)| {
					!Key.starts_with("VSCODE_") && !Key.starts_with("ELECTRON_")
				})
				.collect();

		// Terminal identity keys upstream's workbench adds before the pty
		// host spawns the shell (`addTerminalEnvironmentKeys`). A
		// GUI-launched Mountain inherits neither from its launcher.
		MergedEnvironment.insert("TERM_PROGRAM".into(), "vscode".into());

		MergedEnvironment.insert("COLORTERM".into(), "truecolor".into());

		// Apply every extension's registered EnvironmentVariableCollection
		// mutations BEFORE shell integration so the integration's env
		// (which extensions never see) takes precedence on conflicts -
		// no extension should be able to break the OSC 633 inputs.
		super::TerminalEnvironmentCollection::ApplyToEnvironment(
			&mut MergedEnvironment,
		);

		// Match upstream's pty host (`node-pty` `name: 'xterm-256color'`):
		// TERM in Mountain's own environment is whatever launched the app
		// (often `dumb` from a supervisor or agent shell). A `dumb`
		// terminal makes zsh's async prompt redraw (`zle .reset-prompt`)
		// reprint the prompt on a new line instead of in place, which the
		// user sees as two prompts on terminal startup. Give the shell a
		// capable terminal type on Unix.
		if !cfg!(windows) {
			MergedEnvironment.insert("TERM".into(), "xterm-256color".into());
		}

		// Apply shell integration injection (OSC 633 command tracking).
		// Mutates args and env vars before the PTY is spawned; no-op when
		// the shell is unsupported or LAND_SHELL_INTEGRATION=0 is set.
		match super::Terminal::Compute(
			&self.ApplicationHandle,
			&TerminalState.ShellPath,
		) {
			Some(Injection) => {
				for (Key, Val) in Injection.EnvironmentVariables {
					MergedEnvironment.insert(Key, Val);
				}

				// Prepend-args come before any user-supplied args (rare but
				// important for interpreters that parse flags positionally).
				let mut AllArgs = Injection.PrependArgs;

				AllArgs.extend(TerminalState.ShellArguments.iter().cloned());

				AllArgs.extend(Injection.AppendArgs);

				Command.args(&AllArgs);
			},

			None => {
				Command.args(&TerminalState.ShellArguments);
			},
		}

		// Per-terminal shell-integration nonce. The injected scripts read
		// `VSCODE_NONCE` and include it on OSC 633 env sequences; Sky stores
		// the same value from the create payload and trusts only matching
		// reports.
		let ShellIntegrationNonce = format!(
			"{:016x}{:016x}",
			rand::random::<u64>(),
			rand::random::<u64>()
		);

		MergedEnvironment
			.insert("VSCODE_NONCE".into(), ShellIntegrationNonce.clone());

		// Apply the merged env to the child process. `portable-pty`'s
		// CommandBuilder doesn't have `envs(IntoIterator)`, so iterate.
		for (Key, Val) in &MergedEnvironment {
			Command.env(Key, Val);
		}

		match &TerminalState.CurrentWorkingDirectory {
			Some(CWD) => {
				Command.cwd(CWD);
			},

			None => {},
		}

		let mut ChildProcess =
			PtyPair.slave.spawn_command(Command).map_err(|Error| {
				Error_Common::Enum::IPCError {
					Description:format!(
						"Failed to spawn shell process: {}",
						Error
					),
				}
			})?;

		TerminalState.OSProcessIdentifier = ChildProcess.process_id();

		let mut PTYWriter = PtyPair.master.take_writer().map_err(|Error| {
			Error_Common::Enum::FileSystemIO {
				Description:format!("Failed to take PTY writer: {}", Error),

				Path:"pty master".into(),
			}
		})?;

		let (InputTransmitter, mut InputReceiver) =
			TokioMPSC::channel::<String>(32);

		// Clone the sender before moving it into TerminalState so the PTY
		// output reader task can auto-reply to matching output chunks.
		let AutoReplySender = InputTransmitter.clone();

		TerminalState.PTYInputTransmitter = Some(InputTransmitter);

		tokio::spawn(async move {
			while let Some(Data) = InputReceiver.recv().await {
				match PTYWriter.write_all(Data.as_bytes()) {
					Err(Error) => {
						dev_log!(
							"terminal",
							"error: [TerminalProvider] PTY write failed for \
							 ID {}: {}",
							TerminalIdentifier,
							Error
						);

						break;
					},

					Ok(_) => {},
				}
			}
		});

		let mut PTYReader =
			PtyPair.master.try_clone_reader().map_err(|Error| {
				Error_Common::Enum::FileSystemIO {
					Description:format!(
						"Failed to clone PTY reader: {}",
						Error
					),

					Path:"pty master".into(),
				}
			})?;

		// Keep the master PTY alive past `CreateTerminal` so `ResizeTerminal`
		// can call `resize()` on it and so dropping it during `DisposeTerminal`
		// tears the shell down cleanly.

		TerminalState.PTYMaster = Some({
			let Eliminated: crate::ApplicationState::DTO::TerminalStateDTO::PtyMasterHandle = Arc::new(Mutex::new(PtyPair.master));

			Eliminated
		});

		// Register the state before announcing the open so an immediate
		// `$sendText` from the ext host resolves the input channel.
		let _ =
			self.ApplicationState.Feature.Terminals.with_active_mut(|Map| {
				Map.insert(
					TerminalIdentifier,
					Arc::new(Mutex::new(TerminalState.clone())),
				)
			});

		if let Some(ExtHostId) = ExtHostTerminalId.as_deref() {
			RememberExtHostTerminal(ExtHostId, TerminalIdentifier);
		}

		SendEnvironmentVariableCollections(&IPCProvider).await;

		AnnounceDefaultProfile(
			self,
			&DefaultProfile,
			&AutomationProfile,
			false,
		)
		.await;

		SendCocoonNotification(
			&IPCProvider,
			"$acceptTerminalOpened",
			OpenedPayloadOf(
				TerminalIdentifier,
				&Name,
				TerminalState.OSProcessIdentifier.map(|Pid| i64::from(Pid)),
				ExtHostTerminalId.as_deref(),
				&OptionsValue,
			),
		)
		.await;

		let TermIDForOutput = TerminalIdentifier;

		let AppHandleForOutput = self.ApplicationHandle.clone();

		// Clone the shared handle so the reader task can consult
		// auto-reply rules without holding any locks across await points.
		let TerminalsForOutput =
			self.ApplicationState.Feature.Terminals.clone();

		// portable-pty's reader is a blocking `std::io::Read`. Reading it on a
		// tokio task pinned one runtime worker per terminal; read on the
		// blocking pool and forward chunks over a channel instead.
		let (ChunkSender, mut ChunkReceiver) =
			TokioMPSC::channel::<Vec<u8>>(64);

		tokio::task::spawn_blocking(move || {
			let mut Buffer = [0u8; 8192];

			loop {
				match PTYReader.read(&mut Buffer) {
					Ok(count) if count > 0 => {
						if ChunkSender
							.blocking_send(Buffer[..count].to_vec())
							.is_err()
						{
							break;
						}
					},

					// Break on Ok(0) or Err
					_ => break,
				}
			}
		});

		tokio::spawn(async move {
			while let Some(First) = ChunkReceiver.recv().await {
				// Coalesce chunks already queued: a burst (build output,
				// `yes`) arrives as several reads, and one fan-out per burst
				// beats one per read without adding latency when the queue
				// is empty.
				let mut Chunk = First;

				while let Ok(Next) = ChunkReceiver.try_recv() {
					Chunk.extend_from_slice(&Next);
				}

				{
					{
						// Buffer the bytes for replay-on-late-listener. The
						// SkyBridge install completes ~1500 ms after Cocoon
						// activates, and the shell's first prompt fires
						// immediately after `spawn_command`. Without a
						// buffer the prompt is silently lost and the user
						// sees an empty terminal pane until they type.
						AppendTerminalOutput(TermIDForOutput, &Chunk);

						let DataString =
							String::from_utf8_lossy(&Chunk).to_string();

						// Auto-reply: scan the output chunk for any registered
						// match strings and write the answer back
						// synchronously. The check is
						// intentionally cheap (snapshot + linear
						// scan): auto-reply lists are tiny (<10 entries) and
						// the hot path is the empty-list case (one
						// `is_empty()` check, ~10 ns on an M-series core).
						TerminalsForOutput.with_auto_replies(|Rules| {
							if !Rules.is_empty() {
								let Matching:Vec<&crate::ApplicationState::State::FeatureState::Terminals::AutoReplyRule> = Rules
									.iter()
									.filter(|Rule| DataString.contains(&Rule.Match))
									.collect();

								// A user-custom answer wins over default
								// answers for the same chunk; only when no
								// custom rule matches are default rules sent.
								let HasCustom = Matching
									.iter()
									.any(|Rule| Rule.UseCustomAnswer);

								for Rule in Matching {
									if HasCustom && !Rule.UseCustomAnswer {
										continue;
									}

									let _ = AutoReplySender
										.try_send(Rule.Answer.clone());
								}
							}
						});

						// Fan out in two directions so both consumers see
						// the bytes:
						//   1. Cocoon's extension host (via gRPC) - lets
						//      `vscode.window.onDidWriteTerminalData` and the
						//      SCM `$acceptTerminalProcessData` chain continue
						//      to function.
						//   2. Sky's webview (via Tauri event) - the UI xterm
						//      renderer subscribes to `sky://terminal/data` and
						//      draws the bytes into the user-visible terminal
						//      panel.
						// Without the Tauri emit the user sees a terminal
						// panel open but no shell output because gRPC-only
						// delivery bypasses the webview entirely.
						let Payload =
							json!([TermIDForOutput, DataString.clone()]);

						match IPCProvider
							.SendNotificationToSideCar(
								"cocoon-main".into(),
								"$acceptTerminalProcessData".into(),
								Payload,
							)
							.await
						{
							Err(Error) => {
								dev_log!(
									"terminal",
									"warn: [TerminalProvider] Failed to send \
									 process data for ID {}: {}",
									TermIDForOutput,
									Error
								);
							},

							Ok(_) => {},
						}

						match AppHandleForOutput.emit(
							SkyEvent::Enum::TerminalData.AsStr(),
							json!({
								"data": DataString,
								"id": TermIDForOutput,
							}),
						) {
							Err(Error) => {
								dev_log!(
									"terminal",
									"warn: [TerminalProvider] \
									 sky://terminal/data emit failed for ID \
									 {}: {}",
									TermIDForOutput,
									Error
								);
							},

							Ok(_) => {},
						}
					}
				}
			}
		});

		let TermIDForExit = TerminalIdentifier;

		let ExitExtHostId = ExtHostTerminalId.clone();

		// Capture the PID before `ChildProcess` is moved into the
		// exit-watcher task so the exit log line can correlate with the
		// spawn log (`[TerminalProvider] localPty:spawn OK id=N pid=M`). Also
		// surface the actual exit status code - it was previously discarded,
		// which meant the log could only say "has exited" without
		// distinguishing a clean `exit 0`, `echo hi; exit` flow from a crash.
		let PIDForExit = ChildProcess.process_id();

		let EnvironmentClone = self.clone();

		tokio::spawn(async move {
			let ExitStatus = ChildProcess.wait();

			// portable-pty's `Child::wait()` returns `io::Result<ExitStatus>`.
			// `{:?}` on ExitStatus shows `success` and any captured code
			// without needing to commit to a specific accessor name (the
			// crate's exit-status API has varied across versions).
			let StatusSummary = match &ExitStatus {
				Ok(Code) => format!("exited {:?}", Code),
				Err(Error) => format!("wait failed: {}", Error),
			};

			let (ExitCode, ExitSignal) = match &ExitStatus {
				Ok(Code) => {
					(
						Code.exit_code() as i64,
						Code.signal().map(|Each| Each.to_string()),
					)
				},

				Err(_) => (-1, None),
			};

			dev_log!(
				"terminal",
				"[TerminalProvider] Process for terminal ID {} pid={:?} {}",
				TermIDForExit,
				PIDForExit,
				StatusSummary
			);

			match {
				let Eliminated:Arc<dyn IPC::Provider::Trait> =
					EnvironmentClone.Require();

				Eliminated
			}
			.SendNotificationToSideCar(
				"cocoon-main".into(),
				"$acceptTerminalProcessExit".into(),
				json!([TermIDForExit]),
			)
			.await
			{
				Err(Error) => {
					dev_log!(
						"terminal",
						"warn: [TerminalProvider] Failed to send process exit \
						 notification for ID {}: {}",
						TermIDForExit,
						Error
					);
				},

				Ok(_) => {},
			}

			// Clean up the terminal from the state. The guard is scoped so
			// it is released before the awaits below: a `parking_lot`
			// guard is not `Send`, and holding one across an await makes
			// the whole spawned future non-`Send`.
			EnvironmentClone
				.ApplicationState
				.Feature
				.Terminals
				.with_active_mut(|Map| {
					Map.remove(&TermIDForExit);
				});

			ForgetExtHostTerminal(ExitExtHostId.as_deref());

			// Drop the recent-output replay buffer; nothing left to replay
			// after the shell has exited.
			RemoveTerminalOutputBuffer(TermIDForExit);

			// Tell Sky the xterm panel should drop - mirrors the `sky://`
			// create emit above. Without this, the UI keeps a ghost panel
			// after the shell exits (user types `exit` and the pane still
			// lingers until the next render cycle).
			match LogSkyEmit(
				&EnvironmentClone.ApplicationHandle,
				SkyEvent::Enum::TerminalExit.AsStr(),
				json!({
					"code": ExitCode,
					"id": TermIDForExit,
					"signal": ExitSignal,
				}),
			) {
				Err(Error) => {
					dev_log!(
						"terminal",
						"warn: [TerminalProvider] sky://terminal/exit emit \
						 failed for ID {}: {}",
						TermIDForExit,
						Error
					);
				},

				Ok(_) => {},
			}

			// Notify Cocoon so vscode.window.terminals removes the entry.
			// Cocoon's NotificationHandler maps `$acceptTerminalClosed` →
			// filters `__terminals` by id.
			let _ = crate::Vine::Client::SendNotification::Fn(
				"cocoon-main".to_string(),
				"$acceptTerminalClosed".to_string(),
				serde_json::json!({ "id": TermIDForExit }),
			)
			.await;
		});

		// Let Sky render the new terminal panel without waiting for Cocoon
		// to round-trip a notification. The `sky://` event channel is already
		// how ShowTerminal / HideTerminal talk to the UI.
		//
		// RACE FIX: emit on a deferred tokio task (~20 ms) instead of
		// synchronously. The workbench's `LocalTerminalBackend.createProcess`
		// flow is:
		//   1. await this._proxy.createProcess(...)   // RPC IN-FLIGHT
		//   2. const pty = new LocalPty(id, ...)        // POST-await
		//   3. this._ptys.set(id, pty)                // POST-await
		// The patched `_connectToDirectProxy` listener for
		// `_localPtyService.onProcessReady` does
		// `this._ptys.get(e.id)?.handleReady(e.event)`. If we emit
		// synchronously while CreateTerminal is still inside step (1),
		// the Tauri event fires before step (3) - `_ptys.get(id)` returns
		// `undefined`, `handleReady` is skipped, `BasePty._onProcessReady`
		// never fires, `processManager._onProcessReady` never fires,
		// `ptyProcessReady` never resolves - and every `processManager.
		// write(data)` call (which `terminalInstance._handleOnData`
		// `await`s) hangs forever. The user sees the panel render but
		// every keystroke is silently dropped because `LocalPty.input`
		// is never reached. A 20 ms delay gives the RPC response roundtrip
		// + `_ptys.set` plenty of headroom on real hardware.
		// Same race applies to `sky://terminal/data` for the shell's
		// first prompt - the existing `AppendTerminalOutput` replay
		// buffer covers data, but the create event needs explicit
		// deferral because there's no replay path for ready.
		let CreateAppHandle = self.ApplicationHandle.clone();

		let CreateTermID = TerminalIdentifier;

		let CreateName = Name.clone();

		let CreatePID = TerminalState.OSProcessIdentifier;

		let CreateExtHostId = ExtHostTerminalId.clone();

		let CreateNonce = ShellIntegrationNonce.clone();

		tokio::spawn(async move {
			// 20 ms: enough for the Tauri invoke round-trip +
			// `_ptys.set(id,pty)` to complete before
			// `onProcessReady` fires. The original 120 ms was
			// measured on a slow test machine; modern M-series hardware
			// completes the full cycle in <5 ms. 20 ms gives 4×
			// headroom.
			tokio::time::sleep(std::time::Duration::from_millis(20)).await;

			let mut CreatePayload = json!({
				"id": CreateTermID,
				"name": &CreateName,
				"pid": CreatePID,
			});

			if let Some(ExtHostId) = &CreateExtHostId {
				if let Value::Object(Map) = &mut CreatePayload {
					Map.insert(
						"extHostTerminalId".to_string(),
						json!(ExtHostId),
					);
				}
			}

			if let Value::Object(Map) = &mut CreatePayload {
				Map.insert(
					"shellIntegrationNonce".to_string(),
					json!(CreateNonce),
				);
			}

			// `LogSkyEmit` makes the deferred emit visible under
			// `[DEV:SKY-EMIT]` so the next log dissection can confirm
			// the deferral landed (and how many `localPty:input` calls
			// arrived afterwards). The bare `.emit()` we replaced was
			// invisible to the histogram.
			match LogSkyEmit(
				&CreateAppHandle,
				SkyEvent::Enum::TerminalCreate.AsStr(),
				CreatePayload.clone(),
			) {
				Err(Error) => {
					dev_log!(
						"terminal",
						"warn: [TerminalProvider] sky://terminal/create emit \
						 failed for ID {}: {}",
						CreateTermID,
						Error
					);
				},

				Ok(_) => {},
			}
		});

		dev_log!(
			"terminal",
			"[TerminalProvider] localPty:spawn OK id={} pid={:?}",
			TerminalIdentifier,
			TerminalState.OSProcessIdentifier
		);

		Ok(
			json!({ "id": TerminalIdentifier, "name": Name, "pid": TerminalState.OSProcessIdentifier }),
		)
	}

	/// Sends `Text` to the terminal's input channel.
	///
	/// # Errors
	///
	/// Returns `IPCError` when the terminal is unknown or has no input channel,
	/// or when the channel send fails.
	async fn SendTextToTerminal(
		&self,

		TerminalID:u64,

		Text:String,
	) -> Result<(), Error_Common::Enum> {
		dev_log!(
			"terminal",
			"[TerminalProvider] Sending text to terminal ID: {}",
			TerminalID
		);

		if IsExtensionTerminal(TerminalID) {
			let IPCProvider:Arc<dyn IPC::Provider::Trait> = self.Require();

			SendCocoonNotification(
				&IPCProvider,
				"$acceptProcessInput",
				json!([TerminalID, Text]),
			)
			.await;

			return Ok(());
		}

		match self
			.ApplicationState
			.Feature
			.Terminals
			.with_active(|Map| {
				Map.read(&TerminalID, |_, TerminalArc| {
					TerminalArc.lock().PTYInputTransmitter.clone()
				})
			})
			.flatten()
		{
			Some(Sender) => {
				Sender.send(Text).await.map_err(|Error| {
					Error_Common::Enum::IPCError {
						Description:Error.to_string(),
					}
				})
			},

			None => {
				Err(Error_Common::Enum::IPCError {
					Description:format!(
						"Terminal with ID {} not found or has no input \
						 channel.",
						TerminalID
					),
				})
			},
		}
	}

	/// Removes the terminal from state and drops its PTY handle.
	///
	/// Unknown ids return `Ok(())`.
	async fn DisposeTerminal(
		&self,

		TerminalID:u64,
	) -> Result<(), Error_Common::Enum> {
		dev_log!(
			"terminal",
			"[TerminalProvider] Disposing terminal ID: {}",
			TerminalID
		);

		if RemoveExtensionTerminal(TerminalID) {
			let IPCProvider:Arc<dyn IPC::Provider::Trait> = self.Require();

			SendCocoonNotification(
				&IPCProvider,
				"$acceptProcessShutdown",
				json!([TerminalID, true]),
			)
			.await;

			SendCocoonNotification(
				&IPCProvider,
				"$acceptTerminalClosed",
				json!({ "id": TerminalID }),
			)
			.await;

			SendCocoonNotification(
				&IPCProvider,
				"$closeTerminal",
				json!([TerminalID]),
			)
			.await;

			return Ok(());
		}

		let TerminalArc = self
			.ApplicationState
			.Feature
			.Terminals
			.with_active_mut(|Map| Map.remove(&TerminalID));

		match TerminalArc {
			Some(TerminalArc) => {
				// Dropping the PTY master's writer and reader handles will
				// signal the underlying process to terminate.
				drop(TerminalArc);
			},

			None => {},
		}

		Ok(())
	}

	/// Emits `TerminalShow` for the terminal.
	///
	/// # Errors
	///
	/// Returns `UserInterfaceInteraction` when the event cannot be emitted.
	async fn ShowTerminal(
		&self,

		TerminalID:u64,

		PreserveFocus:bool,
	) -> Result<(), Error_Common::Enum> {
		dev_log!(
			"terminal",
			"[TerminalProvider] Showing terminal ID: {}",
			TerminalID
		);

		self.ApplicationHandle
			.emit(
				SkyEvent::Enum::TerminalShow.AsStr(),
				json!({ "id": TerminalID, "preserveFocus": PreserveFocus }),
			)
			.map_err(|Error| {
				Error_Common::Enum::UserInterfaceInteraction {
					Reason:Error.to_string(),
				}
			})
	}

	/// Emits `TerminalHide` for the terminal.
	///
	/// # Errors
	///
	/// Returns `UserInterfaceInteraction` when the event cannot be emitted.
	async fn HideTerminal(
		&self,

		TerminalID:u64,
	) -> Result<(), Error_Common::Enum> {
		dev_log!(
			"terminal",
			"[TerminalProvider] Hiding terminal ID: {}",
			TerminalID
		);

		// Low-frequency lifecycle event - safe to route through
		// `LogSkyEmit` for histogram visibility.
		LogSkyEmit(
			&self.ApplicationHandle,
			SkyEvent::Enum::TerminalHide.AsStr(),
			json!({ "id": TerminalID }),
		)
		.map_err(|Error| {
			Error_Common::Enum::UserInterfaceInteraction {
				Reason:Error.to_string(),
			}
		})
	}

	/// Returns the OS process id of the terminal's shell, or `None` when the
	/// terminal is unknown or has no recorded pid.
	async fn GetTerminalProcessID(
		&self,

		TerminalID:u64,
	) -> Result<Option<u32>, Error_Common::Enum> {
		Ok(self
			.ApplicationState
			.Feature
			.Terminals
			.with_active(|Map| {
				Map.read(&TerminalID, |_, t| {
					let g = t.lock();

					g.OSProcessIdentifier
				})
			})
			.flatten())
	}

	/// Resizes the terminal's PTY to `Columns` x `Rows`.
	///
	/// # Errors
	///
	/// Returns `InvalidArgument` when `Columns` or `Rows` is zero, and
	/// `IPCError` when the terminal or its PTY master is missing or the resize
	/// fails.
	async fn ResizeTerminal(
		&self,

		TerminalID:u64,

		Columns:u16,

		Rows:u16,
	) -> Result<(), Error_Common::Enum> {
		if Columns == 0 || Rows == 0 {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"Columns/Rows".to_string(),
				Reason:format!(
					"Columns and Rows must be ≥ 1 (got {}×{})",
					Columns, Rows
				),
			});
		}

		if IsExtensionTerminal(TerminalID) {
			let IPCProvider:Arc<dyn IPC::Provider::Trait> = self.Require();

			SendCocoonNotification(
				&IPCProvider,
				"$acceptProcessResize",
				json!([TerminalID, Columns, Rows]),
			)
			.await;

			SendCocoonNotification(
				&IPCProvider,
				"$acceptTerminalDimensions",
				json!([TerminalID, Columns, Rows]),
			)
			.await;

			return Ok(());
		}

		// Pull the shared master-PTY handle out of the state lock before
		// touching it so we never hold the outer terminals map while
		// performing IO.
		let MasterOption = self
			.ApplicationState
			.Feature
			.Terminals
			.with_active(|Map| {
				Map.read(&TerminalID, |_, TerminalArc| {
					TerminalArc.lock().PTYMaster.clone()
				})
			})
			.flatten();

		let Master = MasterOption.ok_or_else(|| {
			Error_Common::Enum::IPCError {
				Description:format!(
					"Terminal with ID {} not found or has no PTY master \
					 handle.",
					TerminalID
				),
			}
		})?;

		let Size =
			PtySize { cols:Columns, pixel_height:0, pixel_width:0, rows:Rows };

		// Method resolution walks through MutexGuard → Box → dyn MasterPty,
		// so `Guard.resize(...)` dispatches straight to the trait impl. Keep
		// the call inside `spawn_blocking` even though portable-pty's resize
		// is nominally fast - SIGWINCH delivery can stall briefly when the
		// child shell is ptrace-frozen or mid-syscall.
		tokio::task::spawn_blocking(move || {
			Master.lock().resize(Size).map_err(|Error| Error.to_string())
		})
		.await
		.map_err(|Error| {
			Error_Common::Enum::IPCError {
				Description:format!("resize join error: {}", Error),
			}
		})?
		.map_err(|Error| {
			Error_Common::Enum::IPCError {
				Description:format!("PTY resize failed: {}", Error),
			}
		})?;

		dev_log!(
			"terminal",
			"[TerminalProvider] Resized terminal ID {} to {}×{}",
			TerminalID,
			Columns,
			Rows
		);

		Ok(())
	}

	/// Registers a terminal profile provider under `ProviderHandle` in the
	/// shared provider registry (`ProviderType::TerminalProfile`).
	async fn RegisterTerminalProfileProvider(
		&self,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		RequireProviderHandle(ProviderHandle)?;

		let Registration = ProviderRegistrationDTO {
			ExtensionIdentifier:json!({}),

			Handle:ProviderHandle,

			Options:None,

			ProviderType:ProviderType::Enum::TerminalProfile,

			Selector:json!({ "handle": ProviderHandle }),

			SideCarIdentifier,
		};

		self.ApplicationState
			.Extension
			.ProviderRegistration
			.RegisterProvider(ProviderHandle, Registration);

		Ok(())
	}

	/// Registers a terminal link provider under `ProviderHandle` in the
	/// shared provider registry (`ProviderType::TerminalLink`).
	async fn RegisterTerminalLinkProvider(
		&self,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		RequireProviderHandle(ProviderHandle)?;

		let Registration = ProviderRegistrationDTO {
			ExtensionIdentifier:json!({}),

			Handle:ProviderHandle,

			Options:None,

			ProviderType:ProviderType::Enum::TerminalLink,

			Selector:json!({ "handle": ProviderHandle }),

			SideCarIdentifier,
		};

		self.ApplicationState
			.Extension
			.ProviderRegistration
			.RegisterProvider(ProviderHandle, Registration);

		Ok(())
	}

	/// Registers a terminal quick-fix provider in the service registry.
	async fn RegisterTerminalQuickFixProvider(
		&self,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		RequireProviderHandle(ProviderHandle)?;

		self.ApplicationState
			.Feature
			.MainThread
			.Services
			.TerminalQuickFixProviders
			.Insert(
				ProviderHandle.to_string(),
				json!({
					"handle": ProviderHandle,
					"sidecar": SideCarIdentifier,
				}),
			);

		Ok(())
	}

	/// Registers a terminal completion provider in the service registry.
	async fn RegisterTerminalCompletionProvider(
		&self,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		RequireProviderHandle(ProviderHandle)?;

		self.ApplicationState
			.Feature
			.MainThread
			.Services
			.TerminalCompletionProviders
			.Insert(
				ProviderHandle.to_string(),
				json!({
					"handle": ProviderHandle,
					"sidecar": SideCarIdentifier,
				}),
			);

		Ok(())
	}
}
