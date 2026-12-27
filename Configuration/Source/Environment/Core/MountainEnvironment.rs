//! # LibraryMountain::Environment::Core::MountainEnvironment: dependency-injection container for Mountain
//!
//! ## Contract
//!
//! - `MountainEnvironment` holds `ApplicationHandle`, `ApplicationState` and,
//!   with `AirIntegration`, `AirClient`; it implements `Environment::Trait`,
//!   `ExtensionManagement::Trait`, and every provider trait through
//!   `impl_provider!` - including the `Authentication`, `Chat`, `Comments`,
//!   `LanguageModel`, `Localization`, `Tasks` and `Window` barrel traits whose
//!   defaults the provider modules override with host state.
//! - `Decoration::Trait`, `URIHandler::Trait`, `Progress::Trait` and
//!   `Terminal::ShellIntegration::Trait` are implemented in
//!   `Environment/OrphanProvider.rs` and registered through `impl_provider!`
//!   alongside the other providers; their state lives in the existing
//!   provider/decorations/URI-opener/terminal registries or process-local maps
//!   owned by that module.
//! - `Create(<ApplicationHandle>, <ApplicationState>) -> Self`: builds the
//!   environment with `AirClient: None`; `CreateWithAir` (`AirIntegration`)
//!   accepts an optional client and `SetAirClient` replaces it.
//! - `IsAirAvailable() -> bool`: runs the Air `HealthCheck` RPC on a cloned
//!   client with a 2 s timeout; `false` when no client is attached, the RPC
//!   fails, or it times out; always `false` without `AirIntegration`.
//! - `ScanForExtensions() -> Result<(), Error_Common::Enum>`: scans every
//!   `ExtensionScanPaths` entry for direct child `<dir>/package.json` files,
//!   replaces `ScannedExtensions` with the parsed DTOs keyed by
//!   `Identifier.value` (falling back to `Name`), and skips empty keys.
//! - `GetExtensions() -> Result<Vec<Value>, Error_Common::Enum>` /
//!   `GetExtension(<ID>) -> Result<Option<Value>, Error_Common::Enum>`: read
//!   the scanned map; `GetExtension` rebuilds the JSON object field by field.
//!   `GetExtension`, `GetExtensionManifest`, `ActivateExtension`,
//!   `DeactivateExtension` and `SetExtensionEnabled` resolve `<ID>` against
//!   the scanned keys ASCII-case-insensitively (exact key first) and use the
//!   scanned identifier for metadata and extension-service registry entries.
//! - `GetAllExtensions(<IncludeDisabled>)`: serializes each scanned DTO,
//!   shallow-merges persisted `Enablement::Metadata` and process-local metadata
//!   overrides, and omits an extension that is in
//!   `ExtensionManagement::Enablement::Disabled` or carries `enabled: false`
//!   unless `IncludeDisabled` is true.
//! - `GetExtensionManifest(<ID>)`: reads the installed `package.json` from
//!   `ExtensionLocation` when readable (adding the canonical
//!   `extensionLocation` URL), falls back to the serialized scanned DTO, and
//!   merges persisted `Enablement::Metadata` and process-local metadata
//!   overrides.
//! - `ActivateExtension(<ID>)` / `DeactivateExtension(<ID>)` /
//!   `SetExtensionEnabled(<ID>, <Enabled>)`: require a scanned identifier
//!   (`FeatureNotAvailable` otherwise). Activation follows the state machine
//!   `Registered -> Activating -> Activated/Failed -> Deactivated` in
//!   `Feature.MainThread.Services.Extensions`: `ActivateExtension` records
//!   `Activating`, sends the append-only Cocoon `$activate` request with the
//!   real id and `{ startup: false, extensionId: { value: <ID> },
//!   activationEvent: "*" }`, then records `Activated` on a `true` reply or
//!   `Failed` with `error`/`failedAt` on a `false`, error or unexpected reply;
//!   `DeactivateExtension` records `Deactivated` (there is no `$deactivate` RPC
//!   on `ExtHostExtensionServiceShape`). `SetExtensionEnabled` persists the
//!   global disabled list through `ExtensionManagement::Enablement` and syncs
//!   the extension host delta.
//! - `InstallExtension(<ID>, <Version>)` / `UninstallExtension(<ID>)`: delegate
//!   to the shared `extensions:install` / `extensions:uninstall` handlers and
//!   surface their failures as `ExternalServiceError`; an empty identifier or a
//!   handler no-op (`null`) is refused with `InvalidArgument`.
//! - `MUST` treat unreadable or unparseable `package.json` files as skips: they
//!   are logged and do not abort the scan (mechanism: `match` arms).
//! - Refuses a missing scan directory by returning an empty list; a directory
//!   read failure returns `Error_Common::Enum::FileSystemIO` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Only direct subdirectories of each scan path are inspected for
//!   `package.json`.
//! - `GetExtensions` substitutes `Value::Null` for a DTO that fails to
//!   serialise.
//! - `GetExtension` omits optional fields (`Main`, `Browser`, `ModuleType`,
//!   `ActivationEvents`, `Contributes`) when they are `None`.
//! - Per-path scan errors in `ScanForExtensions` are swallowed; no error is
//!   returned when a path fails.
//! - `GetExtensionManifest` falls back to the serialized scanned DTO when the
//!   installed `package.json` is missing, unreadable or not valid JSON; it does
//!   not validate manifest contents.
//! - `SetExtensionEnabled` writes the global disabled list only; workspace
//!   disabled/enabled overrides are left untouched.
//! - `ActivateExtension` / `DeactivateExtension` do not start or stop the
//!   extension-host process. `ActivateExtension` requires a connected
//!   `cocoon-main` sidecar: when `$activate` cannot be delivered it records
//!   `Failed` and returns `IPCError`. An activation error inside the ext host
//!   is reported asynchronously through `$onExtensionActivationError` and may
//!   arrive after the `$activate` reply; the `Activated` transition checks for
//!   an already-recorded `Failed` state, but a later callback can still
//!   overwrite it. `DeactivateExtension` cannot call the ext host's internal
//!   `_deactivate` because `ExtHostExtensionServiceShape` exposes no
//!   `$deactivate` RPC; it records `Deactivated` only, the ext host runs
//!   `_deactivateAll` on termination, and no `SubscriptionProvider` records are
//!   released (the reserved registry has no extension-owner map; Cocoon
//!   disposes its own listeners and Mountain clears the records when the host
//!   is spawned or killed).

/// Process-local event subscription registry shared by the default provider
/// implementations.
#[path = "SubscriptionProvider.rs"]
pub mod SubscriptionProvider;

/// `Notebook::Trait` implementation over the notebook feature state.
#[path = "NotebookProvider.rs"]
pub mod NotebookProvider;

/// `Environment::Values::Trait` implementation over host state and OS helpers.
#[path = "EnvironmentProvider.rs"]
pub mod EnvironmentProvider;

/// `Decoration::Trait`, `URIHandler::Trait`, `Progress::Trait` and
/// `Terminal::ShellIntegration::Trait` implementations over host state.
#[path = "OrphanProvider.rs"]
pub mod OrphanProvider;

pub mod Contract;

pub mod Helpers;

pub mod ProviderImpl;

pub mod Types;

/// Retained public path for the dependency-injection container type used
/// by the runtime and provider modules
/// (`Environment::MountainEnvironment::MountainEnvironment`).
pub use Types::MountainEnvironment::Struct as MountainEnvironment;
