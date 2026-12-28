//! # WindowDialogs::Document::ApplyEdit::PayloadOf: WorkspaceEdit payload normalizer
//!
//! ## Contract
//!
//! - `Fn(<Params>) -> Value`: normalizes the generic `applyEdit` parameters
//!   into the payload Sky's `sky://workspace/applyEdit` handler consumes.
//!   - A Relay positional argument list `[edit, metadata?]` unwraps to `edit`;
//!     metadata is ignored.
//!   - A raw array whose elements are already edit entries is preserved.
//!   - A `{ edit: <WorkspaceEdit> }` wrapper unwraps to its inner edit.
//!   - A legacy single-resource `{ uri|resource, edits|textEdits: [...] }`
//!     object wraps its text edits into Sky's entry shape `{ edits: [{
//!     resource, edits }] }`.
//!   - A standard WorkspaceEdit object (`edits`/`_edits`/`fileEdits`) passes
//!     through unchanged.
//!
//! ## Limits
//!
//! - Only the shapes above are normalized; a non-object/non-array payload is
//!   returned unchanged.
//! - Does not validate text edit ranges, URIs or file operations; Sky owns
//!   application and refusal.

/// Normalizes `applyEdit` parameters into Sky's WorkspaceEdit payload.
pub(super) fn Fn(Params:&Value) -> Value {

	let Candidate = match Params {
		Value::Array(Items)

			if !Items.is_empty() && !Items.iter().all(IsEntry) =>
		{
			Items[0].clone()
		},

		_ => Params.clone(),
	};

	NormalizeObject(Candidate)
}

/// Whether a value already looks like one Sky edit entry (text or file op).
fn IsEntry(Value:&Value) -> bool {

	let Some(Map) = Value.as_object() else {
		return false;
	};

	Map.contains_key("_type")

		|| Map.contains_key("resource")

		|| Map.contains_key("type")

		|| Map.contains_key("from")

		|| Map.contains_key("oldUri")

		|| Map.contains_key("newUri")

		|| (Map.contains_key("uri")
			&& (Map.contains_key("edits")
				|| Map.contains_key("textEdits")
				|| Map.contains_key("edit")
				|| Map.contains_key("textEdit")))
}

/// Unwraps `{ edit }` and wraps legacy single-resource text edits.
fn NormalizeObject(Value:Value) -> Value {

	let Value::Object(mut Map) = Value else {
		return Value;
	};

	let HasEditList = Map.contains_key("edits")

		|| Map.contains_key("_edits")

		|| Map.contains_key("fileEdits")

		|| Map.contains_key("textEdits");

	if !HasEditList
		&& !Map.contains_key("uri")

		&& !Map.contains_key("resource")

		&& !Map.contains_key("_type")

	{
		if let Some(Inner) = Map.get("edit").cloned() {
			if Inner.is_object() || Inner.is_array() {
				return NormalizeObject(Inner);
			}
		}

		return Value::Object(Map);
	}

	let ResourceKey =
		match (Map.contains_key("uri"), Map.contains_key("resource")) {
			(true, _) => Some("uri"),

			(false, true) => Some("resource"),

			(false, false) => None,
		};

	if let Some(ResourceKey) = ResourceKey {
		let Edits = Map
			.get("edits")
			.or_else(|| Map.get("textEdits"))
			.and_then(Value::as_array);

		let SingleResource =
			Edits.is_some_and(|Items| Items.iter().all(|Each| !IsEntry(Each)));

		if SingleResource {
			let Resource = Map.get(ResourceKey).cloned().unwrap_or(Value::Null);

			let Edits = Map
				.get("edits")
				.or_else(|| Map.get("textEdits"))
				.cloned()
				.unwrap_or_else(|| json!([]));

			Map.remove("uri");

			Map.remove("resource");

			Map.remove("textEdits");

			Map.insert(
				"edits".to_string(),

				json!([{ "edits": Edits, "resource": Resource }]),
			);
		}
	}

	Value::Object(Map)
}

#[cfg(test)]
mod Test {
	use serde_json::json;

	use super::Fn as PayloadOf;

	/// Relay's positional `[edit, metadata?]` shape unwraps to the edit object.
	#[test]
	fn Unwraps_Positional_WorkspaceEdit_And_Ignores_Metadata() {
		let Edit = json!({
			"_edits": [{
				"_type": 2,
				"edit": { "_newText": "x", "_range": {} },
				"uri": "file:///a.rs"
			}]
		});

		assert_eq!(PayloadOf(&json!([Edit.clone()])), Edit);

		assert_eq!(
			PayloadOf(&json!([Edit.clone(), { "undoStopBefore": true }])),

			Edit
		);
	}

	/// A legacy single-resource payload is wrapped into Sky's entry shape.
	#[test]
	fn Wraps_Legacy_Single_Resource_Edit_Into_Sky_Entries() {
		let TextEdit = json!({
			"newText": "x",
			"range": {
				"end": { "character": 1, "line": 0 },
				"start": { "character": 0, "line": 0 }
			}
		});

		assert_eq!(
			PayloadOf(&json!({
				"edits": [TextEdit.clone()],
				"uri": "file:///a.rs"
			})),

			json!({
				"edits": [{
					"edits": [TextEdit.clone()],
					"resource": "file:///a.rs"
				}]
			})
		);

		assert_eq!(
			PayloadOf(&json!({
				"resource": { "path": "/a.rs", "scheme": "file" },
				"textEdits": [TextEdit.clone()]
			})),

			json!({
				"edits": [{
					"edits": [TextEdit],
					"resource": { "path": "/a.rs", "scheme": "file" }
				}]
			})
		);
	}

	/// Standard WorkspaceEdits and raw entry arrays pass through unchanged.
	#[test]
	fn Preserves_Standard_And_Raw_Entry_Shapes() {
		let Entry = json!({
			"edits": [{ "newText": "x" }],
			"resource": "file:///a.rs"
		});

		let Standard = json!({ "edits": [Entry.clone()] });

		assert_eq!(PayloadOf(&Standard), Standard);

		assert_eq!(PayloadOf(&json!([Standard.clone()])), Standard);

		assert_eq!(PayloadOf(&json!([Entry.clone()])), json!([Entry]));
	}

	/// `{ edit }` wrappers unwrap; file-operation lists pass through.
	#[test]
	fn Unwraps_Edit_Wrapper_And_Keeps_File_Operations() {
		let Inner = json!({
			"_edits": [{
				"_type": 1,
				"from": "file:///a.rs",
				"to": "file:///b.rs"
			}]
		});

		assert_eq!(
			PayloadOf(&json!({ "edit": Inner.clone(), "metadata": {} })),

			Inner
		);

		let FileEdits = json!({
			"fileEdits": [{ "type": "create", "uri": "file:///new.rs" }]
		});

		assert_eq!(PayloadOf(&FileEdits), FileEdits);
	}
}

use serde_json::{Value, json};
