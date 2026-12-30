//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Terminal: terminal methods
//!
//! ## Contract
//!
//! - `Matches::Fn(&str) -> bool`: returns true for the `$terminal:` prefix, the
//!   `Terminal.` prefix and the bare MainThread camelCase methods claimed as
//!   exact rows (`registerProfileProvider`, `sendProcessData`,
//!   `setEnvironmentVariableCollection`, `startLinkProvider`, ...).
//! - `CreateEffect::Fn<R: Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: handles `$terminal:create`, `$terminal:sendText`,
//!   `$terminal:dispose`, `Terminal.Resize`/`$terminal:resize`,
//!   `Terminal.GetProcessID`, `$terminal:show`/`Terminal.Show` and
//!   `$terminal:hide`/`Terminal.Hide`; the process-event arms also accept the
//!   bare Relay spellings (`sendProcessData`, `sendProcessExit`,
//!   `sendProcessProperty`, `sendProcessReady`).
//! - Terminal creation normalizes both the ext host's `[extHostTerminalId,
//!   launchConfig]` array (from
//!   `MainThreadTerminalServiceShape.$createTerminal` via Relay) and a bare
//!   options object, then injects `extHostTerminalId` into the options passed
//!   to `Common::Services::Surface::Terminal::Provider::Trait::CreateTerminal`,
//!   so the provider can emit `$acceptTerminalOpened` with the ext host id and
//!   reuse the host id on the workbench's `localPty:createProcess` follow-up.
//! - `sendProcessExit` (the ext host's `$sendProcessExit`) retires the Mountain
//!   extension-pseudoterminal registry entry and, when it existed, sends
//!   `$acceptTerminalClosed({ id })` and `$closeTerminal([id])` to Cocoon so
//!   `vscode.window.terminals` and shell integration clean up.
//! - The provider-registration arms call the matching
//!   `Common::Services::Surface::Terminal::Provider::Trait` defaults:
//!   `registerProfileProvider` / `registerCompletionProvider` /
//!   `registerQuickFixProvider` store the provider handle in `ApplicationState`
//!   and return `null`; `unregister*Provider` remove it; `startLinkProvider`
//!   registers a link provider handle and `stopLinkProvider` removes every
//!   terminal-link registration. String wire ids are hashed into the high
//!   handle range so they never collide with sequentially minted handles.
//! - `Terminal.GetProviders` publishes the registered profile/link/completion/
//!   quick-fix providers plus their tracked callback phases (`phases`) so Sky's
//!   terminal bridge can register matching workbench providers. The profile
//!   registration arm stores the provider id in `Options.providerId` so the
//!   snapshot can name it. The snapshot also carries `defaultProfile` (`{ name,
//!   path, args, automationProfile }`) resolved by
//!   `EnvironmentProvider::Identity::ResolveTerminalProfiles::Fn` and
//!   `defaultProfilePhase` (`ShellResolved` -> `ProfileSelected` ->
//!   `ChangedNotified`), which the bridge uses to register its built-in
//!   `land.default` profile provider.
//! - `Terminal.ProvideLinks`/`$terminal:provideLinks`,
//!   `Terminal.ActivateLink`/`$terminal:activateLink`,
//!   `Terminal.ProvideTerminalCompletions`/
//!   `$terminal:provideTerminalCompletions`,
//!   `Terminal.ProvideTerminalQuickFixes`/
//!   `$terminal:provideTerminalQuickFixes` and
//!   `Terminal.CreateContributedProfileTerminal`/
//!   `$terminal:createContributedProfileTerminal` route to `TerminalProvider`'s
//!   Cocoon senders.
//! - `setEnvironmentVariableCollection` mirrors the extension host's
//!   serializable collection (`[variable, { type, value }][]`) into the
//!   process-global `Environment::TerminalEnvironmentCollection` registry
//!   (clear then apply `replace`/`append`/`prepend`, plus persistent and
//!   description metadata) so `TerminalProvider::CreateTerminal` applies it and
//!   `$initEnvironmentVariableCollections` can seed a restarted ext host; an
//!   empty extension id is refused with `Err(String)`.
//! - The remaining capability toggles (`registerProcessSupport`,
//!   `start/stopSending*Events`) stay acknowledged with `null`; returns `None`
//!   otherwise.
//! - Refuses a provider registration or unregistration whose provider id is
//!   empty with `Err(String)`; a provider failure is also returned as
//!   `Err(String)` (mechanism: `Result` mapped through `Text`).
//! - `MUST` claim both the `$`-prefixed internal spelling and the dotted public
//!   spelling for resize, show and hide so neither falls through.
//! - Refuses a method matched by prefix but without an arm by returning `None`
//!   (mechanism: `match`; the dispatcher reports matched-without-handler).
//! - Refuses a provider error by returning `Err(String)` (mechanism: `Result`
//!   mapped through `Text`).
//!
//! ## Limits
//!
//! - Does not cover every method under the claimed prefixes; an unlisted
//!   `$terminal:*` or `Terminal.*` method fails in the dispatcher.
//! - Does not reject an unparseable terminal id; it falls back to `0`.
//! - Does not reject missing resize dimensions; they default to 80 columns and
//!   24 rows.
//! - Provider callback arms do not implement `$acceptProcessAckDataEvent` or
//!   `$acceptProcessRequestLatency`: these are ext-host → main-thread process
//!   callbacks already routed by Cocoon's reverse terminal table
//!   (`Protocol/Reverse/Terminal/Route/TerminalNotifications.ts` and
//!   `TerminalRequests.ts` forward them to `ExtHostTerminalService`), and
//!   Mountain's `Common::Services::Surface::Terminal::Provider::Trait` exposes
//!   no ack or latency method to back them. The compiled workbench has no
//!   caller for `$acceptProcessRequestLatency`, and the Sky terminal bridge
//!   sends `$acceptProcessAckDataEvent` directly to Cocoon for custom-PTY
//!   extension terminals; adding an effect arm here would have no caller or
//!   provider contract. Completion and quick-fix phases stop at `Reply`; only
//!   link activation and profile creation record `Activated`.
//! - Legacy snake_case `register_terminal_profile_provider` registrations store
//!   no provider id, so `Terminal.GetProviders` omits those profiles; the
//!   camelCase `Terminal.RegisterProfileProvider` arm records the id in
//!   `Options.providerId`.
//!
//! Cohesive mechanism: `Matches::Fn` and `CreateEffect::Fn` form one `Try!`
//! domain arm.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own. `Matches` and `CreateEffect` are the domain leaves; `Provider`,
//! `TerminalID`, `Params` and `Create` route the payload helpers.

/// Terminal method predicate.
#[path = "Terminal/Matches.rs"]
pub mod Matches;

/// Terminal effect constructor.
#[path = "Terminal/CreateEffect.rs"]
pub mod CreateEffect;

/// Terminal provider identity helpers.
#[path = "Terminal/Provider.rs"]
pub mod Provider;

/// Terminal id helpers.
#[path = "Terminal/TerminalID.rs"]
pub mod TerminalID;

/// Terminal payload readers.
#[path = "Terminal/Params.rs"]
pub mod Params;

/// Terminal creation payload helpers.
#[path = "Terminal/Create.rs"]
pub mod Create;
