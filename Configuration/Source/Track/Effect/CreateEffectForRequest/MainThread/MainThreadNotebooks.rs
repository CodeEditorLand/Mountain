//! # CreateEffectForRequest::MainThread::MainThreadNotebooks: stateful notebook family
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: true for the MainThread notebook methods
//!   (`tryCreateNotebook`, `tryOpenNotebook`, `trySaveNotebook`,
//!   `tryShowNotebookDocument`, the kernel lifecycle methods, the notebook
//!   execution methods, serializer and cell-status-bar provider
//!   registrations, and both notebook `postMessage` shapes).
//! - `CreateEffect<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for each claimed method, or returns `None`
//!   when the method is not in the set.
//! - `MUST` keep real state in
//!   `ApplicationState.Feature.MainThread.Notebooks`: documents (cells, dirty
//!   flag, version), editors, kernels, detection tasks, source-action
//!   providers, executions, variables, serializers, cell-status-bar
//!   providers and posted messages.
//! - `MUST` route to Sky where a channel exists: `tryCreateNotebook` returns
//!   a fresh `untitled` URI, `tryOpenNotebook` returns the canonical URI and
//!   registers the document, `trySaveNotebook` requests
//!   `sky://workspace/save`, and `tryShowNotebookDocument` emits
//!   `sky://editor/openDocument` and returns the minted editor id.
//! - `MUST` answer awaited calls with typed values: `tryCreateNotebook` and
//!   `tryOpenNotebook` return URI components, `tryShowNotebookDocument`
//!   returns an editor id, `trySaveNotebook` returns a boolean, and every
//!   notification returns `null` (not `false`).
//! - Refuses an empty kernel/execution handle by dropping the update
//!   (mechanism: `if` guards).
//!
//! ## Limits
//!
//! - Notebook execution output is recorded on the execution record; it is not
//!   projected back into the document's cells.
//! - No Sky notebook channel exists, so kernel/execution/renderer state stays
//!   in memory and is not forwarded to the renderer.
//! - Serializer and status-bar providers are registries only: the reverse
//!   `$dataToNotebook`/`$notebookToData`/`$provideNotebookCellStatusBarItems`
//!   calls are not issued from Mountain.

use serde_json::{Value, json};
use tauri::{Emitter, Runtime};

use crate::{
	Track::Effect::MappedEffectType::MappedEffect,
	dev_log,
};

/// Reads a handle-ish value (string, number or `{ external/value/path/id }`)
/// into its string form.
fn KeyText(Value:&Value) -> String {
	match Value {
		Value::String(Text) => Text.clone(),

		Value::Number(Number) => Number.to_string(),

		Value::Bool(Flag) => Flag.to_string(),

		Value::Object(Object) => Object
			.get("external")
			.or_else(|| Object.get("value"))
			.or_else(|| Object.get("path"))
			.or_else(|| Object.get("fsPath"))
			.or_else(|| Object.get("id"))
			.or_else(|| Object.get("handle"))
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string(),

		_ => String::new(),
	}
}

/// Reads the positional argument at `Index` as text.
fn KeyAt(Parameters:&Value, Index:usize) -> String {
	KeyText(&Parameters.get(Index).cloned().unwrap_or(Value::Null))
}

/// Reads the positional argument at `Index` as an owned value.
fn ValueAt(Parameters:&Value, Index:usize) -> Value {
	Parameters.get(Index).cloned().unwrap_or(Value::Null)
}

/// Current wall-clock time in milliseconds since the Unix epoch.
fn NowMillis() -> u64 {
	std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|Duration| Duration.as_millis() as u64)
		.unwrap_or(0)
}

/// Extracts the update array from a bare array or a `{ value: [...] }`
/// serializable-buffer envelope.
fn UpdatesOf(Raw:&Value) -> Vec<Value> {
	Raw
		.get("value")
		.and_then(Value::as_array)
		.cloned()
		.or_else(|| Raw.as_array().cloned())
		.unwrap_or_default()
}

/// Returns whether `MethodName` belongs to the notebook family.
pub fn Matches(MethodName:&str) -> bool {
	matches!(
		MethodName,
		"tryCreateNotebook"
			| "tryOpenNotebook"
			| "trySaveNotebook"
			| "tryShowNotebookDocument"
			| "addKernel"
			| "updateKernel"
			| "removeKernel"
			| "addKernelDetectionTask"
			| "removeKernelDetectionTask"
			| "addKernelSourceActionProvider"
			| "removeKernelSourceActionProvider"
			| "emitNotebookKernelSourceActionsChangeEvent"
			| "updateNotebookPriority"
			| "createExecution"
			| "updateExecution"
			| "completeExecution"
			| "createNotebookExecution"
			| "beginNotebookExecution"
			| "completeNotebookExecution"
			| "receiveVariable"
			| "variablesUpdated"
			| "MainThreadNotebookKernelsShape.postMessage"
			| "MainThreadNotebookRenderersShape.postMessage"
			| "registerNotebookSerializer"
			| "unregisterNotebookSerializer"
			| "registerNotebookCellStatusBarItemProvider"
			| "unregisterNotebookCellStatusBarItemProvider"
			| "emitCellStatusBarEvent"
	)
}

/// Builds the notebook effect for `MethodName`, or `None` when not matched.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		"tryCreateNotebook" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Notebooks;

				let Options = ValueAt(&Parameters, 0);

				let ViewType = Options
					.get("viewType")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				let Cells = Options
					.pointer("/content/cells")
					.and_then(Value::as_array)
					.cloned()
					.unwrap_or_default();

				let Metadata = Options
					.pointer("/content/metadata")
					.cloned()
					.unwrap_or_else(|| json!({}));

				let ID = State.NextDocumentID.Next();

				let Path = format!("/Untitled-{}.ipynb", ID);

				let URI = json!({ "path": Path, "scheme": "untitled" });

				State.Documents.Insert(
					Path.clone(),
					json!({
						"cells": Cells,
						"dirty": true,
						"metadata": Metadata,
						"uri": URI,
						"version": 1,
						"viewType": ViewType,
					}),
				);

				Ok(URI)
			})
		},

		"tryOpenNotebook" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Notebooks;

				let URI = ValueAt(&Parameters, 0);

				let Key = KeyText(&URI);

				if !Key.is_empty() && !State.Documents.Contains(&Key) {
					State.Documents.Insert(
						Key,
						json!({
							"cells": [],
							"dirty": false,
							"metadata": {},
							"uri": URI,
							"version": 1,
							"viewType": "",
						}),
					);
				}

				Ok(URI)
			})
		},

		"trySaveNotebook" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Notebooks;

				let URI = ValueAt(&Parameters, 0);

				let Key = KeyText(&URI);

				if !Key.is_empty() {
					State.Documents.Update(&Key, |Document| {
						if let Some(Object) = Document.as_object_mut() {
							Object.insert("dirty".to_string(), json!(false));

							let Version = Object
								.get("version")
								.and_then(Value::as_u64)
								.unwrap_or(0)
								+ 1;

							Object.insert("version".to_string(), json!(Version));

							Object.insert(
								"savedAt".to_string(),
								json!(NowMillis()),
							);
						}
					});
				}

				match crate::Environment::UserInterfaceProvider::SendUserInterfaceRequest(
					&run_time.Environment,

					"sky://workspace/save",

					URI,
				)
				.await
				{
					Ok(_) => Ok(json!(true)),

					Err(Error) => {
						dev_log!(
							"ipc",

							"warn: [trySaveNotebook] Sky did not answer \
							 ({:?}); returning false",
							Error
						);

						Ok(json!(false))
					},
				}
			})
		},

		"tryShowNotebookDocument" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Notebooks;

				let URI = ValueAt(&Parameters, 0);

				let Key = KeyText(&URI);

				let ViewType = KeyAt(&Parameters, 1);

				let Options = ValueAt(&Parameters, 2);

				let EditorID = format!("notebook-editor-{}", State.NextEditorID.Next());

				let Selections = Options
					.get("selections")
					.cloned()
					.unwrap_or_else(|| json!([]));

				State.Editors.Insert(
					EditorID.clone(),
					json!({
						"id": EditorID,
						"options": Options,
						"selections": Selections,
						"uri": URI,
						"viewColumn": Options.get("position").cloned().unwrap_or(Value::Null),
						"viewType": ViewType,
						"visible": true,
						"visibleRanges": [],
					}),
				);

				if !Key.is_empty() && !State.Documents.Contains(&Key) {
					State.Documents.Insert(
						Key,
						json!({
							"cells": [],
							"dirty": false,
							"metadata": {},
							"uri": URI,
							"version": 1,
							"viewType": ViewType,
						}),
					);
				}

				let _ = run_time.Environment.ApplicationHandle.emit(
					"sky://editor/openDocument",
					json!({
						"preserveFocus": Options
							.get("preserveFocus")
							.and_then(Value::as_bool)
							.unwrap_or(false),
						"uri": URI,
						"viewColumn": Options.get("position").cloned().unwrap_or(Value::Null),
					}),
				);

				Ok(json!(EditorID))
			})
		},

		"addKernel" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Notebooks;

				let Handle = KeyAt(&Parameters, 0);

				let Data = ValueAt(&Parameters, 1);

				if !Handle.is_empty() {
					let mut Entry = Data;

					if let Some(Object) = Entry.as_object_mut() {
						Object.insert("handle".to_string(), json!(Handle));

						Object.insert(
							"registeredAt".to_string(),
							json!(NowMillis()),
						);
					}

					State.Kernels.Insert(Handle, Entry);
				}

				Ok(json!(null))
			})
		},

		"updateKernel" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Notebooks;

				let Handle = KeyAt(&Parameters, 0);

				let Data = ValueAt(&Parameters, 1);

				if !Handle.is_empty() {
					if State.Kernels.Contains(&Handle) {
						State.Kernels.Merge(Handle, Data);
					} else {
						State.Kernels.Insert(Handle, Data);
					}
				}

				Ok(json!(null))
			})
		},

		"removeKernel" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Notebooks;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State.Kernels.Remove(&Handle);

					State.KernelMessages.Remove(&Handle);

					State.KernelSourceActions.Remove(&Handle);
				}

				Ok(json!(null))
			})
		},

		"addKernelDetectionTask" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Notebooks;

				let Handle = KeyAt(&Parameters, 0);

				let ViewType = KeyAt(&Parameters, 1);

				if !Handle.is_empty() {
					State.KernelDetectionTasks.Insert(
						Handle.clone(),
						json!({ "handle": Handle, "viewType": ViewType }),
					);
				}

				Ok(json!(null))
			})
		},

		"removeKernelDetectionTask" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Notebooks;

				let Handle = KeyAt(&Parameters, 0);

				State.KernelDetectionTasks.Remove(&Handle);

				Ok(json!(null))
			})
		},

		"addKernelSourceActionProvider" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Notebooks;

				let Handle = KeyAt(&Parameters, 0);

				let ProviderHandle = KeyAt(&Parameters, 1);

				let ViewType = KeyAt(&Parameters, 2);

				if !Handle.is_empty() {
					State.KernelSourceActionProviders.Insert(
						Handle.clone(),
						json!({
							"eventHandle": ProviderHandle,
							"handle": Handle,
							"viewType": ViewType,
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"removeKernelSourceActionProvider" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Notebooks;

				let Handle = KeyAt(&Parameters, 0);

				let ProviderHandle = KeyAt(&Parameters, 1);

				State.KernelSourceActionProviders.Remove(&Handle);

				State.KernelSourceActionProviders.Remove(&ProviderHandle);

				State.KernelSourceActions.Remove(&ProviderHandle);

				Ok(json!(null))
			})
		},

		"emitNotebookKernelSourceActionsChangeEvent" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Notebooks;

				let EventHandle = KeyAt(&Parameters, 0);

				if !EventHandle.is_empty() {
					State.KernelSourceActions.Increment(EventHandle);
				}

				Ok(json!(null))
			})
		},

		"updateNotebookPriority" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Notebooks;

				let Handle = KeyAt(&Parameters, 0);

				let NotebookURI = KeyText(&ValueAt(&Parameters, 1));

				let Priority = ValueAt(&Parameters, 2);

				if !Handle.is_empty() {
					State.Kernels.UpdateEntry(&Handle, |Kernel| {
						let Affinities = Kernel
							.entry("affinities".to_string())
							.or_insert_with(|| json!({}));

						if let Some(Object) = Affinities.as_object_mut() {
							Object.insert(NotebookURI.clone(), Priority.clone());
						}
					});
				}

				Ok(json!(null))
			})
		},

		"createExecution" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Notebooks;

				let Handle = KeyAt(&Parameters, 0);

				let ControllerID = KeyAt(&Parameters, 1);

				let URI = ValueAt(&Parameters, 2);

				let CellHandle = KeyAt(&Parameters, 3);

				if !Handle.is_empty() {
					State.Executions.Insert(
						Handle.clone(),
						json!({
							"cellHandle": CellHandle,
							"controllerId": ControllerID,
							"handle": Handle,
							"outputItems": {},
							"outputs": {},
							"state": "init",
							"updates": [],
							"uri": URI,
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"updateExecution" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Notebooks;

				let Handle = KeyAt(&Parameters, 0);

				let Updates = UpdatesOf(&ValueAt(&Parameters, 1));

				if !Handle.is_empty() && !Updates.is_empty() {
					State.Executions.UpdateEntry(&Handle, |Execution| {
						for Update in &Updates {
							let EditType = Update
								.get("editType")
								.and_then(Value::as_u64)
								.unwrap_or(0);

							match EditType {
								1 => {
									let CellHandle = KeyText(
										Update
											.get("cellHandle")
											.unwrap_or(&Value::Null),
									);

									let Append = Update
										.get("append")
										.and_then(Value::as_bool)
										.unwrap_or(false);

									let Outputs = Update
										.get("outputs")
										.cloned()
										.unwrap_or_else(|| json!([]));

									let Slots = Execution
										.entry("outputs".to_string())
										.or_insert_with(|| json!({}));

									if let Some(Object) = Slots.as_object_mut() {
										if Append {
											let Slot = Object
												.entry(CellHandle.clone())
												.or_insert_with(|| json!([]));

											if !Slot.is_array() {
												*Slot = json!([]);
											}

											if let (Some(Target), Some(Source)) = (
												Slot.as_array_mut(),
												Outputs.as_array(),
											) {
												Target.extend(
													Source.iter().cloned(),
												);
											}
										} else {
											Object.insert(
												CellHandle,
												Outputs,
											);
										}
									}
								},

								2 => {
									let OutputID = KeyText(
										Update
											.get("outputId")
											.unwrap_or(&Value::Null),
									);

									let Append = Update
										.get("append")
										.and_then(Value::as_bool)
										.unwrap_or(false);

									let Items = Update
										.get("items")
										.cloned()
										.unwrap_or_else(|| json!([]));

									let Slots = Execution
										.entry("outputItems".to_string())
										.or_insert_with(|| json!({}));

									if let Some(Object) = Slots.as_object_mut() {
										if Append {
											let Slot = Object
												.entry(OutputID.clone())
												.or_insert_with(|| json!([]));

											if !Slot.is_array() {
												*Slot = json!([]);
											}

											if let (Some(Target), Some(Source)) = (
												Slot.as_array_mut(),
												Items.as_array(),
											) {
												Target.extend(
													Source.iter().cloned(),
												);
											}
										} else {
											Object.insert(OutputID, Items);
										}
									}
								},

								3 => {
									let StateSlot = Execution
										.entry("executionState".to_string())
										.or_insert_with(|| json!({}));

									if let Some(Object) =
										StateSlot.as_object_mut()
									{
										if let Some(Source) =
											Update.as_object()
										{
											for (Name, Value_) in Source {
												if Name == "editType" {
													continue;
												}

												Object.insert(
													Name.clone(),
													Value_.clone(),
												);
											}
										}
									}

									if Update.get("runStartTime").is_some() {
										Execution.insert(
											"state".to_string(),
											json!("started"),
										);
									}
								},

								_ => {},
							}

							let Stored = Execution
								.entry("updates".to_string())
								.or_insert_with(|| json!([]));

							if let Some(Array) = Stored.as_array_mut() {
								Array.push(Update.clone());
							}
						}
					});
				}

				Ok(json!(null))
			})
		},

		"completeExecution" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Notebooks;

				let Handle = KeyAt(&Parameters, 0);

				let Raw = ValueAt(&Parameters, 1);

				let Completion = Raw
					.get("value")
					.cloned()
					.unwrap_or(Raw);

				if !Handle.is_empty() {
					State.Executions.UpdateEntry(&Handle, |Execution| {
						if let Some(Object) = Completion.as_object() {
							for (Name, Value_) in Object {
								Execution.insert(Name.clone(), Value_.clone());
							}
						}

						Execution
							.insert("state".to_string(), json!("completed"));

						Execution.insert(
							"completedAt".to_string(),
							json!(NowMillis()),
						);
					});
				}

				Ok(json!(null))
			})
		},

		"createNotebookExecution" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Notebooks;

				let Handle = KeyAt(&Parameters, 0);

				let ControllerID = KeyAt(&Parameters, 1);

				let URI = ValueAt(&Parameters, 2);

				if !Handle.is_empty() {
					State.NotebookExecutions.Insert(
						Handle.clone(),
						json!({
							"controllerId": ControllerID,
							"handle": Handle,
							"state": "init",
							"uri": URI,
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"beginNotebookExecution" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Notebooks;

				let Handle = KeyAt(&Parameters, 0);

				State.NotebookExecutions.UpdateEntry(&Handle, |Execution| {
					Execution.insert("state".to_string(), json!("started"));

					Execution
						.insert("startedAt".to_string(), json!(NowMillis()));
				});

				Ok(json!(null))
			})
		},

		"completeNotebookExecution" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Notebooks;

				let Handle = KeyAt(&Parameters, 0);

				State.NotebookExecutions.UpdateEntry(&Handle, |Execution| {
					Execution.insert("state".to_string(), json!("completed"));

					Execution.insert(
						"completedAt".to_string(),
						json!(NowMillis()),
					);
				});

				Ok(json!(null))
			})
		},

		"receiveVariable" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Notebooks;

				let RequestID = KeyAt(&Parameters, 0);

				let Variable = ValueAt(&Parameters, 1);

				if !RequestID.is_empty() {
					State.Variables.Append(RequestID, Variable);
				}

				Ok(json!(null))
			})
		},

		"variablesUpdated" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Notebooks;

				let Key = KeyText(&ValueAt(&Parameters, 0));

				if !Key.is_empty() {
					State.Documents.Update(&Key, |Document| {
						if let Some(Object) = Document.as_object_mut() {
							Object.insert(
								"variablesUpdatedAt".to_string(),
								json!(NowMillis()),
							);
						}
					});
				}

				Ok(json!(null))
			})
		},

		"MainThreadNotebookKernelsShape.postMessage" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Notebooks;

				let Handle = KeyAt(&Parameters, 0);

				let EditorID = KeyAt(&Parameters, 1);

				let Message = ValueAt(&Parameters, 2);

				if !Handle.is_empty() {
					State.KernelMessages.Append(
						Handle,
						json!({ "editorId": EditorID, "message": Message }),
					);
				}

				Ok(json!(null))
			})
		},

		"MainThreadNotebookRenderersShape.postMessage" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Notebooks;

				let Handle = KeyAt(&Parameters, 0);

				let Message = ValueAt(&Parameters, 1);

				if !Handle.is_empty() {
					State.RendererMessages.Append(Handle, Message);
				}

				Ok(json!(null))
			})
		},

		"registerNotebookSerializer" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Notebooks;

				let Handle = KeyAt(&Parameters, 0);

				let ViewType = KeyAt(&Parameters, 2);

				if !Handle.is_empty() {
					State.Serializers.Insert(
						Handle.clone(),
						json!({
							"data": ValueAt(&Parameters, 1),
							"handle": Handle,
							"options": ValueAt(&Parameters, 3),
							"registration": ValueAt(&Parameters, 4),
							"viewType": ViewType,
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"unregisterNotebookSerializer" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Notebooks;

				State.Serializers.Remove(&KeyAt(&Parameters, 0));

				Ok(json!(null))
			})
		},

		"registerNotebookCellStatusBarItemProvider" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Notebooks;

				let Handle = KeyAt(&Parameters, 0);

				let EventHandle = KeyAt(&Parameters, 1);

				let NotebookType = KeyAt(&Parameters, 2);

				if !Handle.is_empty() {
					State.CellStatusBarProviders.Insert(
						Handle.clone(),
						json!({
							"eventHandle": EventHandle,
							"handle": Handle,
							"notebookType": NotebookType,
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"unregisterNotebookCellStatusBarItemProvider" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Notebooks;

				let Handle = KeyAt(&Parameters, 0);

				let EventHandle = KeyAt(&Parameters, 1);

				State.CellStatusBarProviders.Remove(&Handle);

				State.CellStatusBarProviders.Remove(&EventHandle);

				State.CellStatusBarEvents.Remove(&EventHandle);

				Ok(json!(null))
			})
		},

		"emitCellStatusBarEvent" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Notebooks;

				let EventHandle = KeyAt(&Parameters, 0);

				if !EventHandle.is_empty() {
					State.CellStatusBarEvents.Increment(EventHandle);
				}

				Ok(json!(null))
			})
		},

		_ => None,
	}
}
