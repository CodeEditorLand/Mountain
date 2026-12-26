//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Merge::Test: tests

/// Oracle: vs/platform/configuration/common/configuration.ts:278-313
/// (`addToValueTree` ignores `a.b.c` when intermediate `a` is null) and
/// configurationModels.test.ts:92-100.
#[test]
fn Normalize_Ignores_Dotted_Child_Under_Null_Intermediate() {
	let Raw = json!({ "a": null, "a.b.c": { "c": 1 } });

	let Tree = NormalizeSettingsTree::Fn(Raw.as_object().expect("object"));

	assert_eq!(Value::Object(Tree), json!({ "a": null }));
}

/// A nested null intermediate ignores only the dotted path through it; its
/// siblings still normalize.
#[test]
fn Normalize_Ignores_Dotted_Child_Under_Nested_Null_Intermediate() {
	let Raw = json!({
		"a": { "b": null, "keep": true },
		"a.b.c": 1,
		"a.d": 2,
	});

	let Tree = NormalizeSettingsTree::Fn(Raw.as_object().expect("object"));

	assert_eq!(
		Value::Object(Tree),
		json!({ "a": { "b": null, "keep": true, "d": 2 } })
	);
}

/// Oracle: configuration.ts:297-299 (a non-object scalar intermediate is a
/// conflict; the dotted key is ignored and the scalar is kept).
#[test]
fn Normalize_Ignores_Dotted_Child_Under_Scalar_Intermediate() {
	let Raw = json!({
		"a": 1,
		"a.b": 2,
		"flag": false,
		"flag.x": 1,
		"s": "text",
		"s.t": true,
	});

	let Tree = NormalizeSettingsTree::Fn(Raw.as_object().expect("object"));

	assert_eq!(
		Value::Object(Tree),
		json!({ "a": 1, "flag": false, "s": "text" })
	);
}

/// Oracle: configuration.ts:291-296 and 304-306 (arrays are `typeof
/// 'object'`; numeric own indices are traversed/assigned and named
/// properties are invisible in JSON, so they are ignored).
#[test]
fn Normalize_Traverses_Array_Index_Intermediates_Like_Vs_Code() {
	let Raw = json!({
		"a": [ { "x": 1 }, 2 ],
		"a.0.x": 3,
		"a.1": 4,
		"a.name": "ignored",
	});

	let Tree = NormalizeSettingsTree::Fn(Raw.as_object().expect("object"));

	assert_eq!(Value::Object(Tree), json!({ "a": [ { "x": 3 }, 4 ] }));
}

/// JavaScript array assignment past the end creates holes that serialize as
/// `null`.
#[test]
fn Normalize_Extends_Array_With_Nulls_For_Out_Of_Range_Indices() {
	let Raw = json!({ "a": [ 1 ], "a.2": 3 });

	let Tree = NormalizeSettingsTree::Fn(Raw.as_object().expect("object"));

	assert_eq!(Value::Object(Tree), json!({ "a": [ 1, null, 3 ] }));
}

/// Oracle: configuration.test.ts:14-21 (`merge(base, add, true)` overwrites
/// `a`, keeps `b`, adds `c`; `merge(base, add, false)` keeps `a` and adds
/// `c`).
#[test]
fn Merge_With_Overwrite_False_Preserves_Existing_Keys() {
	let mut Base = json!({ "a": 1, "b": 2 });

	MergeValues_With(&mut Base, json!({ "a": 3, "c": 4 }), false);

	assert_eq!(Base, json!({ "a": 1, "b": 2, "c": 4 }));

	let mut Base = json!({ "a": 1, "b": 2 });

	MergeValues_With(&mut Base, json!({ "a": 3, "c": 4 }), true);

	assert_eq!(Base, json!({ "a": 3, "b": 2, "c": 4 }));
}

/// Oracle: configuration.ts:370-375 (existing objects recurse; existing
/// non-object keys are preserved when overwrite is false; missing keys are
/// inserted at every depth).
#[test]
fn Merge_With_Overwrite_False_Merges_Nested_Objects_And_Adds_Missing_Keys() {
	let mut Base = json!({
		"a": { "b": 1, "c": true, "d": 2, "nested": { "keep": 1 } }
	});

	MergeValues_With(
		&mut Base,
		json!({
			"a": {
				"b": 9,
				"c": false,
				"e": "a",
				"nested": { "added": 3, "keep": 2 }
			},
			"f": 5
		}),
		false,
	);

	assert_eq!(
		Base,
		json!({
			"a": {
				"b": 1,
				"c": true,
				"d": 2,
				"e": "a",
				"nested": { "keep": 1, "added": 3 }
			},
			"f": 5
		})
	);
}

/// Oracle: configuration.test.ts:29-33 and types.ts:33-42 (arrays are not
/// plain objects, so overwrite=false keeps the existing array and
/// overwrite=true replaces it; scalar/object mismatches keep the existing
/// value when overwrite is false).
#[test]
fn Merge_With_Overwrite_False_Preserves_Arrays_And_Type_Mismatches() {
	let mut Base = json!({
		"a": [ "b", "c" ],
		"nothing": null,
		"object": { "x": 1 },
		"scalar": 1
	});

	MergeValues_With(
		&mut Base,
		json!({
			"a": [ "b", "d" ],
			"nothing": { "z": 3 },
			"object": 5,
			"scalar": { "y": 2 }
		}),
		false,
	);

	assert_eq!(
		Base,
		json!({
			"a": [ "b", "c" ],
			"scalar": 1,
			"object": { "x": 1 },
			"nothing": null
		})
	);

	let mut Base = json!({ "a": [ "b", "c" ] });

	MergeValues_With(&mut Base, json!({ "a": [ "b", "d" ] }), true);

	assert_eq!(Base, json!({ "a": [ "b", "d" ] }));
}

/// The original `Fn` entry point keeps overwrite=true behavior for every
/// caller.
#[test]
fn Merge_Default_Overwrites_And_Replaces_Arrays() {
	let mut Base = json!({ "a": 1, "b": 2 });

	MergeValues::Fn(&mut Base, json!({ "a": 3, "c": 4 }));

	assert_eq!(Base, json!({ "a": 3, "b": 2, "c": 4 }));

	let mut Base = json!({ "a": { "b": 1, "c": true, "d": 2 } });

	MergeValues::Fn(&mut Base, json!({ "a": { "c": false, "e": "a" } }));

	assert_eq!(Base, json!({ "a": { "b": 1, "c": false, "d": 2, "e": "a" } }));

	let mut Base = json!({ "a": [ "b", "c" ] });

	MergeValues::Fn(&mut Base, json!({ "a": [ "b", "d" ] }));

	assert_eq!(Base, json!({ "a": [ "b", "d" ] }));
}

/// Oracle: configuration.test.ts:149-152.
#[test]
fn MergeChanges_Only_Keys() {
	let Actual = MergeChanges(&[
		json!({ "keys": ["a", "b"], "overrides": [] }),
		json!({ "keys": ["c", "d"], "overrides": [] }),
	]);

	assert_eq!(
		Actual,
		json!({ "keys": ["a", "b", "c", "d"], "overrides": [] })
	);
}

/// Oracle: configuration.test.ts:154-157.
#[test]
fn MergeChanges_Only_Keys_With_Duplicates() {
	let Actual = MergeChanges(&[
		json!({ "keys": ["a", "b"], "overrides": [] }),
		json!({ "keys": ["c", "d"], "overrides": [] }),
		json!({ "keys": ["a", "d", "e"], "overrides": [] }),
	]);

	assert_eq!(
		Actual,
		json!({ "keys": ["a", "b", "c", "d", "e"], "overrides": [] })
	);
}

/// Oracle: configuration.test.ts:159-162.
#[test]
fn MergeChanges_Only_Overrides() {
	let Actual = MergeChanges(&[
		json!({ "keys": [], "overrides": [["a", ["1", "2"]]] }),
		json!({ "keys": [], "overrides": [["b", ["3", "4"]]] }),
	]);

	assert_eq!(
		Actual,
		json!({
			"keys": [],
			"overrides": [["a", ["1", "2"]], ["b", ["3", "4"]]]
		})
	);
}

/// Oracle: configuration.test.ts:164-167 (override identifiers keep
/// first-seen order; key lists concatenate and de-duplicate in first-seen
/// order).
#[test]
fn MergeChanges_Only_Overrides_With_Duplicates() {
	let Actual = MergeChanges(&[
		json!({ "keys": [], "overrides": [["a", ["1", "2"]], ["b", ["5", "4"]]] }),
		json!({ "keys": [], "overrides": [["b", ["3", "4"]]] }),
		json!({ "keys": [], "overrides": [["c", ["1", "4"]], ["a", ["2", "3"]]] }),
	]);

	assert_eq!(
		Actual,
		json!({
			"keys": [],
			"overrides": [
				["a", ["1", "2", "3"]],
				["b", ["5", "4", "3"]],
				["c", ["1", "4"]]
			]
		})
	);
}

/// Oracle: configuration.test.ts:169-172.
#[test]
fn MergeChanges_Merges_Keys_And_Overrides() {
	let Actual = MergeChanges(&[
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
}

/// Oracle: configuration.test.ts:174-177 (a single change is returned as-is,
/// without de-duplicating its keys).
#[test]
fn MergeChanges_Single_Change_Is_Returned_As_Is() {
	let Change = json!({
		"keys": ["b", "b"],
		"overrides": [["a", ["1", "2"]], ["b", ["5", "4"]]]
	});

	let Actual = MergeChanges(&[Change.clone()]);

	assert_eq!(Actual, Change);
}

/// Oracle: configuration.test.ts:179-182.
#[test]
fn MergeChanges_No_Changes_Is_Empty() {
	assert_eq!(MergeChanges(&[]), json!({ "keys": [], "overrides": [] }));
}

use serde_json::{Value, json};

use super::{
	MergeChanges::Fn as MergeChanges,
	MergeValues::{Fn as MergeValues, Fn_With as MergeValues_With},
	NormalizeSettingsTree::Fn as NormalizeSettingsTree,
};
