//! # CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Serializer::SerializerCellOf: serializer cell DTO mapper

use serde_json::{Value, json};

/// Converts a stored notebook cell into the ext-host `NotebookCellData` DTO
/// shape (`ExtHostNotebook$notebookToData` input): textual `source`,
/// `language`, numeric `cellKind`, outputs keyed by `outputId`/`items` and
/// `executionSummary` carried as `internalMetadata`.
pub(in super::super) fn Fn(Cell:&Value) -> Value {
	let Source = match Cell.get("source").or_else(|| Cell.get("value")) {
		Some(Value::Array(Lines)) => {
			Lines
				.iter()
				.map(|Each| Each.as_str().unwrap_or("").to_string())
				.collect::<Vec<String>>()
				.join("\n")
		},

		Some(Value::String(Text)) => Text.clone(),

		_ => String::new(),
	};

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

	let Mime = Cell.get("mime").and_then(Value::as_str).map(str::to_string);

	let Outputs:Vec<Value> = Cell
		.get("outputs")
		.and_then(Value::as_array)
		.map(|Outputs| {
			Outputs
				.iter()
				.map(|Output| {
					let mut Out = Output.clone();

					if let Some(Object) = Out.as_object_mut() {
						if !Object.contains_key("outputId") {
							if let Some(Id) = Object.remove("id") {
								Object.insert("outputId".to_string(), Id);
							}
						}
					}

					Out
				})
				.collect()
		})
		.unwrap_or_default();

	let Metadata = Cell.get("metadata").cloned().unwrap_or_else(|| json!({}));

	let InternalMetadata = Cell
		.get("internalMetadata")
		.or_else(|| Cell.get("executionSummary"))
		.cloned()
		.unwrap_or_else(|| json!({}));

	json!({
		"cellKind": CellKind,
		"internalMetadata": InternalMetadata,
		"language": Language,
		"metadata": Metadata,
		"mime": Mime,
		"outputs": Outputs,
		"source": Source,
	})
}
