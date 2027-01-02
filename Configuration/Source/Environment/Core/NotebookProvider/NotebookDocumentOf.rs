//! # LibraryMountain::Environment::Core::NotebookProvider::NotebookDocumentOf: maps a stored notebook-document JSON value to the live DTO

/// Maps a stored notebook-document JSON value to the live DTO.
pub(crate) fn Fn(Key: &str, Document: &Value) -> NotebookDocument {
	let URI = Document
		.get("uri")
		.and_then(Value::as_str)
		.map(str::to_string)
		.unwrap_or_else(|| Key.to_string());

	let NotebookType = Document
		.get("viewType")
		.or_else(|| Document.get("notebookType"))
		.and_then(Value::as_str)
		.unwrap_or("")
		.to_string();

	let Version =
		Document.get("version").and_then(Value::as_i64).unwrap_or(1) as i32;

	let Metadata =
		Document.get("metadata").cloned().filter(|Each| !Each.is_null());

	let mut Cells = Vec::new();

	if let Some(Array) = Document.get("cells").and_then(Value::as_array) {
		for (Index, Cell) in Array.iter().enumerate() {
			let Kind =
				Cell.get("kind").and_then(Value::as_u64).and_then(|Kind| {
					match Kind {
						1 => Some(NotebookCellKind::Markup),

						2 => Some(NotebookCellKind::Code),

						_ => None,
					}
				});

			let DocumentURI = Cell
				.get("document")
				.or_else(|| Cell.get("documentUri"))
				.or_else(|| Cell.get("uri"))
				.and_then(Value::as_str)
				.map(str::to_string)
				.unwrap_or_else(|| format!("{}#cell-{}", URI, Index));

			Cells.push(NotebookCell {
				DocumentURI,

				ExecutionSummary: Cell
					.get("executionSummary")
					.cloned()
					.filter(|Each| !Each.is_null()),

				Index: Index as u32,

				Kind,

				Metadata: Cell
					.get("metadata")
					.cloned()
					.filter(|Each| !Each.is_null()),
			});
		}
	}

	NotebookDocument { Cells, Metadata, NotebookType, URI, Version }
}

use std::sync::Arc;

use Common::{
	Error::Common as Error_Common,
	IPC::SkyEvent,
	Notebook,
	Notebook::DTO::{
		Cell::{
			NotebookCell::CellNotebookCell as NotebookCell,
			NotebookCellKind::CellNotebookCellKind as NotebookCellKind,
		},
		Document::NotebookDocument::DocumentNotebookDocument as NotebookDocument,
	},
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::{Emitter, Manager};
use url::Url;

use super::super::{MountainEnvironment, SubscriptionProvider};
use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
