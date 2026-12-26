//! # LibraryMountain::IPC::ReactorConformance::VSCode::Configuration: VS Code configuration-tree oracles
//!
//! ## Contract
//!
//! - Suite name and family are `VSCode::Configuration`.
//! - Exercises Mountain's pure configuration helpers against expected values
//!   copied from vendored VS Code tests:
//!   `platform/configuration/test/common/configuration.test.ts` (merge,
//!   removeFromValueTree, toValuesTree), `configurationModels.test.ts`
//!   (override identifiers, override lookup and dotted-key parsing) and
//!   `platform/configuration/common/configurationRegistry.ts`
//!   (`overrideIdentifiersFromKey`). Every check cites its source lines.
//! - Helpers under test:
//!   `Environment::Workspace::ConfigurationProvider::Loading::Merge::{
//!   MergeValues, MergeSettingsTrees, RemoveDottedValue,
//!   NormalizeSettingsTree}`, `Loading::Language::{LanguageValueFor,
//!   LanguageIdentifiersFor}` and
//!   `ProcessManagement::InitializationData::Configuration::{
//!   OverrideIdentifiers, ConfigurationModelOf}`.
//!
//! ## Limits
//!
//! - JavaScript `undefined` has no JSON equivalent: the VS Code object-merge
//!   case's `b: undefined` is omitted and the remaining sibling/update
//!   assertions are kept.
//! - The helpers are compiled unconditionally, so this suite has no feature
//!   gate. The earlier null-intermediate, overwrite=false and mergeChanges
//!   divergences are covered as parity checks here; `VSCode::ConfigurationGaps`
//!   remains available as a diagnostics suite and is excluded from the report.

use Reactor::Conformance::{Check, Suite};
use serde_json::{Map, Value, json};

use crate::{
	Environment::Workspace::ConfigurationProvider::Loading::{
		Language::{LanguageIdentifiersFor, LanguageValueFor},
		Merge::{
			MergeChanges,
			MergeSettingsTrees,
			MergeValues,
			NormalizeSettingsTree,
			RemoveDottedValue,
		},
	},
	ProcessManagement::InitializationData::Configuration::{
		ConfigurationModelOf,
		OverrideIdentifiers,
	},
};
use super::Check::Fn as Verify;

/// Converts a JSON object value into a `serde_json::Map` for the map-taking
/// helpers.
fn Object(Value_:Value) -> Map<String, Value> {
	match Value_ {
		Value::Object(Map) => Map,

		Other => panic!("expected a JSON object, got {Other}"),
	}
}

/// Builds the `VSCode::Configuration` behavioural suite.
pub fn Fn() -> Suite {
	let Family = "VSCode::Configuration";

	let Merge = "VSCode::Configuration::MergeValues";

	let Merge_Trees = "VSCode::Configuration::MergeSettingsTrees";

	let Merge_Changes = "VSCode::Configuration::MergeChanges";

	let Remove = "VSCode::Configuration::RemoveDottedValue";

	let Normalize = "VSCode::Configuration::NormalizeSettingsTree";

	let Overrides = "VSCode::Configuration::OverrideIdentifiers";

	let Model_Surface = "VSCode::Configuration::ConfigurationModelOf";

	let Language_Value = "VSCode::Configuration::LanguageValueFor";

	let Language_Ids = "VSCode::Configuration::LanguageIdentifiersFor";

	let mut Checks:Vec<Check> = Vec::new();

	// ------------------------------------------------------------------
	// merge (configuration.test.ts `simple merge` / `object merge` /
	// `array merge`)
	// ------------------------------------------------------------------

	// Oracle: vs/platform/configuration/test/common/configuration.test.ts:14-21
	// (merge(..., true) overwrites `a`, keeps `b`, adds `c`).
	Checks.push(Verify(
		"simple-merge-overwrites-existing-key",
		Merge,
		Family,
		|| {
			let mut Base = json!({ "a":1, "b":2 });

			MergeValues::Fn(&mut Base, json!({ "a":3, "c":4 }));

			assert_eq!(Base, json!({ "a":3, "b":2, "c":4 }));
		},
	));

	// Oracle: vs/platform/configuration/test/common/configuration.test.ts:23-27
	// (objects merge recursively: `b` and `d` survive, `c` is overwritten,
	// `e` is added).
	Checks.push(Verify("objects-merge-recursively", Merge, Family, || {
		let mut Base = json!({
			"a": { "b":1, "c":true, "d":2 }
		});

		MergeValues::Fn(&mut Base, json!({ "a": { "c":false, "e":"a" } }));

		assert_eq!(
			Base,
			json!({
				"a": { "b":1, "c":false, "d":2, "e":"a" }
			})
		);
	}));

	// Oracle: vs/platform/configuration/test/common/configuration.test.ts:29-33
	// (arrays are replaced, not concatenated or element-merged).
	Checks.push(Verify("arrays-are-replaced", Merge, Family, || {
		let mut Base = json!({ "a":[ "b", "c" ] });

		MergeValues::Fn(&mut Base, json!({ "a":[ "b", "d" ] }));

		assert_eq!(Base, json!({ "a":[ "b", "d" ] }));
	}));

	// Oracle: vs/platform/configuration/test/common/configurationModels.test.
	// ts:857-874 (simple and recursive ConfigurationModel.merge).
	Checks.push(Verify(
		"settings-trees-merge-recursively",
		Merge_Trees,
		Family,
		|| {
			let mut Base = Object(json!({
				"a": { "b":1 },
				"f": 1
			}));

			let Overlay = Object(json!({
				"a": { "b":2 },
				"c": 4
			}));

			MergeSettingsTrees::Fn(&mut Base, &Overlay);

			assert_eq!(
				Value::Object(Base),
				json!({
					"a": { "b":2 },
					"c": 4,
					"f": 1
				})
			);
		},
	));

	// ------------------------------------------------------------------
	// removeFromValueTree (configuration.test.ts)
	// ------------------------------------------------------------------

	// Oracle: configuration.test.ts:35-41.
	Checks.push(Verify("remove-non-existing-key", Remove, Family, || {
		let mut Target = Object(json!({ "a": { "b":2 } }));

		assert!(!RemoveDottedValue::Fn(&mut Target, "c"));

		assert_eq!(Value::Object(Target), json!({ "a": { "b":2 } }));
	}));

	// Oracle: configuration.test.ts:43-49.
	Checks.push(Verify(
		"remove-deep-key-with-missing-suffix",
		Remove,
		Family,
		|| {
			let mut Target = Object(json!({ "a": { "b":2 } }));

			assert!(!RemoveDottedValue::Fn(&mut Target, "a.b.c"));

			assert_eq!(Value::Object(Target), json!({ "a": { "b":2 } }));
		},
	));

	// Oracle: configuration.test.ts:51-57.
	Checks.push(Verify("remove-single-segment-key", Remove, Family, || {
		let mut Target = Object(json!({ "a":1 }));

		assert!(RemoveDottedValue::Fn(&mut Target, "a"));

		assert_eq!(Value::Object(Target), json!({}));
	}));

	// Oracle: configuration.test.ts:67-73 (removing the leaf prunes the empty
	// parent object).
	Checks.push(Verify("prunes-empty-parents", Remove, Family, || {
		let mut Target = Object(json!({ "a": { "b":1 } }));

		assert!(RemoveDottedValue::Fn(&mut Target, "a.b"));

		assert_eq!(Value::Object(Target), json!({}));
	}));

	// Oracle: configuration.test.ts:75-81 (array-valued leaf).
	Checks.push(Verify("removes-array-valued-leaf", Remove, Family, || {
		let mut Target = Object(json!({ "a": { "b":[ 1 ] } }));

		assert!(RemoveDottedValue::Fn(&mut Target, "a.b"));

		assert_eq!(Value::Object(Target), json!({}));
	}));

	// Oracle: configuration.test.ts:83-89 (arrays are not traversed as
	// objects, so `a.0` is a no-op on `{ a: [1] }`).
	Checks.push(Verify(
		"does-not-traverse-array-intermediate",
		Remove,
		Family,
		|| {
			let mut Target = Object(json!({ "a":[ 1 ] }));

			assert!(!RemoveDottedValue::Fn(&mut Target, "a.0"));

			assert_eq!(Value::Object(Target), json!({ "a":[ 1 ] }));
		},
	));

	// Oracle: configuration.test.ts:99-105.
	Checks.push(Verify("keeps-siblings-at-first-node", Remove, Family, || {
		let mut Target = Object(json!({
			"a": { "b": { "c":1 }, "d":1 }
		}));

		assert!(RemoveDottedValue::Fn(&mut Target, "a.b.c"));

		assert_eq!(Value::Object(Target), json!({ "a": { "d":1 } }));
	}));

	// Oracle: configuration.test.ts:107-113.
	Checks.push(Verify(
		"keeps-siblings-at-intermediate-node",
		Remove,
		Family,
		|| {
			let mut Target = Object(json!({
				"a": { "b": { "c": { "d":1 }, "d":1 } }
			}));

			assert!(RemoveDottedValue::Fn(&mut Target, "a.b.c.d"));

			assert_eq!(
				Value::Object(Target),
				json!({ "a": { "b": { "d":1 } } })
			);
		},
	));

	// Oracle: configuration.test.ts:115-121.
	Checks.push(Verify(
		"keeps-siblings-at-last-parent",
		Remove,
		Family,
		|| {
			let mut Target = Object(json!({
				"a": { "b": { "c":1, "d":1 } }
			}));

			assert!(RemoveDottedValue::Fn(&mut Target, "a.b.c"));

			assert_eq!(
				Value::Object(Target),
				json!({ "a": { "b": { "d":1 } } })
			);
		},
	));

	// ------------------------------------------------------------------
	// toValuesTree / NormalizeSettingsTree
	// ------------------------------------------------------------------

	// Oracle: configuration.test.ts:123-141 (dotted key through an explicit
	// empty parent keeps the leaf; no key is promoted to the root).
	Checks.push(Verify(
		"dotted-key-through-explicit-parent",
		Normalize,
		Family,
		|| {
			let Raw = Object(json!({
				"a": {},
				"a.b.c": 1,
				"box": {},
				"box.__proto__.pollutedByValuesTree": true
			}));

			let Tree = NormalizeSettingsTree::Fn(&Raw);

			let Value_ = Value::Object(Tree);

			assert_eq!(Value_["a"]["b"]["c"], json!(1));

			assert_eq!(
				Value_["box"]["__proto__"]["pollutedByValuesTree"],
				json!(true)
			);

			assert!(Value_.get("pollutedByValuesTree").is_none());
		},
	));

	// ------------------------------------------------------------------
	// overrideIdentifiersFromKey
	// ------------------------------------------------------------------

	// Oracle: configurationModels.test.ts:34-40.
	Checks.push(Verify("single-identifier", Overrides, Family, || {
		assert_eq!(OverrideIdentifiers::Fn("[x]"), Some(vec!["x".to_string()]));
	}));

	// Oracle: configurationModels.test.ts:42-48.
	Checks.push(Verify("multiple-identifiers", Overrides, Family, || {
		assert_eq!(
			OverrideIdentifiers::Fn("[x][y]"),
			Some(vec!["x".to_string(), "y".to_string()])
		);
	}));

	// Oracle: configurationModels.test.ts:50-56.
	Checks.push(Verify(
		"duplicate-identifiers-are-distinct",
		Overrides,
		Family,
		|| {
			assert_eq!(
				OverrideIdentifiers::Fn("[x][y][x][z]"),
				Some(vec!["x".to_string(), "y".to_string(), "z".to_string()])
			);
		},
	));

	// Oracle: configurationRegistry.ts:1150-1169 (OVERRIDE_PROPERTY_PATTERN is
	// anchored and requires at least one non-`]` character per identifier).
	Checks.push(Verify(
		"rejects-malformed-and-ordinary-keys",
		Overrides,
		Family,
		|| {
			for Key in ["editor.fontSize", "[x]tail", "[x", "[]", ""] {
				assert_eq!(
					OverrideIdentifiers::Fn(Key),
					None,
					"key {Key:?} must not be an override identifier block"
				);
			}
		},
	));

	// ------------------------------------------------------------------
	// ConfigurationModelOf
	// ------------------------------------------------------------------

	// Oracle: configurationModels.test.ts:34-40.
	Checks.push(Verify("single-override-model", Model_Surface, Family, || {
		let Model = ConfigurationModelOf::Fn(&json!({ "[x]": { "a":1 } }));

		assert_eq!(Model["contents"]["[x]"], json!({ "a":1 }));

		assert_eq!(Model["keys"], json!(["[x]"]));

		assert_eq!(
			Model["overrides"],
			json!([ {
					"identifiers": [ "x" ],
					"keys": [ "a" ],
					"contents": { "a":1 }
				} ])
		);
	}));

	// Oracle: configurationModels.test.ts:42-48.
	Checks.push(Verify(
		"multi-identifier-override-model",
		Model_Surface,
		Family,
		|| {
			let Model =
				ConfigurationModelOf::Fn(&json!({ "[x][y]": { "a":1 } }));

			assert_eq!(
				Model["overrides"],
				json!([ {
					"identifiers": [ "x", "y" ],
					"keys": [ "a" ],
					"contents": { "a":1 }
				} ])
			);
		},
	));

	// Oracle: configuration.test.ts:123-141 (toValuesTree nests dotted keys)
	// and configurationModels.test.ts:1363-1382 (the parsed model carries the
	// flattened leaf keys).
	Checks.push(Verify(
		"nests-dotted-keys-and-derives-leaf-keys",
		Model_Surface,
		Family,
		|| {
			let Model = ConfigurationModelOf::Fn(&json!({
				"editor.fontSize": 14,
				"editor.tabSize": 4,
				"editor.wordWrap": "on"
			}));

			assert_eq!(
				Model["contents"],
				json!({
					"editor": {
						"fontSize": 14,
						"tabSize": 4,
						"wordWrap": "on"
					}
				})
			);

			assert_eq!(Model["overrides"], json!([]));

			let mut Keys:Vec<String> = Model["keys"]
				.as_array()
				.expect("keys must be an array")
				.iter()
				.filter_map(Value::as_str)
				.map(str::to_string)
				.collect();

			Keys.sort();

			assert_eq!(
				Keys,
				vec![
					"editor.fontSize".to_string(),
					"editor.tabSize".to_string(),
					"editor.wordWrap".to_string()
				]
			);
		},
	));

	// Oracle: configurationModels.test.ts:1363-1382 (`[typescript]` override
	// keys and contents alongside base dotted settings).
	Checks.push(Verify(
		"language-override-model-keys-and-contents",
		Model_Surface,
		Family,
		|| {
			let Model = ConfigurationModelOf::Fn(&json!({
				"[typescript]": { "editor.wordWrap": "off" },
				"editor.fontSize": 12,
				"editor.lineNumbers": "off"
			}));

			assert_eq!(Model["contents"]["editor"]["fontSize"], json!(12));

			assert_eq!(
				Model["contents"]["[typescript]"]["editor"]["wordWrap"],
				json!("off")
			);

			assert_eq!(
				Model["overrides"],
				json!([ {
					"identifiers": [ "typescript" ],
					"keys": [ "editor.wordWrap" ],
					"contents": { "editor": { "wordWrap": "off" } }
				} ])
			);
		},
	));

	// ------------------------------------------------------------------
	// Language override value resolution
	// ------------------------------------------------------------------

	// Oracle: configurationModels.test.ts:1001-1023: a multi-identifier
	// `[x][y]` override applies to both identifiers, and when `x` is also
	// defined by `[x]`, the single-language block wins (`a = 3`, `b = 1`).
	Checks.push(Verify(
		"single-language-block-wins-over-multi-identifier-block",
		Language_Value,
		Family,
		|| {
			let Layer =
				Value::Object(NormalizeSettingsTree::Fn(&Object(json!({
					"[x]": { "a":3, "b":1 },
					"[x][y]": { "a":2 }
				}))));

			assert_eq!(LanguageValueFor::Fn(&Layer, "x", "a"), Some(json!(3)));

			assert_eq!(LanguageValueFor::Fn(&Layer, "x", "b"), Some(json!(1)));

			assert_eq!(LanguageValueFor::Fn(&Layer, "y", "a"), Some(json!(2)));

			// Oracle: configurationModels.test.ts:989-993 (`getValue` of an
			// unknown property is undefined).
			assert_eq!(LanguageValueFor::Fn(&Layer, "x", "missing"), None);
		},
	));

	// Oracle: configurationModels.test.ts:1001-1013
	// (`getKeysForOverrideIdentifier` lists the keys an override defines).
	Checks.push(Verify(
		"lists-identifiers-defining-a-key",
		Language_Ids,
		Family,
		|| {
			let Layer =
				Value::Object(NormalizeSettingsTree::Fn(&Object(json!({
					"[typescript]": { "editor.wordWrap": "off" },
					"[x][y]": { "a":2 }
				}))));

			let mut Ids = LanguageIdentifiersFor::Fn(&Layer, "a");

			Ids.sort();

			assert_eq!(Ids, vec!["x".to_string(), "y".to_string()]);

			assert_eq!(
				LanguageIdentifiersFor::Fn(&Layer, "editor.wordWrap"),
				vec!["typescript".to_string()]
			);

			assert!(LanguageIdentifiersFor::Fn(&Layer, "missing").is_empty());
		},
	));

	// Oracle: configurationModels.test.ts:92-100 and configuration.ts:278-313:
	// a dotted child through a null intermediate is ignored and the null stays.
	Checks.push(Verify(
		"null-intermediate-ignores-dotted-child",
		Normalize,
		Family,
		|| {
			let Raw = Object(json!({
				"a": null,
				"a.b.c": { "c":1 }
			}));

			assert_eq!(
				Value::Object(NormalizeSettingsTree::Fn(&Raw)),
				json!({ "a":null })
			);
		},
	));

	// Oracle: configuration.test.ts:14-21: merge(base, add, false) preserves
	// existing keys while still inserting missing ones.
	Checks.push(Verify(
		"merge-without-overwrite-preserves-existing-keys",
		Merge,
		Family,
		|| {
			let mut Base = json!({ "a":1, "b":2 });

			MergeValues::Fn_With(&mut Base, json!({ "a":3, "c":4 }), false);

			assert_eq!(Base, json!({ "a":1, "b":2, "c":4 }));

			let mut Base = json!({ "a": { "b":1, "c":true } });

			MergeValues::Fn_With(
				&mut Base,
				json!({ "a": { "b":9, "c":false, "d":2 } }),
				false,
			);

			assert_eq!(Base, json!({ "a": { "b":1, "c":true, "d":2 } }));
		},
	));

	// Oracle: configuration.test.ts:145-182: mergeChanges merges keys and
	// override identifier lists in first-seen order, de-duplicating entries.
	Checks.push(Verify(
		"merge-changes-deduplicates-keys-and-overrides",
		Merge_Changes,
		Family,
		|| {
			let Actual = MergeChanges::Fn(&[
				json!({
					"keys": ["b", "b"],
					"overrides": [["a", ["1", "2"]], ["b", ["5", "4"]]]
				}),
				json!({ "keys": ["b"], "overrides": [["b", ["3", "4"]]] }),
				json!({
					"keys": ["c", "a"],
					"overrides": [["c", ["1", "4"]], ["a", ["2", "3"]]]
				}),
			]);

			assert_eq!(
				Actual,
				json!({
					"keys": ["b", "c", "a"],
					"overrides": [
						["a", ["1", "2", "3"]],
						["b", ["5", "4", "3"]],
						["c", ["1", "4"]]
					]
				})
			);

			assert_eq!(
				MergeChanges::Fn(&[]),
				json!({ "keys": [], "overrides": [] })
			);
		},
	));

	Suite::new("VSCode::Configuration", Family, Checks)
}
