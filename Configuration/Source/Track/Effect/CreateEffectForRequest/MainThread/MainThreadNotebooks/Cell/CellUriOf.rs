//! # CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Cell::CellUriOf: cell URI builder

use serde_json::{Value, json};

/// Builds the `UriComponents` for one stored notebook cell, preferring the
/// cell's own document URI and otherwise synthesizing a stable cell URI.
pub(in super::super) fn Fn(
	Cell:&Value,

	NotebookURI:&Value,

	DocumentKey:&str,

	Index:usize,
) -> Value {
	if let Some(Uri) = Cell
		.get("document")
		.or_else(|| Cell.get("documentUri"))
		.or_else(|| Cell.get("uri"))
	{
		if Uri.is_object() && Uri.get("scheme").is_some() {
			return Uri.clone();
		}

		if let Some(Text) = Uri.as_str().filter(|Each| !Each.is_empty()) {
			return super::UriComponentsOfText::Fn(Text);
		}
	}

	let Path =
		NotebookURI.get("path").and_then(Value::as_str).unwrap_or(DocumentKey);

	json!({
		"path": format!("{}/cell-{}", Path, Index),
		"scheme": "vscode-notebook-cell",
	})
}
