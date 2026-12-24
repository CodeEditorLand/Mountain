//! # CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Cell::NotebookCellDtoOf: cell DTO mapper

/// Maps one stored notebook cell into the ext-host `NotebookCellDto` shape
/// (`INotebookModelAddedData.cells`), accepting both the ext-host cell-data
/// spelling (`kind`/`value`/`languageId`) and the raw cell spelling.
pub(in super::super) fn Fn(
	Cell:&Value,

	Index:usize,

	NotebookURI:&Value,

	DocumentKey:&str,
) -> Value {
	let Source = Cell
		.get("source")
		.or_else(|| Cell.get("value"))
		.map(super::SourceLinesOf::Fn)
		.unwrap_or_default();

	let Language = Cell
		.get("language")
		.or_else(|| Cell.get("languageId"))
		.and_then(Value::as_str)
		.unwrap_or("plaintext")
		.to_string();

	let CellKind = Cell
		.get("cellKind")
		.or_else(|| Cell.get("kind"))
		.and_then(Value::as_u64)
		.unwrap_or(2);

	let Handle =
		Cell.get("handle").and_then(Value::as_u64).unwrap_or(Index as u64);

	let Mime = Cell.get("mime").and_then(Value::as_str).map(str::to_string);

	let Outputs = Cell
		.get("outputs")
		.and_then(Value::as_array)
		.cloned()
		.unwrap_or_default();

	let Metadata = Cell.get("metadata").cloned().unwrap_or_else(|| json!({}));

	let InternalMetadata = Cell
		.get("internalMetadata")
		.or_else(|| Cell.get("executionSummary"))
		.cloned()
		.unwrap_or_else(|| json!({}));

	json!({
		"cellKind": CellKind,
		"eol": "\n",
		"handle": Handle,
		"internalMetadata": InternalMetadata,
		"language": Language,
		"metadata": Metadata,
		"mime": Mime,
		"outputs": Outputs,
		"source": Source,
		"uri": super::CellUriOf::Fn(Cell, NotebookURI, DocumentKey, Index),
	})
}

use serde_json::{Value, json};
