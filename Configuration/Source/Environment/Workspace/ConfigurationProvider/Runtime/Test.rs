//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Runtime::Test: tests

#[test]
fn Generated_Model_Is_Sorted_And_Findable() {

	assert!(super::Property::IsSorted());

	assert_eq!(PROPERTIES.len(), PROPERTY_COUNT);

	assert_eq!(DEFAULTS.len(), DEFAULT_COUNT);

	for Row in PROPERTIES {
		assert_eq!(
			super::Property::Find(Row.Key).map(|Found| Found.Key),

			Some(Row.Key),

			"generated property {} must be findable",

			Row.Key
		);
	}

	assert!(super::Property::Find("not.a.generated.key").is_none());
}

#[test]
fn Generated_Defaults_Resolve_And_Validate() {

	let Defaults = super::Defaults::Fn().expect("generated defaults");

	assert_eq!(
		super::Lookup::Dotted(&Defaults, "css.lint.hexColorLength"),

		Some(&json!("error"))
	);

	assert_eq!(
		super::Lookup::Dotted(&Defaults, "[css].editor.suggest.insertMode"),

		Some(&json!("replace"))
	);

	assert_eq!(
		super::Defaults::ResolveProperty("css.lint.hexColorLength")
			.expect("generated property default"),

		Some(json!("error"))
	);

	assert_eq!(
		super::Defaults::ResolveProperty("not.generated")
			.expect("unknown property default"),

		None
	);

	super::Validate::Model().expect("generated model validates");
}

#[test]
fn Validate_Accepts_Null_And_Unknown_Keys_And_Rejects_Type_And_Enum() {

	assert!(
		super::Validate::Value("css.lint.hexColorLength", &json!("error"))
			.is_ok()
	);

	assert!(matches!(
		super::Validate::Value("css.lint.hexColorLength", &json!("nope")),

		Err(super::Validate::Issue::Enum { .. })
	));

	assert!(matches!(
		super::Validate::Value("css.validate", &json!("yes")),

		Err(super::Validate::Issue::Type { .. })
	));

	assert!(super::Validate::Value("css.validate", &Value::Null).is_ok());

	assert!(
		super::Validate::Value("extension.custom", &json!({ "any": true }))
			.is_ok()
	);
}

#[test]
fn Scope_Precedence_Is_Default_Through_Memory() {

	assert_eq!(
		super::Scope::Precedence,

		&[
			super::Scope::Scope::Default,

			super::Scope::Scope::User,

			super::Scope::Scope::Workspace,

			super::Scope::Scope::WorkspaceFolder,

			super::Scope::Scope::Memory,
		][..]
	);

	assert_eq!(super::Scope::Scope::Default.Label(), "default");

	assert_eq!(
		super::Scope::Scope::OfTarget(Target::Enum::UserLocal),

		Some(super::Scope::Scope::User)
	);

	assert_eq!(
		super::Scope::Scope::OfTarget(Target::Enum::WorkspaceFolder),

		Some(super::Scope::Scope::WorkspaceFolder)
	);

	assert_eq!(super::Scope::Scope::OfTarget(Target::Enum::Policy), None);
}

#[test]
fn Layers_Merge_Applies_Override_Precedence() {

	let Layers = super::Layers::Layers {
		Default:json!({
			"editor.fontSize": 12,
			"editor.tabSize": 2,
		}),

		User:json!({ "editor.fontSize": 14 }),

		Workspace:json!({ "editor.fontSize": 16 }),

		WorkspaceFolder:json!({ "editor.wordWrap": "on" }),

		Memory:json!({ "editor.fontSize": 18 }),
	};

	let Merged = Layers.Merge();

	assert_eq!(Merged["editor"]["fontSize"], json!(18));

	assert_eq!(Merged["editor"]["tabSize"], json!(2));

	assert_eq!(Merged["editor"]["wordWrap"], json!("on"));

	let Overlaid = super::Layers::Layers::Overlay(
		&json!({ "editor": { "fontSize": 12 } }),

		&json!({ "editor": { "fontSize": 16 } }),

		&json!({ "editor": { "fontSize": 18 } }),
	);

	assert_eq!(Overlaid["editor"]["fontSize"], json!(18));
}

#[test]
fn Get_Resolves_Section_And_Language_Overlay() {

	let Root = json!({
		"[rust]": { "editor": { "fontSize": 16 } },
		"[rust][typescript]": { "editor": { "wordWrap": "on" } },
		"editor": { "fontSize": 12, "tabSize": 4 },
	});

	assert_eq!(super::Get::Fn(&Root, Some("editor.fontSize"), None), json!(12));

	assert_eq!(
		super::Get::Fn(&Root, Some("editor.fontSize"), Some("rust")),

		json!(16)
	);

	assert_eq!(
		super::Get::Fn(&Root, Some("editor.wordWrap"), Some("rust")),

		json!("on")
	);

	assert_eq!(
		super::Get::Fn(&Root, Some("editor.missing"), None),

		Value::Null
	);

	let Whole = super::Get::Fn(&Root, None, Some("rust"));

	assert_eq!(Whole["editor"]["fontSize"], json!(16));

	assert_eq!(Whole["editor"]["tabSize"], json!(4));
}

#[test]
fn Inspect_Resolves_Scopes_And_Effective_Precedence() {

	let Layers = super::Layers::Layers {
		Default:json!({
			"[rust]": { "editor.tabSize": 3 },
			"editor.tabSize": 2,
		}),

		User:json!({
			"[rust]": { "editor.tabSize": 5 },
			"editor.tabSize": 4,
		}),

		Workspace:json!({ "editor.tabSize": 6 }),

		WorkspaceFolder:json!({
			"[typescript]": { "editor.tabSize": 9 },
			"editor.tabSize": 8,
		}),

		Memory:json!({
			"[rust]": { "editor.tabSize": 11 },
			"editor.tabSize": 10,
		}),
	};

	let Result = super::Inspect::Fn(&Layers, "editor.tabSize", Some("rust"))
		.expect("inspected key");

	assert_eq!(Result.DefaultValue, Some(json!(2)));

	assert_eq!(Result.UserValue, Some(json!(4)));

	assert_eq!(Result.WorkSpaceValue, Some(json!(6)));

	assert_eq!(Result.WorkSpaceFolderValue, Some(json!(8)));

	assert_eq!(Result.MemoryValue, Some(json!(10)));

	assert_eq!(Result.DefaultLanguageValue, Some(json!(3)));

	assert_eq!(Result.UserLanguageValue, Some(json!(5)));

	assert_eq!(Result.MemoryLanguageValue, Some(json!(11)));

	assert_eq!(Result.EffectiveValue, Some(json!(11)));

	assert_eq!(
		Result.LanguageIdentifiers,

		Some(vec!["rust".to_string(), "typescript".to_string()])
	);

	let Base = super::Inspect::Fn(&Layers, "editor.tabSize", None)
		.expect("inspected base key");

	assert_eq!(Base.EffectiveValue, Some(json!(10)));

	assert!(super::Inspect::Fn(&Layers, "editor.missing", None).is_none());
}

#[test]
fn Update_Applies_Base_And_Language_Writes_And_Removals() {

	let mut Root = Map::new();

	super::Update::Apply(&mut Root, "editor.fontSize", json!(14), None);

	super::Update::Apply(&mut Root, "editor.fontSize", json!(16), None);

	assert_eq!(
		Root.get("editor").and_then(|Each| Each.get("fontSize")),

		Some(&json!(16))
	);

	super::Update::Apply(&mut Root, "editor.fontSize", json!(18), Some("rust"));

	assert_eq!(
		Root.get("[rust]")
			.and_then(|Each| Each.get("editor"))
			.and_then(|Each| Each.get("fontSize")),

		Some(&json!(18))
	);

	super::Update::Apply(
		&mut Root,

		"editor.fontSize",

		Value::Null,

		Some("rust"),
	);

	assert!(Root.get("[rust]").is_none());

	super::Update::Apply(&mut Root, "editor.fontSize", Value::Null, None);

	assert!(Root.get("editor").is_none());

	assert_eq!(
		super::Update::SelectLanguage(Some(false), Some("rust"), true),

		None
	);

	assert_eq!(
		super::Update::SelectLanguage(Some(true), Some("rust"), false),

		Some("rust".to_string())
	);

	assert_eq!(
		super::Update::SelectLanguage(None, Some("rust"), true),

		Some("rust".to_string())
	);

	assert_eq!(super::Update::SelectLanguage(None, Some("rust"), false), None);

	let Existing = json!({ "[rust]": { "editor.fontSize": 16 } });

	let Existing = Existing.as_object().expect("object");

	assert!(super::Update::HasLanguageOverride(
		Existing,

		"rust",

		"editor.fontSize"
	));

	assert!(!super::Update::HasLanguageOverride(
		Existing,

		"rust",

		"editor.tabSize"
	));

	assert!(!super::Update::HasLanguageOverride(
		Existing,

		"go",

		"editor.fontSize"
	));
}

#[test]
fn ChangedKeys_Diffs_Flattened_Documents() {

	let Previous = json!({
		"editor": { "fontSize": 12, "tabSize": 4 },
		"files": { "exclude": { "*.js": true } },
	});

	let Current = json!({
		"editor": { "fontSize": 16, "tabSize": 4 },
		"files": { "exclude": {} },
		"new": { "key": 1 },
	});

	assert_eq!(
		super::ChangedKeys::Fn(&Previous, &Current),

		vec![
			"editor.fontSize".to_string(),

			"files.exclude".to_string(),

			"files.exclude.*.js".to_string(),

			"new.key".to_string(),
		]
	);
}

#[test]
fn Change_Payload_Matches_Vanilla_Shape() {

	let Language =
		super::Change::Change::ForLanguage("editor.fontSize", Some("rust"));

	assert_eq!(Language.Keys, vec!["editor.fontSize".to_string()]);

	assert_eq!(Language.Overrides, json!([["rust", ["editor.fontSize"]]]));

	assert_eq!(
		Language.Payload(),

		json!({
			"keys": ["editor.fontSize"],
			"overrides": [["rust", ["editor.fontSize"]]],
		})
	);

	assert_eq!(Language.FirstKey(), Some("editor.fontSize"));

	let Base = super::Change::Change::ForLanguage("editor.fontSize", None);

	assert_eq!(Base.Overrides, json!([]));

	assert!(!Base.IsEmpty());

	assert!(super::Change::Change::FromKeys(Vec::new()).IsEmpty());
}

#[test]
fn ModelOf_Builds_Vanilla_Model_With_Overrides() {

	let Model = super::ModelOf::Fn(&json!({
		"[typescript]": { "editor.tabSize": 2 },
		"editor.fontSize": 14,
		"files.exclude": { "**/.git": true },
	}));

	assert_eq!(
		Model["contents"],

		json!({
			"editor": { "fontSize": 14 },
			"files": { "exclude": { "**/.git": true } },
			"[typescript]": { "editor": { "tabSize": 2 } },
		})
	);

	let mut Keys:Vec<String> = Model["keys"]
		.as_array()
		.expect("keys array")
		.iter()
		.map(|Each| Each.as_str().expect("key").to_string())
		.collect();

	Keys.sort();

	assert_eq!(
		Keys,

		vec![
			"[typescript]".to_string(),

			"editor.fontSize".to_string(),

			"files.exclude.**/.git".to_string(),
		]
	);

	assert_eq!(
		Model["overrides"],

		json!([{
			"contents": { "editor": { "tabSize": 2 } },
			"identifiers": ["typescript"],
			"keys": ["editor.tabSize"],
		}])
	);
}

#[test]
fn OverrideIdentifiers_Parses_Multi_Identifier_Keys() {

	assert_eq!(
		super::OverrideIdentifiers::Fn("[typescript]"),

		Some(vec!["typescript".to_string()])
	);

	assert_eq!(
		super::OverrideIdentifiers::Fn("[javascript][typescript]"),

		Some(vec!["javascript".to_string(), "typescript".to_string()])
	);

	assert_eq!(super::OverrideIdentifiers::Fn("editor.tabSize"), None);

	assert_eq!(super::OverrideIdentifiers::Fn("[typescript"), None);

	assert_eq!(super::OverrideIdentifiers::Fn("[]"), None);

	assert_eq!(super::OverrideIdentifiers::Fn(""), None);
}

use Common::Configuration::DTO::Target;

use serde_json::{Map, Value, json};

use crate::Generated_ConfigurationModel::{
	DEFAULT_COUNT,
	DEFAULTS,
	PROPERTIES,
	PROPERTY_COUNT,
};
