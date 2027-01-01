//! # CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Cell::CellURIOf: cell URI builder

/// Builds the `URIComponents` for one stored notebook cell, preferring the
/// cell's own document URI and otherwise synthesizing a stable cell URI.
pub(in super::super) fn Fn(
	Cell: &Value,

	NotebookURI: &Value,

	DocumentKey: &str,

	Index: usize,
) -> Value {
	if let Some(URI) = Cell
		.get("document")
		.or_else(|| Cell.get("documentUri"))
		.or_else(|| Cell.get("uri"))
	{
		if URI.is_object() && URI.get("scheme").is_some() {
			return URI.clone();
		}

		if let Some(Text) = URI.as_str().filter(|Each| !Each.is_empty()) {
			return super::URIComponentsOfText::Fn(Text);
		}
	}

	json!({
		"path": format!("{}/cell-{}", NotebookURI.get("path").and_then(Value::as_str).unwrap_or(DocumentKey), Index),
		"scheme": "vscode-notebook-cell",
	})
}

use serde_json::{Value, json};
