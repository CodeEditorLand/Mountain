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
				"authority": "",
				"path": "/work/pkg/src/main.rs",
				"scheme": "file",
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

		assert!(
			LanguageValueFor(&Layer, "python", "editor.fontSize").is_none()
		);

		let mut Identifiers = LanguageIdentifiersFor(&Layer, "editor.fontSize");

		Identifiers.sort();

		assert_eq!(Identifiers, vec!["javascript", "rust", "typescript"]);

		assert!(LanguageIdentifiersFor(&Layer, "editor.wordWrap").is_empty());

		let Merged = LanguageLayerFor(&Layer, "javascript");

		assert_eq!(
			Merged.get("editor").and_then(|Entry| Entry.get("fontSize")),
			Some(&Value::from(20))
		);

		let Normalized =
			NormalizeSettingsTree(Layer.as_object().expect("object"));

		assert!(HasLanguageOverride(
			&Normalized,
			"javascript",
			"editor.tabSize"
		));

		assert!(!HasLanguageOverride(
			&Normalized,
			"javascript",
			"editor.wordWrap"
		));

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

		ApplySettingsWrite(&mut Root, "editor.fontSize", Value::Null, None);

		assert!(Root.get("editor").is_none());
	}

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
	ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Struct as MergedConfigurationStateDTO,
	ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Struct as WorkSpaceFolderStateDTO,
	Environment::Utility,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};

use super::State::CachedSettingsValue::Struct as CachedSettingsValue;
use super::State::SettingsFileCache::Fn as SettingsFileCache;
use super::State::ClearSettingsFileCache::Fn as ClearSettingsFileCache;
use super::Language::IsLanguageOverrideKey::Fn as IsLanguageOverrideKey;
use super::Language::LanguageIdentifiersOfKey::Fn as LanguageIdentifiersOfKey;
use super::Language::LanguageValueFor::Fn as LanguageValueFor;
use super::Language::LanguageLayerFor::Fn as LanguageLayerFor;
use super::Language::LanguageIdentifiersFor::Fn as LanguageIdentifiersFor;
use super::Language::HasLanguageOverride::Fn as HasLanguageOverride;
use super::Merge::ApplySettingsWrite::Fn as ApplySettingsWrite;
use super::Merge::NormalizeSettingsTree::Fn as NormalizeSettingsTree;
use super::Merge::MergeSettingsTrees::Fn as MergeSettingsTrees;
use super::Merge::SetDottedValue::Fn as SetDottedValue;
use super::Merge::RemoveDottedValue::Fn as RemoveDottedValue;
use super::Paths::FolderContainingResource::Fn as FolderContainingResource;

	use super::*;
