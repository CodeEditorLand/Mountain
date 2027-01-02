//! # FindTextInFiles::Test: the search-option and raw-match conversions
//!
//! ## Contract
//!
//! - `OptionsMapNamedFields`: named `ITextQueryBuilderOptions` fields map to
//!   Mountain `TextSearchOptions` and the `folder` URI components become one
//!   `folders` root.
//! - `OptionsMapPositionalShape`: `[query, folder, options, requestId]` maps
//!   the folder and options from their positional slots.
//! - `ResultMapsRangesAndContext`: a `FileMatch` becomes a `URIComponents`
//!   resource with 1-based match ranges, a single-line preview range and
//!   1-based context rows.

#[test]
fn OptionsMapNamedFields() {
	let Params = json!({
		"folder": { "authority": "", "path": "/work", "scheme": "file" },
		"options": {
			"disregardGlobalIgnoreFiles": true,
			"disregardIgnoreFiles": true,
			"excludePattern": [{ "pattern": "**/node_modules/**" }],
			"ignoreSymlinks": true,
			"includePattern": ["**/*.ts"],
			"maxResults": 12,
			"surroundingContext": 2,
		},
		"pattern": { "isCaseSensitive": true, "pattern": "x" },
		"requestId": 7,
	});

	let Options = TextSearchOptionsOf::Fn(&Params);

	assert_eq!(Options["folders"], json!(["file:///work"]));

	assert_eq!(Options["include"], json!(["**/*.ts"]));

	assert_eq!(Options["exclude"], json!(["**/node_modules/**"]));

	assert_eq!(Options["followSymlinks"], json!(false));

	assert_eq!(Options["useIgnoreFiles"], json!(false));

	assert_eq!(Options["useGlobalIgnoreFiles"], json!(false));

	assert_eq!(Options["maxResults"], json!(12));

	assert_eq!(Options["beforeContext"], json!(2));

	assert_eq!(Options["afterContext"], json!(2));
}

#[test]
fn OptionsMapPositionalShape() {
	let Params = json!([
		{ "pattern": "x" },

		"file:///w",

		{ "maxResults": 5 },

		9
	]);

	let Options = TextSearchOptionsOf::Fn(&Params);

	assert_eq!(Options["folders"], json!(["file:///w"]));

	assert_eq!(Options["maxResults"], json!(5));
}

#[test]
fn ResultMapsRangesAndContext() {
	let Matches = json!([{
		"matches": [{
			"columns": [{ "end": 4, "start": 1 }],
			"contextAfter": ["after"],
			"contextBefore": ["before"],
			"lineNumber": 3,
			"preview": "xfoo",
		}],
		"resource": "file:///work/a.ts",
	}]);

	let Files = TextSearchResultOf::Fn(&Matches);

	assert_eq!(Files.len(), 1);

	let File = &Files[0];

	assert_eq!(File["resource"]["scheme"], json!("file"));

	assert_eq!(File["resource"]["path"], json!("/work/a.ts"));

	let Results = File["results"].as_array().expect("results");

	assert_eq!(Results.len(), 3);

	assert_eq!(Results[0]["text"], json!("before"));

	assert_eq!(Results[0]["lineNumber"], json!(2));

	assert_eq!(Results[1]["previewText"], json!("xfoo"));

	assert_eq!(
		Results[1]["rangeLocations"][0]["source"]["startLineNumber"],
		json!(3)
	);

	assert_eq!(
		Results[1]["rangeLocations"][0]["source"]["startColumn"],
		json!(2)
	);

	assert_eq!(
		Results[1]["rangeLocations"][0]["source"]["endColumn"],
		json!(5)
	);

	assert_eq!(
		Results[1]["rangeLocations"][0]["preview"]["startLineNumber"],
		json!(1)
	);

	assert_eq!(Results[2]["text"], json!("after"));

	assert_eq!(Results[2]["lineNumber"], json!(4));
}

use serde_json::json;

use super::{TextSearchOptionsOf, TextSearchResultOf};
