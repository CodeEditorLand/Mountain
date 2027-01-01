//! # LibraryMountain::Environment::Core::OrphanProvider: host implementations for the orphan Common contracts
//!
//! ## Contract
//!
//! - Implements the four Common contracts that previously had zero host
//!   implementers: `Decoration::ContractDecoration`, `URIHandler::SurfaceURIHandler`, `Progress::WorkbenchProgress`
//!   and `Common::Services::Surface::Terminal::ShellIntegration::TerminalShellIntegrationTrait`.
//! - `Decoration::ContractDecoration`: registration and unregistration store
//!   the ext-host provider handle in
//!   `Extension.ProviderRegistration.LanguageProviders` as a `FileDecoration`
//!   provider (the same registry the `registerDecorationProvider` boundary
//!   uses), and `ProvideFileDecoration` delegates to
//!   `LanguageFeature::Registry::ContractRegistryTrait::ProvideFileDecoration`
//!   so the `$provideFileDecoration` reverse call reaches the matching
//!   provider.
//! - `URIHandler::SurfaceURIHandler`: URI handlers and external URI openers are
//!   stored in `Feature.MainThread.Services.URIOpeners` (`uriHandler:<handle>`
//!   and the opener id; openers are the unified multi-opener registry consulted
//!   by `NativeHost/OpenExternal`, which evaluates
//!   `ExtHostURIOpeners.$canOpenUri` before opening); `RegisterURIHandler`
//!   mints a host handle with `ApplicationState::GetNextProviderHandle` and
//!   stores the caller's provider handle beside it. `OpenExternal` and
//!   `AsExternalURI` delegate to `Environment::Values::EnvironmentValues`.
//! - `Progress::WorkbenchProgress`: progress reports live in
//!   `ApplicationState.Feature.MainThread.Services.ProgressReports` keyed by a
//!   monotonic handle minted from `Services.NextProgressID` and are mirrored to
//!   Sky as `sky://progress/start`, `sky://notification/progress-update` and
//!   `sky://notification/progress-end`; report/end for an unknown handle is an
//!   idempotent `Ok(())`.
//! - `Common::Services::Surface::Terminal::ShellIntegration::TerminalShellIntegrationTrait`:
//!   shell-integration registrations live in
//!   `ApplicationState.Feature.MainThread.Services.ShellIntegrations` keyed by
//!   the terminal id; `GetShellIntegration` answers `Ok(None)` until a provider
//!   is registered for a live terminal and otherwise reports the terminal's cwd
//!   and shell type; `ExecuteCommand` writes `CommandLine` plus CR into the
//!   terminal's PTY input channel and returns `FeatureNotAvailable` when no
//!   shell integration is registered, the terminal is missing, or its input
//!   channel is absent; `GetShellType` maps the terminal's shell label to
//!   `TerminalShellType` (`None` when unknown).
//! - Refuses a shell-integration registration for an unknown terminal and a
//!   command on a terminal without a PTY input channel with
//!   `FeatureNotAvailable` (mechanism: `Result`).
//! - `Clear_On_Reconnect(<Environment>)`: drops every URI handler/opener,
//!   progress report and shell-integration registration and unregisters every
//!   `FileDecoration` provider from
//!   `ApplicationState.Extension.ProviderRegistration`; the new Cocoon channel
//!   calls it from `CocoonService::open_channel_from_mountain` so a restarted
//!   extension host starts from an empty orphan registry instead of routing
//!   callbacks to handles from the dead host.
//!
//! ## Limits
//!
//! - Progress, URI-handler/opener and shell-integration registrations live in
//!   `ApplicationState` (in memory only, not persisted across restarts). They
//!   are cleared when a new Cocoon channel opens; a host that never opens that
//!   channel (no extension host) keeps its entries until the process exits.
//!   Handles are only unique per process.
//! - `Clear_On_Reconnect` removes only `FileDecoration` entries from the shared
//!   language-provider registry; language-feature providers are cleared by
//!   their own registration lifecycle, not here.
//! - URI handler registrations do not send the `uri.handle` reverse call
//!   themselves: the workbench/DeepLink route owns dispatch through
//!   `Protocol/Reverse`.
//! - `GetShellIntegration` does not track rich command detection or trust state
//!   from OSC 633 sequences; it reports the terminal's cwd and shell type with
//!   `isTrusted: true` and `hasRichCommandDetection: false`.

#[path = "OrphanProvider/Contract.rs"]
pub mod Contract;

#[path = "OrphanProvider/Reconnect.rs"]
pub mod Reconnect;
