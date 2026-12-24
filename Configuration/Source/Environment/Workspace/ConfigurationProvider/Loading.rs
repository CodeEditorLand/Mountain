//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading: load and merge
//!
//! ## Contract
//!
//! - `ReadAndParseConfigurationFile(<Environment>, <Path>) -> Result<Value,
//!   Error_Common::Enum>`: reads and parses one settings file, caching the
//!   parsed value for 250 ms; missing, unreadable or malformed files yield an
//!   empty object. Dotted top-level keys (`editor.fontSize`) and dotted keys
//!   inside `[<language>]` blocks are normalized into nested objects before the
//!   value is cached, so every reader sees the nested tree. Missing or
//!   unreadable files cache an empty object for the same 250 ms window so a
//!   per-read folder overlay does not probe disk on every configuration read.
//! - `Fn(<Environment>) -> Result<(), Error_Common::Enum>`: re-reads Default ->
//!   User -> Workspace and, in a single-folder workspace, that folder's
//!   `.vscode/settings.json` (the vanilla workspace settings file), merges the
//!   in-memory `Memory` target layer on top, and stores the recursively merged,
//!   normalized object in `GlobalConfiguration`. Multi-root folder settings
//!   stay resource-scoped and are applied per read by `LoadFolderLayerForRead`,
//!   never globally.
//! - `EffectiveConfigurationForRead(<Environment>, <Resource>) -> Result<Value,
//!   Error_Common::Enum>`: the shared read helper: `GlobalConfiguration`,
//!   overlaid with the workspaceFolder layer selected by `Resource` and then
//!   with the in-memory `Memory` layer, so `GetConfigurationValue`,
//!   `EnvironmentProvider` lookups and `mountain_get_configuration` see the
//!   same multi-root and memory-aware effective configuration.
//! - `LoadFolderLayerForRead(<Environment>, <Resource>) -> Result<Value,
//!   Error_Common::Enum>`: returns the workspaceFolder layer for a read: the
//!   containing folder's settings when `Resource` lies inside an open folder,
//!   every folder's settings in index order when no resource is given, and an
//!   empty object when a resource lies outside every open folder.
//! - `NormalizeSettingsTree`, `MergeSettingsTrees`, `MergeValues`,
//!   `SetDottedValue`, `RemoveDottedValue`: pure helpers for the nested config
//!   tree. `NormalizeSettingsTree` splits dotted configuration keys only at the
//!   top level of a settings object and inside `[<language>]` blocks, leaving
//!   map-valued settings (such as `files.exclude` glob keys) intact.
//! - `FolderContainingResource`, `FolderSettingsPath`, `ResourceURLOf`: folder
//!   selection shared by reads, inspection and `WorkspaceFolder` writes.
//! - `ApplySettingsWrite`: shared dot-path write (`Null` removes and prunes)
//!   used by the `Memory` target, optionally inside a `[<language>]` block.
//! - `IsLanguageOverrideKey`, `LanguageIdentifiersOfKey`, `LanguageValueFor`,
//!   `LanguageLayerFor`, `LanguageIdentifiersFor`, `HasLanguageOverride`: parse
//!   `[a]` and multi-identifier `[a][b]` override blocks, resolve the language
//!   value for a requested identifier, list every identifier that defines a
//!   key, and test whether an override already exists.
//! - `CollectDefaultConfigurations(<ApplicationState>) -> Result<Value,
//!   Error_Common::Enum>`: collects extension `contributes.configuration`
//!   defaults in both object and array shapes.
//! - `ClearSettingsFileCache()`: drops every cached parse.
//! - `MUST` never propagate read or parse failures from
//!   `ReadAndParseConfigurationFile`; those return an empty object.
//! - Scope precedence: default < user < workspace < workspaceFolder < memory;
//!   `[<language>]` overrides are merged per scope and applied on top of the
//!   effective base value, so a language value wins over any base value.
//! - A multi-identifier block (`[a][b]`) applies to both `a` and `b`; when
//!   several matching blocks define the same key their values merge
//!   recursively, with multi-identifier blocks applied before the single
//!   `[<identifier>]` block so the single-language block wins.
//! - Round-trip invariant: a value written through `UpdateConfigurationValue`
//!   (base, language block or `Memory` layer) is visible through
//!   `EffectiveConfigurationForRead`/`GetConfigurationValue` and, for the
//!   memory layer, through `InspectConfigurationValue`'s `MemoryValue`.
//!
//! ## Limits
//!
//! - Objects merge recursively across scopes (matching vanilla
//!   `mergeContents`); arrays and scalars are replaced by the later scope.
//! - `ReadAndParseConfigurationFile` and `CollectDefaultConfigurations` never
//!   return `Err`; their `Result` is always `Ok`.
//! - Cache entries (successful parses and empty results for missing/unreadable
//!   files) are per path and expire after 250 ms.
//!
//! Cohesive mechanism: ClearSettingsFileCache, ReadAndParseConfigurationFile,
//! Fn, LoadFolderLayerForRead, CollectDefaultConfigurations and the tree
//! helpers share the parse cache and merge state.

pub mod Language;
pub mod Load;
pub mod Merge;
pub mod Paths;
pub mod State;

pub(crate) use Language::HasLanguageOverride::Fn as HasLanguageOverride;
pub(crate) use Language::IsLanguageOverrideKey::Fn as IsLanguageOverrideKey;
pub(crate) use Language::LanguageIdentifiersFor::Fn as LanguageIdentifiersFor;
pub(crate) use Language::LanguageIdentifiersOfKey::Fn as LanguageIdentifiersOfKey;
pub(crate) use Language::LanguageLayerFor::Fn as LanguageLayerFor;
pub(crate) use Language::LanguageValueFor::Fn as LanguageValueFor;
pub(crate) use Language::LookupDottedMap::Fn as LookupDottedMap;
pub(crate) use Language::MatchingLanguageBlocks::Fn as MatchingLanguageBlocks;
pub(crate) use Load::CollectDefaultConfigurations::Fn as CollectDefaultConfigurations;
pub(crate) use Load::Fn::Fn as Fn;
pub(crate) use Load::InsertDottedDefault::Fn as InsertDottedDefault;
pub(crate) use Merge::ApplySettingsWrite::Fn as ApplySettingsWrite;
pub(crate) use Merge::InsertDottedEntry::Fn as InsertDottedEntry;
pub(crate) use Merge::MergeSettingsTrees::Fn as MergeSettingsTrees;
pub(crate) use Merge::MergeValues::Fn as MergeValues;
pub(crate) use Merge::NormalizeSettingsTree::Fn as NormalizeSettingsTree;
pub(crate) use Merge::RemoveDottedRecursive::Fn as RemoveDottedRecursive;
pub(crate) use Merge::RemoveDottedValue::Fn as RemoveDottedValue;
pub(crate) use Merge::SetDottedValue::Fn as SetDottedValue;
pub(crate) use Paths::EffectiveConfigurationForRead::Fn as EffectiveConfigurationForRead;
pub(crate) use Paths::FolderContainingResource::Fn as FolderContainingResource;
pub(crate) use Paths::FolderSettingsPath::Fn as FolderSettingsPath;
pub(crate) use Paths::FolderSettingsPathsForRead::Fn as FolderSettingsPathsForRead;
pub(crate) use Paths::LoadFolderLayerForRead::Fn as LoadFolderLayerForRead;
pub(crate) use Paths::ReadAndParseConfigurationFile::Fn as ReadAndParseConfigurationFile;
pub(crate) use Paths::ResourceURLOf::Fn as ResourceURLOf;
pub(crate) use State::ClearSettingsFileCache::Fn as ClearSettingsFileCache;
pub(crate) use State::SettingsFileCache::Fn as SettingsFileCache;
pub(crate) use State::SettingsFileCacheTTLMilliseconds::Const as SettingsFileCacheTTLMilliseconds;

#[cfg(test)]
mod Test;
