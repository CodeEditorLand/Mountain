//! # LibraryMountain::ProcessManagement::InitializationData: bootstrap payload builders
//!
//! ## Contract
//!
//! - Declares the bootstrap payload categories: `Sandbox`
//!   (`ISandboxConfiguration` for Sky), `ExtensionHost`
//!   (`IExtensionHostInitData` for Cocoon), `Configuration`
//!   (`IConfigurationInitData` and `configuration.changed`) and `Identity`
//!   (session, machine and new-install identity).
//! - `Sandbox::ConstructSandboxConfiguration::Fn(<ApplicationHandle>,
//!   <ApplicationState>) -> Result<Value, Error_Common::Enum>`: builds the
//!   `ISandboxConfiguration` payload for Sky (host paths, platform/arch
//!   mapping, versions, machine/session ids, user env, storage paths, profiles,
//!   product configuration, `appLanguage` from `GetLanguage`/`locale`,
//!   `appUriScheme` from `ProductURLProtocol`).
//! - `ExtensionHost::ConstructExtensionHostInitializationData::Fn(<Environment>)
//!   -> Result<Value, Error_Common::Enum>`: builds the
//!   `IExtensionHostInitData` payload for Cocoon (environment URLs, resolved
//!   `appLanguage`/`appUriScheme`, enabled extensions, workspace folders,
//!   telemetry ids and version/quality/commit), including `landConfiguration`;
//!   resolves language/URI scheme before return. The `environment` block seeds
//!   `shell` (the `env.shell` terminal-profile resolution with `SHELL`/`COMSPEC`
//!   fallback), `isNewAppInstall` (through the local `IsNewAppInstallAt` storage-
//!   marker helper: `true` until the profile's `User/globalStorage/storage.json`
//!   exists) and `isPortable: false` so the extension host's `env` namespace no
//!   longer falls back to synthesized defaults. `environment.isNewAppInstall` is
//!   distinct from the extension API `env.isNewAppInstall` surface: vanilla
//!   computes that value from `telemetryInfo.firstSessionDate` (the fixed
//!   `FirstSessionDate` seed), so the `VSCodeAPI/env/isNewAppInstall` tile is
//!   `false`.
//! - `Configuration::ConstructConfigurationInitializationData::Fn(<Environment>)
//!   -> Value` (async): builds the vanilla `IConfigurationInitData` shape
//!   (`defaults`, `policy`, `application`, `userLocal`, `userRemote`,
//!   `workspace`, `folders`, `configurationScopes`) from Mountain's merged
//!   configuration plus the user, workspace and per-folder `settings.json`
//!   files, normalizing dotted keys into the nested tree `ConfigurationModel`
//!   expects. The user, workspace and folder layers are read through the
//!   shared `ConfigurationProvider::Loading::ReadAndParseConfigurationFile`
//!   owner, so init data reuses the `SettingsFileCache` parse cache instead of
//!   reading settings files again.
//! - `Configuration::SendCocoonConfigurationChanged::Fn(<Environment>,
//!   <Change>)`: sends the full configuration plus the typed vanilla
//!   `IConfigurationChange` (`Runtime::Change`) to `cocoon-main` as
//!   `configuration.changed`; send failures are logged and swallowed.
//! - `Identity::SessionID::Fn() -> &'static str`: returns the process-wide
//!   session UUID, generated once on first access.
//! - `Identity::FirstSessionDate::Const`: the fixed `2024-01-01T00:00:00.000Z`
//!   seed for `telemetryInfo.firstSessionDate`; vanilla derives the extension
//!   API `env.isNewAppInstall` from it (install age under 24 hours), so the
//!   `VSCodeAPI/env/isNewAppInstall` tile is `false`.
//! - `Identity::NewInstallMarker::Fn(<AppDataDir>) -> PathBuf` and
//!   `Identity::IsNewAppInstallAt::Fn(<AppDataDir>) -> bool`: the
//!   `User/globalStorage/storage.json` marker and the
//!   `environment.isNewAppInstall` policy (`true` until the marker exists).
//! - `MUST` reuse one session ID and one cached machine ID across both
//!   payloads.
//! - `MUST` read every default-profile path from `Common::Profile::Layout`
//!   (mechanism: `Layout::Table::Resources::Const` and the `Layout::Storage::*`
//!   constants).
//! - Refuses unresolvable host directories, paths or URLs by returning
//!   `Error_Common::Enum::ConfigurationLoad` (mechanism: `Result` and `?`).
//! - Refuses a workspace-identifier error from `ApplicationState` by
//!   propagating it (mechanism: `Result` and `?`).
//!
//! ## Limits
//!
//! - Does not guarantee the generated machine ID was persisted; write and
//!   directory failures are logged and the ID is still returned.
//! - Does not guarantee `logsPath` exists; directory creation is best-effort.
//! - Does not filter disabled extensions itself; it asks
//!   `ExtensionManagement::Enablement::Disabled`.
//! - Does not recover separate extension-default layers: the merged
//!   `GlobalConfiguration` map (defaults + user + workspace and, in a
//!   single-folder workspace, the workspace settings file, normalized) is sent
//!   as `defaults.contents`, with the user/workspace/folder settings files
//!   added as their own layers.
//!
//! Cohesive mechanism: `Sandbox::ConstructSandboxConfiguration::Fn` and
//! `ExtensionHost::ConstructExtensionHostInitializationData::Fn` share the
//! session/machine caches and the `Identity::GetOrGenerateMachineID::Fn`
//! helper.

/// Configuration init payload builders and the `configuration.changed`
/// notification.
pub mod Configuration;

/// Extension-host init payload builder and language helper.
pub mod ExtensionHost;

/// Session, machine and new-install identity helpers.
pub mod Identity;

/// Sky sandbox configuration payload builder and language helpers.
pub mod Sandbox;

#[cfg(test)]
mod Test;
