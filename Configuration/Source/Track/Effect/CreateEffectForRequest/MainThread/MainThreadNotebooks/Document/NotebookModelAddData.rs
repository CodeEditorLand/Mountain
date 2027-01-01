//! # CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Document::NotebookModelAddData: notebook model add-data builder

/// Builds the vanilla `INotebookModelAddData` for a stored document, mapping
/// its stored cells into the ext-host `NotebookCellDTO` shape.
///
/// Public so `NotebookProvider::OpenNotebookDocument` can build the
/// `addedDocuments` entry of `ExtHostNotebook$acceptDocumentAndEditorsDelta`.
pub fn Fn(
	Document:&Value,

	URI:&Value,

	DocumentKey:&str,
) -> Value {

	let Cells:Vec<Value> = Document
		.get("cells")
		.and_then(Value::as_array)
		.map(|Array| {
			Array
				.iter()
				.enumerate()
				.map(|(Index, Cell)| {
					super::super::Cell::NotebookCellDTOOf::Fn(
						Cell,

						Index,

						URI,

						DocumentKey,
					)
				})
				.collect()
		})
		.unwrap_or_default();

	json!({
		"cells": Cells,
		"metadata": Document
			.get("metadata")
			.cloned()
			.unwrap_or_else(|| json!({})),
		"uri": URI,
		"versionId": Document.get("version").cloned().unwrap_or(json!(1)),
		"viewType": Document
			.get("viewType")
			.and_then(Value::as_str)
			.unwrap_or(""),
	})
}

use serde_json::{Value, json};
