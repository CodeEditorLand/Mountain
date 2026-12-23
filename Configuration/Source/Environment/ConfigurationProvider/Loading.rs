//! # LibraryMountain::Environment::ConfigurationProvider::Loading: load and merge
//!
//! ## Contract
//!
//! - `ReadAndParseConfigurationFile(<Environment>, <Path>) -> Result<Value,
//!   Error_Common::Enum>`: reads and parses one settings file, caching the
//!   parsed value for 250 ms; missing, unreadable or malformed files yield an
//!   empty object. Dotted top-level keys (`editor.fontSize`) and dotted keys
//!   inside `[<language>]` blocks are normalized into nested objects before
//!   the value is cached, so every reader sees the nested tree. Missing or
//!   unreadable files cache an empty object for the same 250 ms window so a
//!   per-read folder overlay does not probe disk on every configuration read.
//! - `Fn(<Environment>) -> Result<(), Error_Common::Enum>`: re-reads Default ->
//!   User -> Workspace and, in a single-folder workspace, that folder's
//!   `.vscode/settings.json` (the vanilla workspace settings file), merges the
//!   in-memory `Memory` target layer on top, and stores the recursively
//!   merged, normalized object in `GlobalConfiguration`. Multi-root folder
//!   settings stay resource-scoped and are applied per read by
//!   `LoadFolderLayerForRead`, never globally.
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
//!   tree. `NormalizeSettingsTree` splits dotted configuration keys only at
//!   the top level of a settings object and inside `[<language>]` blocks,
//!   leaving map-valued settings (such as `files.exclude` glob keys) intact.
//! - `FolderContainingResource`, `FolderSettingsPath`, `ResourceURLOf`: folder
//!   selection shared by reads, inspection and `WorkspaceFolder` writes.
//! - `ApplySettingsWrite`: shared dot-path write (`Null` removes and prunes)
//!   used by the `Memory` target, optionally inside a `[<language>]` block.
//! - `IsLanguageOverrideKey`, `LanguageIdentifiersOfKey`, `LanguageValueFor`,
//!   `LanguageLayerFor`, `LanguageIdentifiersFor`, `HasLanguageOverride`:
//!   parse `[a]` and multi-identifier `[a][b]` override blocks, resolve the
//!   language value for a requested identifier, list every identifier that
//!   defines a key, and test whether an override already exists.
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

use std::{
	collections::HashMap,
	path::PathBuf,
	sync::{Arc, Mutex, OnceLock},
	time::{Duration, Instant},
};

use bbtree::unsync::BBTreeMap;
use Common::{
	Effect::RunTime::Trait as _,
	Error::Common as Error_Common,
	FileSystem::ReadFile::Fn as ReadFile,
};
use serde_json::{Map, Value};
use tauri::Manager;

use crate::{
	ApplicationState::DTO::MergedConfigurationStateDTO::MergedConfigurationStateDTO,
	ApplicationState::DTO::WorkSpaceFolderStateDTO::WorkSpaceFolderStateDTO,
	Environment::Utility,
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

/// Short TTL cache for parsed `settings.json` reads: repeated reads within
/// `SettingsFileCacheTTLMilliseconds` reuse the parsed `Value`; 250 ms keeps
/// user edits visible within a quarter-second.
const SettingsFileCacheTTLMilliseconds:u64 = 250;

/// One cached parse and the instant it was stored.
struct CachedSettingsValue {
	/// When `Parsed` was read.
	StoredAt:Instant,

	/// Parsed JSON content of the settings file.
	Parsed:Value,
}

/// Returns the process-wide settings parse cache.
///
/// `bbtree::unsync::BBTreeMap` accepts only inline keys and panics on heap
/// keys (`PathBuf`), so the map lives behind a `std::sync::Mutex` (the same
/// class fixed in Grove/Cache/Air). The lock is never held across an `.await`.
fn SettingsFileCache() -> &'static Mutex<BBTreeMap<PathBuf, CachedSettingsValue>>
{
	static Cache:OnceLock<Mutex<BBTreeMap<PathBuf, CachedSettingsValue>>> =
		OnceLock::new();

	Cache.get_or_init(|| Mutex::new(BBTreeMap::new()))
}

/// Drops every cached `settings.json` parse. Caller: `UpdateValue` after
/// writing settings.
pub(crate) fn ClearSettingsFileCache() {
	if let Ok(mut Cache) = SettingsFileCache().lock() {
		Cache.clear();
	}
}

/// Returns `true` for a `[<language>]` override block key (`[rust]`,
/// `[typescript][javascript]`). Dotted keys inside such blocks are normalized
/// like top-level settings keys.
pub(super) fn IsLanguageOverrideKey(Key:&str) -> bool {
	Key.starts_with('[') && Key.ends_with(']')
}

/// Returns the language identifiers named by a `[<a>][<b>]` override block
/// key, in written order. `[rust]` yields `["rust"]`; `[a][b]` yields
/// `["a", "b"]`; empty identifiers are skipped.
pub(super) fn LanguageIdentifiersOfKey(Key:&str) -> Vec<&str> {
	let mut Identifiers = Vec::new();

	let mut Rest = Key;

	while let Some(Open) = Rest.find('[') {
		let AfterOpen = &Rest[Open + 1..];

		match AfterOpen.find(']') {
			Some(Close) => {
				let Identifier = &AfterOpen[..Close];

				if !Identifier.is_empty() {
					Identifiers.push(Identifier);
				}

				Rest = &AfterOpen[Close + 1..];
			},

			None => break,
		}
	}

	Identifiers
}

/// Looks `Path` up as a dot-separated path starting at the map `Node`.
fn LookupDottedMap<'a>(
	Node:&'a Map<String, Value>,

	Path:&str,
) -> Option<&'a Value> {
	let mut Parts = Path.split('.');

	let First = Parts.next()?;

	let mut Current = Node.get(First)?;

	for Segment in Parts {
		Current = Current.get(Segment)?;
	}

	Some(Current)
}

/// Collects the override blocks in `Layer` that name `Identifier`, ordered
/// least-specific first: multi-identifier blocks before the single
/// `[<Identifier>]` block, so a single-language block wins when both define the
/// same key.
fn MatchingLanguageBlocks<'a>(
	Layer:&'a Value,

	Identifier:&str,
) -> Vec<(&'a String, &'a Value)> {
	let Some(Object) = Layer.as_object() else {
		return Vec::new();
	};

	let mut Blocks:Vec<(&String, &Value)> = Vec::new();

	for (BlockKey, Block) in Object {
		if !IsLanguageOverrideKey(BlockKey) {
			continue;
		}

		if !LanguageIdentifiersOfKey(BlockKey)
			.iter()
			.any(|Each| *Each == Identifier)
		{
			continue;
		}

		Blocks.push((BlockKey, Block));
	}

	Blocks.sort_by_key(|(BlockKey, _)| {
		std::cmp::Reverse(LanguageIdentifiersOfKey(BlockKey.as_str()).len())
	});

	Blocks
}

/// Returns the language-specific value of `Key` for `Identifier` in `Layer`:
/// every `[<a>][<b>]` block naming `Identifier` contributes, with matching
/// blocks merged recursively (multi-identifier blocks first, the single
/// `[<Identifier>]` block last).
pub(super) fn LanguageValueFor(
	Layer:&Value,

	Identifier:&str,

	Key:&str,
) -> Option<Value> {
	let mut Result:Option<Value> = None;

	for (_, Block) in MatchingLanguageBlocks(Layer, Identifier) {
		let Some(BlockObject) = Block.as_object() else {
			continue;
		};

		let Some(Entry) = LookupDottedMap(BlockObject, Key) else {
			continue;
		};

		match Result {
			Some(ref mut Existing) => MergeValues(Existing, Entry.clone()),

			None => Result = Some(Entry.clone()),
		}
	}

	Result
}

/// Merges every `[<a>][<b>]` override block in `Layer` that names `Identifier`
/// into one settings map (multi-identifier blocks first, the single
/// `[<Identifier>]` block last). Used by `GetConfigurationValue` to overlay
/// language values on the effective base.
pub(super) fn LanguageLayerFor(
	Layer:&Value,

	Identifier:&str,
) -> Map<String, Value> {
	let mut Merged = Map::new();

	for (_, Block) in MatchingLanguageBlocks(Layer, Identifier) {
		if let Some(BlockObject) = Block.as_object() {
			MergeSettingsTrees(&mut Merged, BlockObject);
		}
	}

	Merged
}

/// Lists every language identifier whose `[<a>][<b>]` block in `Layer` defines
/// `Key` (dotted lookup), splitting multi-identifier blocks and de-duplicating
/// in block-key order.
pub(super) fn LanguageIdentifiersFor(Layer:&Value, Key:&str) -> Vec<String> {
	let Some(Object) = Layer.as_object() else {
		return Vec::new();
	};

	let mut Identifiers:Vec<String> = Vec::new();

	for (BlockKey, Block) in Object {
		if !IsLanguageOverrideKey(BlockKey) {
			continue;
		}

		let Some(BlockObject) = Block.as_object() else {
			continue;
		};

		if LookupDottedMap(BlockObject, Key).is_none() {
			continue;
		}

		for Identifier in LanguageIdentifiersOfKey(BlockKey) {
			if !Identifiers.iter().any(|Each| Each == Identifier) {
				Identifiers.push(Identifier.to_string());
			}
		}
	}

	Identifiers
}

/// Returns `true` when the normalized settings map `Root` already has a
/// language override for `Key` under any `[<a>][<b>]` block naming `LangID`.
/// Used by the `scopeToLanguage: undefined` fallback.
pub(super) fn HasLanguageOverride(
	Root:&Map<String, Value>,

	LangID:&str,

	Key:&str,
) -> bool {
	for (BlockKey, Block) in Root {
		if !IsLanguageOverrideKey(BlockKey) {
			continue;
		}

		if !LanguageIdentifiersOfKey(BlockKey)
			.iter()
			.any(|Each| *Each == LangID)
		{
			continue;
		}

		if let Some(BlockObject) = Block.as_object() {
			if LookupDottedMap(BlockObject, Key).is_some() {
				return true;
			}
		}
	}

	false
}

/// Applies one dot-path write to a normalized settings map. `Value_` being
/// `Null` removes the key and prunes empty intermediate objects. With
/// `Language` set, the write targets the `[<language>]` block instead of the
/// base key.
pub(super) fn ApplySettingsWrite(
	Root:&mut Map<String, Value>,

	Key:&str,

	Value_:Value,

	Language:Option<&str>,
) {
	match Language {
		Some(LangID) => {
			let ScopeKey = format!("[{}]", LangID);

			if Value_.is_null() {
				if let Some(Block) = Root
					.get_mut(&ScopeKey)
					.and_then(Value::as_object_mut)
				{
					let _ = RemoveDottedValue(Block, Key);

					if Block.is_empty() {
						Root.remove(&ScopeKey);
					}
				}
			} else {
				let Entry = Root
					.entry(ScopeKey)
					.or_insert_with(|| Value::Object(Map::new()));

				if let Some(Block) = Entry.as_object_mut() {
					SetDottedValue(Block, Key, Value_);
				}
			}
		},

		None => {
			if Value_.is_null() {
				let _ = RemoveDottedValue(Root, Key);
			} else {
				SetDottedValue(Root, Key, Value_);
			}
		},
	}
}

/// Splits one dotted configuration key into nested object nodes and merges
/// `Entry` into the leaf. Non-dotted keys merge object values recursively;
/// scalars and arrays replace the existing value.
fn InsertDottedEntry(
	Tree:&mut Map<String, Value>,

	Key:&str,

	Entry:Value,
) {
	let Parts:Vec<&str> = Key.split('.').collect();

	let Some((Last, Parents)) = Parts.split_last() else {
		return;
	};

	let mut Current = Tree;

	for Segment in Parents {
		let Child = Current
			.entry((*Segment).to_string())
			.or_insert_with(|| Value::Object(Map::new()));

		if !Child.is_object() {
			*Child = Value::Object(Map::new());
		}

		Current = match Child.as_object_mut() {
			Some(Next) => Next,

			None => return,
		};
	}

	match Current.get_mut(*Last) {
		Some(Existing) => MergeValues(Existing, Entry),

		None => {
			Current.insert((*Last).to_string(), Entry);
		},
	}
}

/// Normalizes a raw settings object into the nested configuration tree:
/// dotted top-level keys (`editor.fontSize`) and dotted keys inside
/// `[<language>]` blocks are split into nested objects. Map-valued settings
/// such as `files.exclude` keep their literal keys.
pub(crate) fn NormalizeSettingsTree(Raw:&Map<String, Value>) -> Map<String, Value> {
	let mut Tree = Map::new();

	for (Key, Entry) in Raw {
		if IsLanguageOverrideKey(Key) {
			match Entry.as_object() {
				Some(Block) => {
					let NormalizedBlock = NormalizeSettingsTree(Block);

					InsertDottedEntry(
						&mut Tree,
						Key,
						Value::Object(NormalizedBlock),
					);
				},

				None => {
					InsertDottedEntry(&mut Tree, Key, Entry.clone());
				},
			}
		} else {
			InsertDottedEntry(&mut Tree, Key, Entry.clone());
		}
	}

	Tree
}

/// Deep-merges `Overlay` into `Base`: objects merge recursively, while arrays
/// and scalars are replaced by the overlay value.
pub(super) fn MergeValues(Base:&mut Value, Overlay:Value) {
	match Overlay {
		Value::Object(OverlayMap) => {
			if let Some(BaseMap) = Base.as_object_mut() {
				for (Key, Entry) in OverlayMap {
					match BaseMap.get_mut(&Key) {
						Some(Existing) => MergeValues(Existing, Entry),

						None => {
							BaseMap.insert(Key, Entry);
						},
					}
				}
			} else {
				*Base = Value::Object(OverlayMap);
			}
		},

		Other => {
			*Base = Other;
		},
	}
}

/// Merges every top-level entry of `Overlay` into `Base`.
pub(super) fn MergeSettingsTrees(
	Base:&mut Map<String, Value>,

	Overlay:&Map<String, Value>,
) {
	for (Key, Entry) in Overlay {
		match Base.get_mut(Key) {
			Some(Existing) => MergeValues(Existing, Entry.clone()),

			None => {
				Base.insert(Key.clone(), Entry.clone());
			},
		}
	}
}

/// Writes `Value_` at the dotted path `Key` in the nested `Tree`, creating
/// intermediate objects as needed.
pub(super) fn SetDottedValue(
	Tree:&mut Map<String, Value>,

	Key:&str,

	Value_:Value,
) {
	let Parts:Vec<&str> = Key.split('.').collect();

	let Some((Last, Parents)) = Parts.split_last() else {
		return;
	};

	let mut Current = Tree;

	for Segment in Parents {
		let Child = Current
			.entry((*Segment).to_string())
			.or_insert_with(|| Value::Object(Map::new()));

		if !Child.is_object() {
			*Child = Value::Object(Map::new());
		}

		Current = match Child.as_object_mut() {
			Some(Next) => Next,

			None => return,
		};
	}

	Current.insert((*Last).to_string(), Value_);
}

/// Removes the value at the dotted path `Key` from the nested `Tree`, pruning
/// intermediate objects that become empty. Returns `true` when a value was
/// removed.
pub(super) fn RemoveDottedValue(
	Tree:&mut Map<String, Value>,

	Key:&str,
) -> bool {
	let Parts:Vec<&str> = Key.split('.').collect();

	RemoveDottedRecursive(Tree, &Parts)
}

/// Recursive worker for `RemoveDottedValue`.
fn RemoveDottedRecursive(
	Tree:&mut Map<String, Value>,

	Parts:&[&str],
) -> bool {
	let Some((Head, Rest)) = Parts.split_first() else {
		return false;
	};

	if Rest.is_empty() {
		return Tree.remove(*Head).is_some();
	}

	let Removed = match Tree.get_mut(*Head).and_then(Value::as_object_mut) {
		Some(Child) => RemoveDottedRecursive(Child, Rest),

		None => false,
	};

	if Removed
		&& Tree
			.get(*Head)
			.and_then(Value::as_object)
			.is_some_and(|Child| Child.is_empty())
	{
		Tree.remove(*Head);
	}

	Removed
}

/// Parses a serialized resource override (`URIComponents` DTO, `{ external }`,
/// `{ value }` or a URI string) into a URL.
pub(super) fn ResourceURLOf(Resource:Option<&Value>) -> Option<url::Url> {
	match Resource? {
		Value::String(Text) => url::Url::parse(Text).ok(),

		Value::Object(Object) => {
			if let Some(External) =
				Object.get("external").and_then(Value::as_str)
			{
				if !External.is_empty() {
					return url::Url::parse(External).ok();
				}
			}

			if let Some(Text) = Object.get("value").and_then(Value::as_str) {
				if !Text.is_empty() {
					return url::Url::parse(Text).ok();
				}
			}

			let Scheme = Object
				.get("scheme")
				.and_then(Value::as_str)
				.unwrap_or("file");

			let Authority = Object
				.get("authority")
				.and_then(Value::as_str)
				.unwrap_or("");

			let Path =
				Object.get("path").and_then(Value::as_str).unwrap_or("");

			let Text = if Authority.is_empty() {
				format!("{}:{}", Scheme, Path)
			} else {
				format!("{}://{}{}", Scheme, Authority, Path)
			};

			url::Url::parse(&Text).ok()
		},

		_ => None,
	}
}

/// Returns the open folder that contains `Resource` (scheme, authority and
/// path-boundary match), preferring the most specific (longest) folder path.
/// `None` when the resource is absent, unparseable or outside every folder.
pub(super) fn FolderContainingResource(
	Folders:&[WorkSpaceFolderStateDTO],

	Resource:Option<&Value>,
) -> Option<WorkSpaceFolderStateDTO> {
	let Resource = ResourceURLOf(Resource)?;

	Folders
		.iter()
		.filter(|Folder| {
			if Folder.URI == Resource {
				return true;
			}

			if Folder.URI.scheme() != Resource.scheme()
				|| Folder.URI.authority() != Resource.authority()
			{
				return false;
			}

			let FolderPath = Folder.URI.path().trim_end_matches('/');

			let ResourcePath = Resource.path();

			let Prefix = format!("{}/", FolderPath);

			ResourcePath == FolderPath
				|| ResourcePath.starts_with(Prefix.as_str())
		})
		.max_by_key(|Folder| Folder.URI.path().len())
		.cloned()
}

/// Returns `<folder>/.vscode/settings.json` for a local folder URI.
pub(super) fn FolderSettingsPath(
	Folder:&WorkSpaceFolderStateDTO,
) -> Option<PathBuf> {
	Folder
		.URI
		.to_file_path()
		.ok()
		.map(|Root| Root.join(".vscode").join("settings.json"))
}

/// Returns the settings paths whose values apply to a read with `Resource`.
fn FolderSettingsPathsForRead(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	Resource:Option<&Value>,
) -> Vec<PathBuf> {
	let Folders =
		Environment.ApplicationState.Workspace.GetWorkSpaceFolders();

	match FolderContainingResource(&Folders, Resource) {
		Some(Folder) => FolderSettingsPath(&Folder).into_iter().collect(),

		None => {
			if Resource.is_some() {
				// A resource outside every open folder has no folder scope.
				Vec::new()
			} else {
				let mut Ordered = Folders;

				Ordered.sort_by_key(|Folder| Folder.Index);

				Ordered.iter().filter_map(FolderSettingsPath).collect()
			}
		},
	}
}

/// Loads and merges the workspaceFolder settings layer that applies to a read
/// with `Resource` (see `FolderSettingsPathsForRead`).
pub(super) async fn LoadFolderLayerForRead(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	Resource:Option<&Value>,
) -> Result<Value, Error_Common::Enum> {
	let mut Layer = Map::new();

	for Path in FolderSettingsPathsForRead(Environment, Resource) {
		let Config =
			ReadAndParseConfigurationFile(Environment, &Some(Path)).await?;

		if let Some(Object) = Config.as_object() {
			MergeSettingsTrees(&mut Layer, Object);
		}
	}

	Ok(Value::Object(Layer))
}

/// Returns the effective configuration for a read with `Resource`: the merged
/// `GlobalConfiguration` base, overlaid with the workspaceFolder layer that
/// applies to `Resource` (see `LoadFolderLayerForRead`), then with the
/// in-memory `Memory` target layer, which wins over every disk scope.
pub(crate) async fn EffectiveConfigurationForRead(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	Resource:Option<&Value>,
) -> Result<Value, Error_Common::Enum> {
	let Base = Environment
		.ApplicationState
		.Configuration
		.GetGlobalConfiguration();

	let mut Effective = match Base {
		Value::Object(Object) => Object,

		_ => Map::new(),
	};

	let FolderLayer = LoadFolderLayerForRead(Environment, Resource).await?;

	if let Some(FolderObject) = FolderLayer.as_object() {
		MergeSettingsTrees(&mut Effective, FolderObject);
	}

	let MemoryLayer = Environment
		.ApplicationState
		.Configuration
		.GetMemoryConfiguration();

	if let Some(MemoryObject) = MemoryLayer.as_object() {
		let NormalizedMemory = NormalizeSettingsTree(MemoryObject);

		MergeSettingsTrees(&mut Effective, &NormalizedMemory);
	}

	Ok(Value::Object(Effective))
}

/// Reads and parses a single JSON configuration file, returning an empty
/// object when the path is absent, unreadable or malformed; successful parses
/// are cached for 250 ms.
pub(super) async fn ReadAndParseConfigurationFile(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	path:&Option<PathBuf>,
) -> Result<Value, Error_Common::Enum> {
	match path {
		Some(p) => {
			// Cache check: return a clone of the parsed value if the same
			// file was read within the TTL window.
			if let Ok(Cache) = SettingsFileCache().lock() {
				if let Some(Entry) = Cache.get(p) {
					if Entry.StoredAt.elapsed()
						< Duration::from_millis(
							SettingsFileCacheTTLMilliseconds,
						) {
						return Ok(Entry.Parsed.clone());
					}
				}
			}

			match Environment
				.ApplicationHandle
				.state::<Arc<ApplicationRunTime>>()
				.inner()
				.clone()
				.Run(ReadFile(p.clone()))
				.await
			{
				Ok(bytes) => {
					let Parsed = serde_json::from_slice::<Value>(&bytes)
						.map(|ParsedValue| {
							match ParsedValue.as_object() {
								Some(Object) => Value::Object(
									NormalizeSettingsTree(Object),
								),

								None => Value::Object(Map::new()),
							}
						})
						.unwrap_or_else(|_| Value::Object(Map::new()));

					if let Ok(mut Cache) = SettingsFileCache().lock() {
						let _ = Cache.insert(
							p.clone(),
							CachedSettingsValue {
								Parsed:Parsed.clone(),
								StoredAt:Instant::now(),
							},
						);
					}

					return Ok(Parsed);
				},

				Err(_) => {
					// Negative-cache the missing/unreadable file for the same
					// TTL: folder overlays run on every read and must not probe
					// disk each time. `ClearSettingsFileCache` after writes and
					// the 250 ms expiry keep newly created files visible.
					if let Ok(mut Cache) = SettingsFileCache().lock() {
						let _ = Cache.insert(
							p.clone(),
							CachedSettingsValue {
								Parsed:Value::Object(Map::new()),
								StoredAt:Instant::now(),
							},
						);
					}
				},
			}
		},

		None => {},
	}

	Ok(Value::Object(Map::new()))
}

/// Loads and merges all configuration files into the effective configuration
/// stored in `ApplicationState`.
///
/// # Errors
///
/// Returns `Err` when configuration loading fails.
pub async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,
) -> Result<(), Error_Common::Enum> {
	dev_log!(
		"config",
		"[ConfigurationProvider] Re-initializing and merging all \
		 configurations..."
	);

	let default_config =
		CollectDefaultConfigurations(&Environment.ApplicationState)?;

	let user_settings_path = Environment
		.ApplicationHandle
		.path()
		.app_config_dir()
		.map(|p| p.join("settings.json"))
		.ok();

	let workspace_settings_path =
		Environment.ApplicationState.Workspace.GetConfigurationPath().clone();

	let user_config =
		ReadAndParseConfigurationFile(Environment, &user_settings_path).await?;

	let workspace_config =
		ReadAndParseConfigurationFile(Environment, &workspace_settings_path)
			.await?;

	// Merge order matches the cascade:
	// Default (base) -> User -> Workspace -> single-folder WorkspaceFolder.
	let mut merged = match default_config.as_object() {
		Some(Object) => NormalizeSettingsTree(Object),

		None => Map::new(),
	};

	if let Some(user_map) = user_config.as_object() {
		MergeSettingsTrees(&mut merged, user_map);
	}

	if let Some(workspace_map) = workspace_config.as_object() {
		MergeSettingsTrees(&mut merged, workspace_map);
	}

	// Per-folder `.vscode/settings.json` layers (workspaceFolder scope). In a
	// single-folder workspace that file is the workspace settings file
	// (vanilla semantics), so it merges into the global base here. In a
	// multi-root workspace folder settings are resource-scoped and are applied
	// per read by `LoadFolderLayerForRead`, never globally.
	let mut Folders =
		Environment.ApplicationState.Workspace.GetWorkSpaceFolders();

	Folders.sort_by_key(|Folder| Folder.Index);

	if Folders.len() == 1 {
		if let Some(Folder) = Folders.first() {
			let SettingsPath = FolderSettingsPath(Folder);

			let FolderConfig =
				ReadAndParseConfigurationFile(Environment, &SettingsPath)
					.await?;

			if let Some(FolderMap) = FolderConfig.as_object() {
				MergeSettingsTrees(&mut merged, FolderMap);
			}
		}
	}

	// The in-memory `Memory` target layer sits on top of every disk scope so
	// a memory override survives a later disk write that triggers this
	// re-merge. It is stored separately from the merged tree and re-applied on
	// every `Fn` and read.
	let MemoryConfig = Environment
		.ApplicationState
		.Configuration
		.GetMemoryConfiguration();

	if let Some(MemoryMap) = MemoryConfig.as_object() {
		let NormalizedMemory = NormalizeSettingsTree(MemoryMap);

		MergeSettingsTrees(&mut merged, &NormalizedMemory);
	}

	let configuration_size = merged.len();

	let final_config =
		MergedConfigurationStateDTO::Create(Value::Object(merged));

	*Environment.ApplicationState.Configuration.GlobalConfiguration.lock() =
		final_config.Data;

	dev_log!(
		"config",
		"[ConfigurationProvider] Configuration merged successfully with {} \
		 top-level keys.",
		configuration_size
	);

	Ok(())
}

/// Collects default configurations from all installed extensions.
///
/// Reads each extension's `contributes.configuration` entry and pulls the
/// `default` value out of every property declaration. Stock VS Code extensions
/// (vscode.git, vscode.npm, gitlens, etc.) declare their settings via the
/// `properties` map shape:
///
/// ```jsonc
/// "contributes": {
///   "configuration": {
///     "title": "Git",
///     "properties": {
///       "git.enabled":                 { "type": "boolean", "default": true,  "description": "..." },
///       "git.path":                    { "type": ["string","array"], "default": null, "description": "..." },
///       "git.autoRepositoryDetection": { "type": ["boolean","string"], "default": true, "description": "..." }
///     }
///   }
/// }
/// ```
///
/// `contributes.configuration` accepts both a single object and an array of
/// objects (older multi-section schema), so both shapes are walked and
/// `properties` is read from each block. Dotted keys (`git.enabled`) are split
/// into a nested map shape so callers using `InspectConfigurationValue`'s
/// `path.split('.').try_fold(...)` land on the right node.
pub(super) fn CollectDefaultConfigurations(
	application_state:&crate::ApplicationState::State::ApplicationState::ApplicationState,
) -> Result<Value, Error_Common::Enum> {
	let mut default_config = Map::new();

	let Extensions:std::collections::HashMap<String, crate::ApplicationState::DTO::ExtensionDescriptionStateDTO::ExtensionDescriptionStateDTO> = application_state
		.Extension
		.ScannedExtensions
		.ScannedExtensions
		.range_cloned::<String, _>(..)
		.collect();

	for Extension in Extensions.values() {
		let contributes = M!(Let_Some(&Extension.Contributes, contributes, {
			continue;
		}));

		let configuration = M!(Let_Some(
			M!(contributes |> Key("configuration")),
			configuration,
			{
				continue;
			}
		));

		// Walk EITHER an array of {properties} blocks OR a single one.
		let blocks:Vec<&Value> = match M!(configuration |> Arrayed) {
			Some(array) => array.iter().collect(),

			None => {
				vec![configuration]
			},
		};

		for block in blocks {
			let properties = M!(Let_Some(
				M!(block |> Key("properties") |> Objected),
				properties,
				{
					continue;
				}
			));

			for (DottedKey, Schema) in properties {
				InsertDottedDefault(
					&mut default_config,
					DottedKey,
					M!(Let_Some(M!(Schema |> Key("default")), default, {
						continue;
					}))
					.clone(),
				);
			}
		}
	}

	Ok(Value::Object(default_config))
}

/// Insert a value into `target` at the dotted path `git.enabled`,
/// creating intermediate object nodes as needed. Mirrors
/// `InspectConfigurationValue`'s `try_fold` traversal so a lookup
/// for `git.enabled` finds `target["git"]["enabled"]`.
fn InsertDottedDefault(
	Target:&mut Map<String, Value>,

	dotted:&str,

	value:Value,
) {
	let parts:Vec<&str> = dotted.split('.').collect();

	if parts.is_empty() {
		return;
	}

	if parts.len() == 1 {
		Target.insert(parts[0].to_string(), value);

		return;
	}

	let head = parts[0];

	let entry = Target
		.entry(head.to_string())
		.or_insert_with(|| Value::Object(Map::new()));

	if !entry.is_object() {
		// Conflicting prior insert (e.g. another extension declared
		// `git` as a non-object). Replace with a fresh map so we don't
		// silently drop the deeper key. Last-writer-wins matches the
		// merge precedence in `Loading::Fn`.
		*entry = Value::Object(Map::new());
	}

	match entry.as_object_mut() {
		Some(child) => {
			// Walk the rest of the dotted path recursively. Re-build a
			// `Map<String, Value>` and insert from there, then move it
			// back. (Borrow-checker-friendly variant of in-place
			// recursion.)
			let mut sub = std::mem::take(child);

			InsertDottedDefault(&mut sub, &parts[1..].join("."), value);

			*child = sub;
		},

		None => {},
	}
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn Settings_File_Cache_Accepts_Heap_Keys() {
		ClearSettingsFileCache();

		let Key = PathBuf::from("/tmp/land-settings-cache-test.json");

		{
			let mut Cache = SettingsFileCache().lock().expect("cache lock");

			let _ = Cache.insert(
				Key.clone(),
				CachedSettingsValue {
					Parsed:Value::String("value".to_string()),
					StoredAt:Instant::now(),
				},
			);

			assert_eq!(
				Cache.get(&Key).map(|Entry| Entry.Parsed.clone()),
				Some(Value::String("value".to_string()))
			);
		}

		ClearSettingsFileCache();

		assert!(
			SettingsFileCache().lock().expect("cache lock").is_empty(),
			"ClearSettingsFileCache must empty the heap-keyed map"
		);
	}

	#[test]
	fn Normalize_Splits_Dotted_Keys_Into_Nested_Tree() {
		let Raw = serde_json::json!({
			"editor": { "wordWrap": "on" },
			"editor.fontSize": 14,
			"editor.tabSize": 4,
			"files.exclude": { "**/*.js": true },
			"[rust]": { "editor.fontSize": 16 },
		});

		let Tree = NormalizeSettingsTree(Raw.as_object().expect("object"));

		assert_eq!(
			Tree.get("editor").and_then(|Entry| Entry.get("fontSize")),
			Some(&Value::from(14))
		);

		assert_eq!(
			Tree.get("editor").and_then(|Entry| Entry.get("tabSize")),
			Some(&Value::from(4))
		);

		assert_eq!(
			Tree.get("editor").and_then(|Entry| Entry.get("wordWrap")),
			Some(&Value::from("on")),
			"nested input and flat dotted input merge into one node"
		);

		assert!(
			Tree.get("editor.fontSize").is_none(),
			"flat dotted key must not survive normalization"
		);

		assert_eq!(
			Tree.get("files")
				.and_then(|Entry| Entry.get("exclude"))
				.and_then(|Entry| Entry.get("**/*.js")),
			Some(&Value::from(true)),
			"map-valued setting keys stay literal"
		);

		assert_eq!(
			Tree.get("[rust]")
				.and_then(|Entry| Entry.get("editor"))
				.and_then(|Entry| Entry.get("fontSize")),
			Some(&Value::from(16)),
			"dotted keys inside [<language>] blocks normalize too"
		);
	}

	#[test]
	fn Merge_Merges_Nested_Objects_And_Overrides_Scalars() {
		let mut Base = NormalizeSettingsTree(
			serde_json::json!({
				"editor.fontSize": 12,
				"editor.tabSize": 4,
				"workbench.colorTheme": "Light",
			})
			.as_object()
			.expect("object"),
		);

		let Overlay = NormalizeSettingsTree(
			serde_json::json!({
				"editor.fontSize": 16,
				"editor.wordWrap": "on",
				"workbench": { "colorTheme": "Dark" },
			})
			.as_object()
			.expect("object"),
		);

		MergeSettingsTrees(&mut Base, &Overlay);

		assert_eq!(
			Base.get("editor").and_then(|Entry| Entry.get("fontSize")),
			Some(&Value::from(16))
		);

		assert_eq!(
			Base.get("editor").and_then(|Entry| Entry.get("tabSize")),
			Some(&Value::from(4))
		);

		assert_eq!(
			Base.get("editor").and_then(|Entry| Entry.get("wordWrap")),
			Some(&Value::from("on"))
		);

		assert_eq!(
			Base.get("workbench")
				.and_then(|Entry| Entry.get("colorTheme")),
			Some(&Value::from("Dark"))
		);
	}

	#[test]
	fn Set_And_Remove_Dotted_Value_Round_Trip() {
		let mut Tree = Map::new();

		SetDottedValue(&mut Tree, "workbench.colorTheme", Value::from("Dark+"));

		assert_eq!(
			Tree.get("workbench")
				.and_then(|Entry| Entry.get("colorTheme")),
			Some(&Value::from("Dark+"))
		);

		SetDottedValue(&mut Tree, "editor.fontSize", Value::from(15));

		assert_eq!(
			Tree.get("editor").and_then(|Entry| Entry.get("fontSize")),
			Some(&Value::from(15))
		);

		assert!(RemoveDottedValue(&mut Tree, "workbench.colorTheme"));

		assert!(
			Tree.get("workbench").is_none(),
			"empty intermediate objects are pruned"
		);

		assert!(!RemoveDottedValue(&mut Tree, "workbench.colorTheme"));

		assert_eq!(
			Tree.get("editor").and_then(|Entry| Entry.get("fontSize")),
			Some(&Value::from(15))
		);
	}

	#[test]
	fn Folder_Selection_Prefers_Most_Specific_Containing_Folder() {
		let Root = WorkSpaceFolderStateDTO::New(
			url::Url::parse("file:///work").unwrap(),
			"work".to_string(),
			0,
		)
		.unwrap();

		let Nested = WorkSpaceFolderStateDTO::New(
			url::Url::parse("file:///work/pkg").unwrap(),
			"pkg".to_string(),
			1,
		)
		.unwrap();

		let Folders = vec![Root, Nested];

		let Selected = FolderContainingResource(
			&Folders,
			Some(&serde_json::json!({
				"scheme": "file",
				"authority": "",
				"path": "/work/pkg/src/main.rs",
			})),
		)
		.expect("matching folder");

		assert_eq!(Selected.Index, 1);

		assert!(
			FolderContainingResource(
				&Folders,
				Some(&serde_json::json!({
					"scheme": "file",
					"authority": "",
					"path": "/elsewhere/main.rs",
				})),
			)
			.is_none(),
			"resource outside every folder has no folder scope"
		);

		assert!(FolderContainingResource(&Folders, None).is_none());
	}

	#[test]
	fn Language_Block_Keys_Split_Multi_Identifiers() {
		assert!(IsLanguageOverrideKey("[rust]"));
		assert!(IsLanguageOverrideKey("[typescript][javascript]"));
		assert!(!IsLanguageOverrideKey("editor.fontSize"));

		assert_eq!(LanguageIdentifiersOfKey("[rust]"), vec!["rust"]);

		assert_eq!(
			LanguageIdentifiersOfKey("[typescript][javascript]"),
			vec!["typescript", "javascript"]
		);

		assert!(LanguageIdentifiersOfKey("editor.fontSize").is_empty());
	}

	#[test]
	fn Language_Values_Resolve_Multi_Identifier_Blocks() {
		let Layer = serde_json::json!({
			"[rust]": { "editor": { "fontSize": 14 } },
			"[typescript][javascript]": {
				"editor": { "fontSize": 16, "tabSize": 2 }
			},
			"[javascript]": { "editor": { "fontSize": 20 } },
		});

		assert_eq!(
			LanguageValueFor(&Layer, "rust", "editor.fontSize"),
			Some(Value::from(14))
		);

		assert_eq!(
			LanguageValueFor(&Layer, "typescript", "editor.fontSize"),
			Some(Value::from(16))
		);

		assert_eq!(
			LanguageValueFor(&Layer, "javascript", "editor.tabSize"),
			Some(Value::from(2))
		);

		assert_eq!(
			LanguageValueFor(&Layer, "javascript", "editor.fontSize"),
			Some(Value::from(20)),
			"the single [javascript] block wins over [typescript][javascript]"
		);

		assert!(
			LanguageValueFor(&Layer, "python", "editor.fontSize").is_none()
		);

		let mut Identifiers =
			LanguageIdentifiersFor(&Layer, "editor.fontSize");

		Identifiers.sort();

		assert_eq!(Identifiers, vec!["javascript", "rust", "typescript"]);

		assert!(
			LanguageIdentifiersFor(&Layer, "editor.wordWrap").is_empty()
		);

		let Merged = LanguageLayerFor(&Layer, "javascript");

		assert_eq!(
			Merged
				.get("editor")
				.and_then(|Entry| Entry.get("fontSize")),
			Some(&Value::from(20))
		);

		let Normalized =
			NormalizeSettingsTree(Layer.as_object().expect("object"));

		assert!(HasLanguageOverride(
			&Normalized,
			"javascript",
			"editor.tabSize"
		));

		assert!(!HasLanguageOverride(&Normalized, "javascript", "editor.wordWrap"));

		assert!(!HasLanguageOverride(&Normalized, "python", "editor.tabSize"));
	}

	#[test]
	fn Apply_Settings_Write_Base_And_Language_Round_Trip() {
		let mut Root = Map::new();

		ApplySettingsWrite(
			&mut Root,
			"editor.fontSize",
			Value::from(15),
			None,
		);

		assert_eq!(
			Root.get("editor").and_then(|Entry| Entry.get("fontSize")),
			Some(&Value::from(15))
		);

		ApplySettingsWrite(
			&mut Root,
			"editor.fontSize",
			Value::from(18),
			Some("rust"),
		);

		assert_eq!(
			Root.get("[rust]")
				.and_then(|Entry| Entry.get("editor"))
				.and_then(|Entry| Entry.get("fontSize")),
			Some(&Value::from(18))
		);

		// Removing the last language value prunes the empty language block.
		ApplySettingsWrite(
			&mut Root,
			"editor.fontSize",
			Value::Null,
			Some("rust"),
		);

		assert!(Root.get("[rust]").is_none());

		// The base value is untouched by the language removal.
		assert_eq!(
			Root.get("editor").and_then(|Entry| Entry.get("fontSize")),
			Some(&Value::from(15))
		);

		ApplySettingsWrite(
			&mut Root,
			"editor.fontSize",
			Value::Null,
			None,
		);

		assert!(Root.get("editor").is_none());
	}
}
