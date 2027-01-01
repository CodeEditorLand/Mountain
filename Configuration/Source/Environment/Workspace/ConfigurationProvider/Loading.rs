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
//! - The Cocoon configuration init payload
//!   (`ProcessManagement::InitializationData::Configuration::
//!   ConstructConfigurationInitializationData`) reads its user, workspace and
//!   per-folder layers through `ReadAndParseConfigurationFile`, so it shares
//!   this one parse cache and its 250 ms TTL / `ClearSettingsFileCache`
//!   invalidation instead of parsing settings files again.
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
//! - `IsLanguageOverrideKey`, `LanguageIdentifiersOfKey`, `LanguageValueFor`,
//!   `LanguageLayerFor`, `LanguageIdentifiersFor`, `MatchingLanguageBlocks`:
//!   parse `[a]` and multi-identifier `[a][b]` override blocks, resolve the
//!   language value for a requested identifier and list every identifier that
//!   defines a key. `Runtime::Update::{Apply, HasLanguageOverride,
//!   SelectLanguage}` own the settings write and override selection.
//! - The default tree (generated built-in rows plus scanned-extension
//!   contributed defaults through `Runtime::ExtensionDefaults`), scoped merge
//!   precedence, language overlay, settings write and change payloads are
//!   owned by `ConfigurationProvider::Runtime`;
//!   `Loading` owns file parsing/caching and the pure tree primitives
//!   (`NormalizeSettingsTree`, `MergeSettingsTrees`, `MergeValues`,
//!   `SetDottedValue`, `RemoveDottedValue`, language-block matching).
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
//! - `ReadAndParseConfigurationFile` never returns `Err`; its `Result` is
//!   always `Ok`. `Runtime::Defaults::Fn` returns `Err` only when a generated
//!   model default text is not valid JSON.
//! - Cache entries (successful parses and empty results for missing/unreadable
//!   files) are per path and expire after 250 ms.
//!
//! Cohesive mechanism: ClearSettingsFileCache, ReadAndParseConfigurationFile,
//! Fn, LoadFolderLayerForRead and the tree helpers share the parse cache;
//! `Runtime` composes the tree helpers with the generated
//! `Land.ConfigurationModel/1` defaults and change payloads.

pub mod Language;

pub mod Load;

pub mod Merge;

pub mod Paths;

pub mod State;

#[cfg(test)]
mod Test;

pub(crate) use Language::{

	IsLanguageOverrideKey::Fn as IsLanguageOverrideKey,

	LanguageIdentifiersFor::Fn as LanguageIdentifiersFor,

	LanguageIdentifiersOfKey::Fn as LanguageIdentifiersOfKey,

	LanguageLayerFor::Fn as LanguageLayerFor,

	LanguageValueFor::Fn as LanguageValueFor,

	MatchingLanguageBlocks::Fn as MatchingLanguageBlocks,
};

pub(crate) use Load::Fn::Fn;

pub(crate) use Merge::{

	InsertDottedEntry::Fn as InsertDottedEntry,

	MergeSettingsTrees::Fn as MergeSettingsTrees,

	MergeValues::Fn as MergeValues,

	NormalizeSettingsTree::Fn as NormalizeSettingsTree,

	RemoveDottedRecursive::Fn as RemoveDottedRecursive,

	RemoveDottedValue::Fn as RemoveDottedValue,

	SetDottedValue::Fn as SetDottedValue,
};

pub(crate) use Paths::{

	EffectiveConfigurationForRead::Fn as EffectiveConfigurationForRead,

	FolderContainingResource::Fn as FolderContainingResource,

	FolderSettingsPath::Fn as FolderSettingsPath,

	FolderSettingsPathsForRead::Fn as FolderSettingsPathsForRead,

	LoadFolderLayerForRead::Fn as LoadFolderLayerForRead,

	ReadAndParseConfigurationFile::Fn as ReadAndParseConfigurationFile,

	ResourceURLOf::Fn as ResourceURLOf,
};

pub(crate) use State::{

	ClearSettingsFileCache::Fn as ClearSettingsFileCache,

	SettingsFileCache::Fn as SettingsFileCache,

	SettingsFileCacheTTLMilliseconds::Const as SettingsFileCacheTTLMilliseconds,
};
