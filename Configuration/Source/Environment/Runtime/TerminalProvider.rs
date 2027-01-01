//! # LibraryMountain::Environment::Runtime::TerminalProvider: `Common::Services::Surface::Terminal::Provider::Trait` over native PTYs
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
//!   and returns `{ id, name, pid }`. When the launch options carry the
//!   workbench's `shellIntegrationNonce` (folded from `localPty:createProcess`
//!   `options.shellIntegration.nonce` by `NormalizeCreateArguments`) the
//!   provider reuses it as `VSCODE_NONCE`, so the stock renderer's
//!   `ShellIntegrationAddon` marks OSC 633 env/cwd/command reports trusted; a
//!   launch without one (direct `terminal:create` callers and the non-native
//!   fallback) gets a generated nonce. The `sky://terminal/create` payload
//!   carries `shellIntegrationNonce` so the fallback Sky bridge can apply the
//!   same match. `shellIntegration.enabled` folded to `shellIntegrationEnabled`
//!   suppresses script injection when the user disabled shell integration.
//! - `CreateTerminal` accepts the workbench `extHostTerminalId` (injected into
//!   the launch options by `Track::Effect::CreateEffectForRequest::Terminal`)
//!   and reuses the existing host terminal id when a `localPty:createProcess`
//!   follow-up for the same ext host terminal arrives. It emits
//!   `$acceptTerminalOpened` with `extHostTerminalId` plus the launch-config
//!   fields (`executable`, `args`, `cwd`, `env`, `hideFromUser`,
//!   `titleTemplate`) before returning, so the fallback ext host resolves its
//!   `ExtHostTerminal._id` before the create RPC completes.
//!   `$acceptDefaultProfile` is not re-sent per create:
//!   `SendDefaultProfileAtInit` and `SendDefaultProfileChanged` own Mountain's
//!   announcements, and under native RPC the stock `MainThreadTerminalService`
//!   owns them.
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
//!   profile id (non-native fallback only: Sky's
//!   `RegisterDefaultTerminalProfile` is skipped under native RPC, where the
//!   stock workbench resolves the default profile itself) by creating a native
//!   terminal with the resolved default profile and a generated ext-host
//!   terminal id (no `$createContributedProfileTerminal` request to the
//!   extension host).
//! - Before `$acceptTerminalOpened`, `CreateTerminal` seeds the extension host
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
//! - Stock renderer ownership: `Cocoon::NativeExtensionHostRPC::IsActive()`
//!   (set by the existing `cocoon:extensionHostMessage` relay when Wind
//!   installed the native extension-host port) is the single ownership signal.
//!   While it is active the stock renderer's `MainThreadTerminalService` and
//!   `MainThreadTerminalShellIntegration` own terminal lifecycle and
//!   shell-integration flows, so this provider suppresses its Mountain-origin
//!   Cocoon notifications (`$acceptTerminalOpened`, `$acceptTerminalClosed`,
//!   `$acceptTerminalProcessExit`, `$acceptTerminalProcessData`,
//!   `$acceptProcessInput`/`$acceptProcessShutdown`/`$acceptProcessResize`,
//!   `$acceptTerminalDimensions`, `$closeTerminal`,
//!   `$initEnvironmentVariableCollections`, `$startExtensionTerminal`) and
//!   keeps only the native PTY/shell/SkyEvent glue. In the non-native fallback
//!   the notifications are sent so Cocoon's reverse terminal mirror records
//!   Mountain's terminal ids.
//! - `ReactorProviders` classification: the reverse requests
//!   (`$startExtensionTerminal`, `$provideLinks`,
//!   `$provideTerminalCompletions`, `$provideTerminalQuickFixes`,
//!   `$createContributedProfileTerminal`) are admitted by the shared protocol
//!   proactor through `ReactorProviders::Protocols::Sidecar_Request` under
//!   `ReactorProviders`, forwarding the original bare wire, sidecar, timeout
//!   and payload unchanged. `$acceptTerminalClosed` is submitted verbatim to
//!   the bounded best-effort notification proactor under `ReactorProviders` +
//!   `ReactorBestEffort` with non-accepted outcomes logged. The other
//!   `$accept*`/`$closeTerminal` notifications go through
//!   `IPC::Provider::Trait::SendNotificationToSideCar`, which is itself
//!   reactor-backed under `ReactorBestEffort`; `$activateLink` keeps the direct
//!   notification path because its caller requires the transport refusal as a
//!   `Result`. `sky://terminal/*` events are Tauri renderer emits, not Cocoon
//!   protocol wires, and stay direct with explicit error logging.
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
//!   `Environment::Terminal::Computation::Compute::Fn` (bash/zsh/fish scripts
//!   plus the PowerShell script) and pass the workbench-supplied (or generated)
//!   `VSCODE_NONCE` to the shell; the scripts must emit that nonce on OSC 633
//!   env sequences for the stock renderer's shell integration addon (and the
//!   fallback Sky bridge) to mark them trusted. `ShellName` strips a trailing
//!   `.exe` and folds case, so `bash.exe`, `PowerShell.EXE` and the other
//!   family spellings all get the same injection; versioned names and
//!   unsupported shells still get none.
//! - `SendDefaultProfileAtInit`/`SendDefaultProfileChanged` only know about
//!   changes made through `ConfigurationProvider::UpdateConfigurationValue`; a
//!   settings file edited externally is picked up on the next terminal create
//!   or config write.
//! - The built-in `land.default` profile provider is not stored in
//!   `ProviderRegistration`; it is resolved from the `defaultProfile` field of
//!   `Terminal.GetProviders` by the Sky bridge, so it does not appear in the
//!   extension provider list and cannot be unregistered.
//! - Shell integration scripts (bundled under `scripts/shell-integration`) emit
//!   OSC 633 `A`/`B`, trusted `P;Cwd=<path>;<nonce>`, `E;<command>;<nonce>` and
//!   `C`/`D[;<exitCode>]` plus `EnvSingle*` with the host nonce. PowerShell
//!   installs the `C`/`E`/`D` hooks through the `PSReadLine`
//!   `PSConsoleHostReadLine` hook (ported from VS Code's shellIntegration.ps1)
//!   and falls back to prompt-based `D` completion when PSReadLine is absent;
//!   bash/zsh/fish emit the same sequences through their shell hooks.
//! - This file also holds the replay-buffer helpers (`AppendTerminalOutput`,
//!   `Fn`, `RemoveTerminalOutputBuffer`) and their statics beside the trait
//!   impl.
//! - Terminal profile, link, quick-fix and completion registrations and their
//!   callback phases are process-local and are not persisted; a restart loses
//!   them until the extension host re-registers.
//! - Phase entries are cleared by the matching unregister arms and by
//!   `ClearTerminalProviderPhases`, which
//!   `OrphanProvider::Reconnect::Clear_On_Reconnect::Fn` calls when a new
//!   Cocoon channel opens, so a restart does not leave stale rows from the dead
//!   extension host.
//! - Terminal state and process events are delivered out-of-band
//!   (`sky://terminal/*` to Sky always; `$acceptTerminal*` to Cocoon only in
//!   the non-native fallback, while the stock renderer owns the native path);
//!   the `window.onDid*Terminal` subscriptions live in `WindowProvider` and
//!   record handles in the reserved `SubscriptionProvider` registry
//!   (bookkeeping only, no delivery).
//! - Extension-owned pseudoterminals have no OS process: they stay out of
//!   `ActiveTerminals` and the native PTY replay buffer, so
//!   `GetTerminalProcessID` returns `None`, `localPty:listProcesses` does not
//!   list them and `DisposeTerminal` is the only native-path operation that
//!   touches the registry. `sky://terminal/create` for extension terminals
//!   still uses the 20 ms deferral so the workbench `_ptys.set` wins the ready
//!   race; the fallback `$acceptTerminalOpened` notification is sent
//!   synchronously instead.
//! - Selection, title, shell-type and cwd-change notifications: under native
//!   RPC the stock `MainThreadTerminalService` forwards them from the
//!   workbench; the non-native fallback emits them from
//!   `IPC::WindServiceHandlers::Native::Terminal::TerminalRouter` (native
//!   terminal property updates) and the Sky bridge
//!   (`onAnyInstanceSelectionChange`). This provider only owns the process
//!   input/resize/shutdown path.
//! - This provider does not send `$acceptProcessAckDataEvent` or
//!   `$acceptProcessRequestLatency`: the compiled
//!   `mainThreadTerminalService.js` has no caller for either. The Sky terminal
//!   bridge forwards `$acceptProcessAckDataEvent` for custom-PTY extension
//!   terminals; `$acceptProcessRequestLatency` remains unsent.

pub mod Contract;

pub mod Extensions;

pub mod Output;

pub mod Profiles;

pub mod Providers;
