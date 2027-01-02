//! # LibraryMountain::Environment::Workspace::ConfigurationProvider: merged-cache reads for `GetConfigurationValue`
//!
//! ## Contract
//!
//! - `Runtime` is the one typed configuration runtime over the generated
//!   `Land.ConfigurationModel/1` tables: scope/default resolution, validation,
//!   scoped get/inspect/update, override precedence and typed change payloads.
//! - `Configuration::Provider::Trait` and
//!   `Configuration::Inspector::ConfigurationInspector` for
//!   `MountainEnvironment`: the two impl blocks delegate to `GetValue`
//!   (merged-cache read plus workspaceFolder/resource and memory overlays),
//!   `UpdateValue` (normalized dot-path persist + re-merge, including the
//!   persistent in-memory `Memory` layer), `InspectValue` (per-scope
//!   introspection with folder, memory and multi-identifier language overrides)
//!   and the public `Loading` module (normalizing parse/cache of default, user,
//!   workspace, per-folder `.vscode/settings.json` and memory layers).
//! - Dotted configuration keys are normalized into the nested tree on load and
//!   on update, so a value written through `UpdateConfigurationValue` reads
//!   back through `GetConfigurationValue` (theme readers, Wind
//!   `configuration:get`, extension `$getConfiguration`).
//! - `Configuration::Provider::Trait::OnDidChangeConfiguration` records the
//!   listener handle in `SubscriptionProvider` under
//!   `workspace.onDidChangeConfiguration`.
//! - `MUST` expose `Loading` publicly for external callers such as
//!   `ConfigurationInitialize`; `UpdateValue` is crate-visible for the native
//!   file router's saved-settings notification and the other helpers stay
//!   private.
//! - `MUST` propagate helper errors as `Error_Common::Enum`.
//!
//! ## Limits
//!
//! - Nothing at this level: each helper owns its read, write, inspect or load
//!   mechanism.
//! - `OnDidChangeConfiguration` records its listener handle in the reserved
//!   `SubscriptionProvider` registry, which is bookkeeping only and delivers
//!   nothing; configuration changes reach extensions out-of-band through
//!   Cocoon's `$acceptConfigurationChanged` reverse notification.
//!
//! Cohesive mechanism: the two trait impls delegate to GetValue, UpdateValue,
//! InspectValue and Loading; splitting them would separate one provider
//! surface.

/// Merged-cache reads for `GetConfigurationValue`.
mod GetValue;

/// One typed configuration runtime over the generated model.
pub mod Runtime;

/// File writes and re-merge for `UpdateConfigurationValue`.
pub(crate) mod UpdateValue;

/// Per-scope introspection for `InspectConfigurationValue`.
mod InspectValue;

/// Configuration loading: parses, caches, and merges configuration files from
/// disk for external callers such as `ConfigurationInitialize`.
pub mod Loading;

pub mod Contract;
