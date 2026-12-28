//! # CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Execution::ProjectExecution: execution output projector

/// Projects one execution's accumulated outputs (`IncludeOutputs`) and/or
/// execution state (`IncludeExecutionState`) into the stored notebook
/// document. A missing document is created as a minimal synthetic document so
/// a `createExecution` for an unknown document still projects its later
/// updates; the synthetic document's cells are appended on demand for the
/// execution's cell handle. Returns the `NotebookCellsChangeType` raw events
/// (`kind` 8/9/12) for Sky.
///
/// Async so the document insert/update await the notebook registry actor under
/// `ReactorMainThread`; the reads that follow (the synthetic flag and the
/// projected cells) therefore observe the writes. The default build awaits
/// nothing and calls the synchronous registry methods unchanged.
pub(in super::super) async fn Fn(
	State:&NotebookState,

	Execution:&Value,

	IncludeOutputs:bool,

	IncludeExecutionState:bool,
) -> Vec<Value> {

	let NotebookKey = KeyText(Execution.get("uri").unwrap_or(&Value::Null));

	if NotebookKey.is_empty() {
		return Vec::new();
	}

	let Outputs = if IncludeOutputs {
		Execution
			.get("outputs")
			.and_then(Value::as_object)
			.cloned()
			.unwrap_or_default()
	} else {
		serde_json::Map::new()
	};

	let OutputItems = if IncludeOutputs {
		Execution
			.get("outputItems")
			.and_then(Value::as_object)
			.cloned()
			.unwrap_or_default()
	} else {
		serde_json::Map::new()
	};

	let ExecutionState = if IncludeExecutionState {
		Execution
			.get("executionState")
			.and_then(Value::as_object)
			.cloned()
			.unwrap_or_default()
	} else {
		serde_json::Map::new()
	};

	if Outputs.is_empty() && OutputItems.is_empty() && ExecutionState.is_empty()

	{
		return Vec::new();
	}

	if !State.Documents.Contains(&NotebookKey) {
		let URI =
			Execution.get("uri").cloned().unwrap_or_else(|| json!(NotebookKey));

		crate::MainThreadWrite!(
			State.Documents,

			Insert(
				NotebookKey.clone(),

				json!({
					"cells": [],
					"dirty": false,
					"metadata": {},
					"state": "opened",
					"synthetic": true,
					"uri": URI,
					"version": 1,
					"viewType": "",
				}),
			)
		);
	}

	let Synthetic = State
		.Documents
		.Get(&NotebookKey)
		.and_then(|Document| Document.get("synthetic").and_then(Value::as_bool))
		.unwrap_or(false);

	let CellHandle =
		KeyText(Execution.get("cellHandle").unwrap_or(&Value::Null));

	// The reactor command closure must own its captures, so it builds the raw
	// events in a local vector and hands them back through this shared sink.
	let RawEventsSink =
		std::sync::Arc::new(std::sync::Mutex::new(Vec::<Value>::new()));

	let RawEventsForUpdate = std::sync::Arc::clone(&RawEventsSink);

	crate::MainThreadWrite!(
		State.Documents,

		UpdateEntry(&NotebookKey, move |Document| {
			let mut RawEvents:Vec<Value> = Vec::new();

			let Some(Cells) =
				Document.get_mut("cells").and_then(Value::as_array_mut)

			else {
				return;
			};

			let EnsureCell = |Cells:&mut Vec<Value>,
			                  Handle:&str|
			 -> Option<usize> {
				if let Some(Index) = super::super::Cell::CellIndexForHandle::Fn(
					Cells.as_slice(),

					Handle,
				) {
					return Some(Index);
				}

				if !Synthetic {
					return None;
				}

				Cells.push(json!({
					"handle": match Handle.parse::<u64>() {
						Ok(Number) => json!(Number),

						Err(_) => json!(Handle),
					},
					"outputs": [],
				}));

				Some(Cells.len() - 1)
			};

			for (Handle, CellOutputs) in &Outputs {
				let Some(Index) = EnsureCell(Cells, Handle) else {
					continue;
				};

				if let Some(Cell) =
					Cells.get_mut(Index).and_then(Value::as_object_mut)

				{
					Cell.insert("outputs".to_string(), CellOutputs.clone());
				}

				RawEvents.push(json!({
					"append": false,
					"index": Index,
					"kind": 8,
					"outputs": CellOutputs,
				}));
			}

			for (OutputID, Items) in &OutputItems {
				for (Index, Cell) in Cells.iter_mut().enumerate() {
					let Some(Object) = Cell.as_object_mut() else {
						continue;
					};

					let Some(OutputList) =
						Object.get_mut("outputs").and_then(Value::as_array_mut)

					else {
						continue;
					};

					let mut Matched = false;

					for Output in OutputList.iter_mut() {
						let Matches = Output
							.get("outputId")
							.or_else(|| Output.get("id"))
							.and_then(Value::as_str)
							.map(|ID| ID == OutputID.as_str())
							.unwrap_or(false);

						if Matches {
							if let Some(OutputObject) = Output.as_object_mut() {
								OutputObject
									.insert("items".to_string(), Items.clone());
							}

							Matched = true;
						}
					}

					if Matched {
						RawEvents.push(json!({
							"append": false,
							"index": Index,
							"kind": 9,
							"outputId": OutputID,
							"outputItems": Items,
						}));
					}
				}
			}

			if !ExecutionState.is_empty() {
				if let Some(Index) = EnsureCell(Cells, &CellHandle) {
					if let Some(Cell) =
						Cells.get_mut(Index).and_then(Value::as_object_mut)

					{
						let mut Summary = Cell
							.get("executionSummary")
							.cloned()
							.unwrap_or_else(|| json!({}));

						if !Summary.is_object() {
							Summary = json!({});
						}

						if let Some(Object) = Summary.as_object_mut() {
							for (Name, Value_) in &ExecutionState {
								Object.insert(Name.clone(), Value_.clone());
							}
						}

						Cell.insert(
							"executionSummary".to_string(),

							Summary.clone(),
						);

						RawEvents.push(json!({
							"index": Index,
							"internalMetadata": (match Cell
							.get_mut("internalMetadata")
							.and_then(Value::as_object_mut)
						{
							Some(Internal) => {
								for (Name, Value_) in &ExecutionState {
									Internal.insert(Name.clone(), Value_.clone());
								}

								Value::Object(Internal.clone())
							},

							None => Summary,
						}),
							"kind": 12,
						}));
					}
				}
			}

			Document.insert("dirty".to_string(), json!(true));

			Document.insert("state".to_string(), json!("edited"));

			let Version =
				Document.get("version").and_then(Value::as_u64).unwrap_or(1)

					+ 1;

			Document.insert("version".to_string(), json!(Version));

			*RawEventsForUpdate
				.lock()
				.unwrap_or_else(Hosted::Poison::Recover::Fn) = RawEvents;
		})
	);

	RawEventsSink.lock().unwrap_or_else(Hosted::Poison::Recover::Fn).clone()
}

use serde_json::{Value, json};

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::NotebookState::Struct as NotebookState;

use super::super::super::super::Utilities::KeyText::Fn as KeyText;
