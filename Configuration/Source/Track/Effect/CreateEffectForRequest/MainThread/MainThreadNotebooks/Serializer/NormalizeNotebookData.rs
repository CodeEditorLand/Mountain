//! # CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Serializer::NormalizeNotebookData: notebook data normalizer

/// Normalizes a serializer `NotebookData` (cells/output items) to the
/// canonical JSON shape: every output item's `valueBytes` is base64 text.
pub(in super::super) fn Fn(Raw: &Value) -> Value {
	let Source = if Raw.get("cells").is_some() || Raw.get("metadata").is_some()
	{
		Raw
	} else {
		Raw.get("value").unwrap_or(Raw)
	};

	let mut Out = Source.clone();

	let Cells = Source
		.get("cells")
		.and_then(Value::as_array)
		.cloned()
		.unwrap_or_default();

	let mut NormalizedCells: Vec<Value> = Vec::with_capacity(Cells.len());

	for Cell in Cells {
		let mut CellOut = Cell.clone();

		let Outputs = Cell
			.get("outputs")
			.and_then(Value::as_array)
			.cloned()
			.unwrap_or_default();

		let mut NormalizedOutputs: Vec<Value> =
			Vec::with_capacity(Outputs.len());

		for Output in Outputs {
			let mut OutputOut = Output.clone();

			let Items = Output
				.get("items")
				.and_then(Value::as_array)
				.cloned()
				.unwrap_or_default();

			let NormalizedItems: Vec<Value> =
				Items.iter().map(super::NormalizeOutputItem::Fn).collect();

			if let Some(Object) = OutputOut.as_object_mut() {
				Object.insert("items".to_string(), json!(NormalizedItems));
			}

			NormalizedOutputs.push(OutputOut);
		}

		if let Some(Object) = CellOut.as_object_mut() {
			Object.insert("outputs".to_string(), json!(NormalizedOutputs));
		}

		NormalizedCells.push(CellOut);
	}

	if let Some(Object) = Out.as_object_mut() {
		Object.insert("cells".to_string(), json!(NormalizedCells));

		if !Object.contains_key("metadata") {
			Object.insert("metadata".to_string(), json!({}));
		}
	}

	Out
}

use serde_json::{Value, json};
