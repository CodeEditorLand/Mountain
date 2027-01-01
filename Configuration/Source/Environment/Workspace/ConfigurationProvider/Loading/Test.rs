//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Test: tests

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
				StoredAt:Hosted::Time::Now_Millis::Fn(),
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
		"[rust]": { "editor.fontSize": 16 },
		"editor": { "wordWrap": "on" },
		"editor.fontSize": 14,
		"editor.tabSize": 4,
		"files.exclude": { "**/*.js": true },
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
fn Normalize_Settings_Tree_Is_Idempotent() {

	let Raw = serde_json::json!({
		"[rust]": {
			"editor.fontSize": 16,
			"files.exclude": { "**/*.js": true },
		},
		"editor": { "fontSize": 14 },
		"editor.tabSize": 4,
		"files.exclude": { "**/*.rs": false },
		"workbench.colorTheme": "Dark",
	});

	let Once = NormalizeSettingsTree(Raw.as_object().expect("object"));

	let Twice = NormalizeSettingsTree(&Once);

	assert_eq!(
		Once, Twice,

		"cached normalized layers must survive ModelOf normalization unchanged"
	);

	assert_eq!(
		Once.get("editor").and_then(|Entry| Entry.get("fontSize")),

		Some(&Value::from(14))
	);

	assert_eq!(
		Once.get("editor").and_then(|Entry| Entry.get("tabSize")),

		Some(&Value::from(4))
	);

	assert!(
		Once.get("editor.fontSize").is_none(),

		"dotted top-level key must not survive normalization"
	);

	assert_eq!(
		Once.get("files")
			.and_then(|Entry| Entry.get("exclude"))
			.and_then(|Entry| Entry.get("**/*.rs")),

		Some(&Value::from(false)),

		"map-valued settings stay literal"
	);

	assert_eq!(
		Once.get("[rust]")
			.and_then(|Entry| Entry.get("editor"))
			.and_then(|Entry| Entry.get("fontSize")),

		Some(&Value::from(16)),

		"dotted keys inside [<language>] blocks normalize once"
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

	MergeSettingsTrees(
		&mut Base,

		&NormalizeSettingsTree(
			serde_json::json!({
				"editor.fontSize": 16,
				"editor.wordWrap": "on",
				"workbench": { "colorTheme": "Dark" },
			})
			.as_object()
			.expect("object"),
		),
	);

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
		Base.get("workbench").and_then(|Entry| Entry.get("colorTheme")),

		Some(&Value::from("Dark"))
	);
}

#[test]
fn Set_And_Remove_Dotted_Value_Round_Trip() {

	let mut Tree = Map::new();

	SetDottedValue(&mut Tree, "workbench.colorTheme", Value::from("Dark+"));

	assert_eq!(
		Tree.get("workbench").and_then(|Entry| Entry.get("colorTheme")),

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

	let Folders = vec![
		WorkSpaceFolderStateDTO::New(
			url::Url::parse("file:///work").unwrap(),

			"work".to_string(),

			0,
		)
		.unwrap(),

		WorkSpaceFolderStateDTO::New(
			url::Url::parse("file:///work/pkg").unwrap(),

			"pkg".to_string(),

			1,
		)
		.unwrap(),
	];

	assert_eq!(
		FolderContainingResource(
			&Folders,

			Some(&serde_json::json!({
				"authority": "",
				"path": "/work/pkg/src/main.rs",
				"scheme": "file",
			})),
		)
		.expect("matching folder")
		.Index,

		1
	);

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
		"[javascript]": { "editor": { "fontSize": 20 } },
		"[rust]": { "editor": { "fontSize": 14 } },
		"[typescript][javascript]": {
			"editor": { "fontSize": 16, "tabSize": 2 }
		},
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

	assert!(LanguageValueFor(&Layer, "python", "editor.fontSize").is_none());

	let mut Identifiers = LanguageIdentifiersFor(&Layer, "editor.fontSize");

	Identifiers.sort();

	assert_eq!(Identifiers, vec!["javascript", "rust", "typescript"]);

	assert!(LanguageIdentifiersFor(&Layer, "editor.wordWrap").is_empty());

	assert_eq!(
		LanguageLayerFor(&Layer, "javascript")
			.get("editor")
			.and_then(|Entry| Entry.get("fontSize")),

		Some(&Value::from(20))
	);

	let Normalized = NormalizeSettingsTree(Layer.as_object().expect("object"));

	assert!(HasLanguageOverride(&Normalized, "javascript", "editor.tabSize"));

	assert!(!HasLanguageOverride(&Normalized, "javascript", "editor.wordWrap"));

	assert!(!HasLanguageOverride(&Normalized, "python", "editor.tabSize"));
}

#[test]
fn Apply_Settings_Write_Base_And_Language_Round_Trip() {

	let mut Root = Map::new();

	ApplySettingsWrite(&mut Root, "editor.fontSize", Value::from(15), None);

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
	ApplySettingsWrite(&mut Root, "editor.fontSize", Value::Null, Some("rust"));

	assert!(Root.get("[rust]").is_none());

	// The base value is untouched by the language removal.
	assert_eq!(
		Root.get("editor").and_then(|Entry| Entry.get("fontSize")),

		Some(&Value::from(15))
	);

	ApplySettingsWrite(&mut Root, "editor.fontSize", Value::Null, None);

	assert!(Root.get("editor").is_none());
}

#[test]
fn Generated_Model_Projects_CSS_Lint_And_Language_Defaults() {

	let Defaults = CollectDefaultConfigurations().expect("generated defaults");

	let Lookup = |Path:&str| -> Option<Value> {
		Path.split('.')
			.try_fold(&Defaults, |Node, Segment| Node.get(Segment))
			.cloned()
	};

	assert_eq!(Lookup("css.lint.hexColorLength"), Some(Value::from("error")));

	assert_eq!(Lookup("css.lint.emptyRules"), Some(Value::from("warning")));

	assert_eq!(
		Lookup("css.lint.unknownProperties"),

		Some(Value::from("warning"))
	);

	assert_eq!(
		Lookup("css.lint.compatibleVendorPrefixes"),

		Some(Value::from("ignore"))
	);

	assert_eq!(Lookup("css.lint.vendorPrefix"), Some(Value::from("warning")));

	assert_eq!(Lookup("css.lint.validProperties"), Some(serde_json::json!([])));

	for Identifier in ["css", "scss", "less"] {
		assert_eq!(
			Lookup(&format!("[{Identifier}].editor.suggest.insertMode")),

			Some(Value::from("replace")),

			"generated configurationDefaults [{Identifier}] must seed the \
			 language block"
		);
	}

	assert_eq!(
		Lookup("workbench.editorAssociations"),

		Some(serde_json::json!({
			"*.copilotmd": "vscode.markdown.preview.editor",
		})),

		"non-language configurationDefaults rows seed the setting default"
	);
}

#[test]
fn Default_Tree_Projects_Every_Generated_Model_Default() {

	let Defaults = CollectDefaultConfigurations().expect("generated defaults");

	let Lookup = |Path:&str| -> Option<Value> {
		Path.split('.')
			.try_fold(&Defaults, |Node, Segment| Node.get(Segment))
			.cloned()
	};

	let mut Property_Default_Count = 0usize;

	for Property in crate::Generated_ConfigurationModel::PROPERTIES {
		let Some(Default_Text) = Property.Default else {
			continue;
		};

		let Expected:Value =
			serde_json::from_str(Default_Text).expect("generated default JSON");

		assert_eq!(
			Lookup(Property.Key),

			Some(Expected),

			"generated default for {} must reach the default tree",

			Property.Key
		);

		Property_Default_Count += 1;
	}

	assert!(
		Property_Default_Count >= 700,

		"expected the manifest defaults from the generated model, got \
		 {Property_Default_Count}"
	);

	let mut Default_Row_Count = 0usize;

	for Row in crate::Generated_ConfigurationModel::DEFAULTS {
		let Row_Value:Value = serde_json::from_str(Row.Value)
			.expect("generated configurationDefaults JSON");

		if !IsLanguageOverrideKey(Row.Key) {
			assert_eq!(
				Lookup(Row.Key),

				Some(Row_Value),

				"generated configurationDefaults {} from {} must seed the \
				 setting default",
				Row.Key,

				Row.Extension
			);

			Default_Row_Count += 1;

			continue;
		}

		let Row_Object =
			Row_Value.as_object().expect("configurationDefaults object");

		for (Key, Entry) in Row_Object {
			assert_eq!(
				Lookup(&format!("{}.{}", Row.Key, Key)),

				Some(Entry.clone()),

				"generated configurationDefaults {}/{} must seed the tree",

				Row.Key,

				Row.Extension
			);
		}

		Default_Row_Count += 1;
	}

	assert_eq!(
		Default_Row_Count,

		crate::Generated_ConfigurationModel::DEFAULT_COUNT
	);

	assert_eq!(
		crate::Generated_ConfigurationModel::PROPERTIES.len(),

		crate::Generated_ConfigurationModel::PROPERTY_COUNT
	);
}

#[test]
fn Extensions_Settings_Keys_Come_From_Generated_Model() {

	for Key in [
		"extensions.autoUpdate",

		"extensions.autoUpdateDelay",

		"extensions.autoCheckUpdates",

		"extensions.ignoreRecommendations",
	] {
		assert!(
			crate::Generated_ConfigurationModel::PROPERTIES
				.iter()
				.any(|Property| Property.Key == Key),

			"generated model must own extension setting {Key}"
		);
	}

	let Extension_Count = crate::Generated_ConfigurationModel::PROPERTIES
		.iter()
		.filter(|Property| Property.Key.starts_with("extensions."))
		.count();

	assert!(
		Extension_Count >= 17,

		"generated model must carry every extensions.* setting; found \
		 {Extension_Count}"
	);
}

#[test]
fn Default_Collection_Reads_Generated_Model_Not_Extension_Manifests() {

	let Walker = include_str!("../Runtime/Defaults.rs");

	assert!(Walker.contains("Generated_ConfigurationModel::PROPERTIES"));

	assert!(Walker.contains("Generated_ConfigurationModel::DEFAULTS"));

	assert!(!Walker.contains("ScannedExtensions"));

	assert!(!Walker.contains("contributes"));

	let Merge = include_str!("Load/Fn.rs");

	assert!(Merge.contains("Runtime::Defaults::Fn"));

	assert!(
		!Merge.contains("ScannedExtensions"),

		"the startup configuration merge must not read scanned extensions"
	);

	assert!(!Merge.contains("contributes"));

	assert!(
		!include_str!("../../../../ExtensionManagement/Scanner.rs")
			.contains("pub mod Configuration")
	);
}

use std::{path::PathBuf, sync::{Arc, Mutex, OnceLock}, time::{Duration, Instant}};

use Common::{
	Effect::RunTime::EffectRunTime as _,
	Error::Common as Error_Common,
	FileSystem::ReadFile::Fn as ReadFile,
};

use serde_json::{Map, Value};

use tauri::Manager;

use crate::{
	ApplicationState::DTO::Workspace::{
		MergedConfigurationStateDTO::WorkspaceMergedConfigurationStateDTO as MergedConfigurationStateDTO,
		WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
	},
	Environment::{
		ConfigurationProvider::Runtime::{
			Defaults::Fn as CollectDefaultConfigurations,
			Update::{Apply as ApplySettingsWrite, HasLanguageOverride},
		},
		Utility,
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};

use super::{
	Language::{
		IsLanguageOverrideKey::Fn as IsLanguageOverrideKey,
		LanguageIdentifiersFor::Fn as LanguageIdentifiersFor,
		LanguageIdentifiersOfKey::Fn as LanguageIdentifiersOfKey,
		LanguageLayerFor::Fn as LanguageLayerFor,
		LanguageValueFor::Fn as LanguageValueFor,
	},
	Merge::{
		MergeSettingsTrees::Fn as MergeSettingsTrees,
		NormalizeSettingsTree::Fn as NormalizeSettingsTree,
		RemoveDottedValue::Fn as RemoveDottedValue,
		SetDottedValue::Fn as SetDottedValue,
	},
	Paths::FolderContainingResource::Fn as FolderContainingResource,
	State::{
		CachedSettingsValue::StateCachedSettingsValue as CachedSettingsValue,
		ClearSettingsFileCache::Fn as ClearSettingsFileCache,
		SettingsFileCache::Fn as SettingsFileCache,
	},
	*,
};
