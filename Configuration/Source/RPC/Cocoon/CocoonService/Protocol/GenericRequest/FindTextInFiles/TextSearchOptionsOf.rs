//! # FindTextInFiles::TextSearchOptionsOf: normalize the search options and folder root
//!
//! - `Fn(&Params) -> Value`: starts from the `options` object (or positional
//!   index 2), maps the upstream `ITextQueryBuilderOptions` fields onto
//!   Mountain's `TextSearchOptions` (`includePattern` -> `include`,
//!   `excludePattern` -> `exclude`, `ignoreSymlinks` -> `followSymlinks`,
//!   `disregardIgnoreFiles` -> `useIgnoreFiles`, `disregardGlobalIgnoreFiles`
//!   -> `useGlobalIgnoreFiles`, `disregardParentIgnoreFiles` ->
//!   `useParentIgnoreFiles`, `maxResults`, `surroundingContext` ->
//!   `beforeContext` + `afterContext`) and sets `folders` from the request's
//!   `folder` URI components (or positional index
//!   1) so one explicit folder searches that root.
//! - `FolderURIOf(&Value) -> Option<String>`: accepts a non-empty URI string,
//!   an `{ external }`/`{ value }` string wrapper, or a `URIComponents` object
//!   (`scheme://authority/path`).
//!
//! ## Limits
//!
//! - Unrecognized option fields stay on the JSON object; `TextSearchOptions`
//!   deserialization ignores unknown fields.
//! - A non-object `options` value becomes `{}` instead of failing the search.

/// Normalizes the search request options and explicit folder root.
pub(super) fn Fn(Params: &Value) -> Value {
	let mut Options = Params
		.get("options")
		.or_else(|| Params.get(2))
		.cloned()
		.unwrap_or_else(|| json!({}));

	if !Options.is_object() {
		Options = json!({});
	}

	if let Some(Object) = Options.as_object_mut() {
		if let Some(Folder) = Params.get("folder").or_else(|| Params.get(1)) {
			if let Some(URI) = FolderURIOf(Folder) {
				Object.insert("folders".to_string(), json!([URI]));
			}
		}

		if let Some(IncludePattern) = Object.get("includePattern").cloned() {
			let List: Vec<String> = match IncludePattern {
				Value::String(Text) => vec![Text],

				Value::Array(Items) => {
					Items
						.into_iter()
						.filter_map(|Item| {
							match Item {
								Value::String(Text) => Some(Text),

								_ => None,
							}
						})
						.collect()
				},

				_ => Vec::new(),
			};

			if !List.is_empty() {
				Object.insert("include".to_string(), json!(List));
			}
		}

		if let Some(ExcludePattern) = Object.get("excludePattern").cloned() {
			let List: Vec<String> = match ExcludePattern {
				Value::String(Text) => vec![Text],

				Value::Array(Items) => {
					Items
						.iter()
						.flat_map(|Item| {
							match Item.get("pattern").unwrap_or(Item) {
								Value::String(Text) => vec![Text.clone()],

								Value::Array(Values) => {
									Values
										.iter()
										.filter_map(Value::as_str)
										.map(str::to_string)
										.collect()
								},

								_ => Vec::new(),
							}
						})
						.collect()
				},

				_ => Vec::new(),
			};

			if !List.is_empty() {
				Object.insert("exclude".to_string(), json!(List));
			}
		}

		if let Some(Raw) = Object.get("ignoreSymlinks").and_then(Value::as_bool)
		{
			Object.insert("followSymlinks".to_string(), json!(!Raw));
		}

		if let Some(Raw) =
			Object.get("disregardIgnoreFiles").and_then(Value::as_bool)
		{
			Object.insert("useIgnoreFiles".to_string(), json!(!Raw));
		}

		if let Some(Raw) =
			Object.get("disregardGlobalIgnoreFiles").and_then(Value::as_bool)
		{
			Object.insert("useGlobalIgnoreFiles".to_string(), json!(!Raw));
		}

		if let Some(Raw) =
			Object.get("disregardParentIgnoreFiles").and_then(Value::as_bool)
		{
			Object.insert("useParentIgnoreFiles".to_string(), json!(!Raw));
		}

		if let Some(Max) = Object.get("maxResults").and_then(Value::as_u64) {
			Object.insert("maxResults".to_string(), json!(Max));
		}

		if let Some(Context) =
			Object.get("surroundingContext").and_then(Value::as_u64)
		{
			Object.insert("beforeContext".to_string(), json!(Context));

			Object.insert("afterContext".to_string(), json!(Context));
		}
	}

	Options
}

/// Reads a URI-shaped folder value as a parseable URI string.
fn FolderURIOf(Value_: &Value) -> Option<String> {
	match Value_ {
		Value::String(Text) if !Text.is_empty() => Some(Text.clone()),

		Value::Object(Object) => {
			if let Some(External) = Object
				.get("external")
				.or_else(|| Object.get("value"))
				.and_then(Value::as_str)
			{
				return Some(External.to_string());
			}

			let Scheme =
				Object.get("scheme").and_then(Value::as_str).unwrap_or("file");

			let Authority =
				Object.get("authority").and_then(Value::as_str).unwrap_or("");

			let Path = Object.get("path").and_then(Value::as_str).unwrap_or("");

			if Path.is_empty() && Authority.is_empty() {
				return None;
			}

			Some(format!("{Scheme}://{Authority}{Path}"))
		},

		_ => None,
	}
}

use serde_json::{Value, json};
