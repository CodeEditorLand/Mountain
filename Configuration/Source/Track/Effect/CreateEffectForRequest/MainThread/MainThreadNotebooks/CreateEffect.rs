//! # CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::CreateEffect: notebook effect constructor

/// Builds the notebook effect for `MethodName`, or `None` when not matched.
pub fn Fn<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		"tryCreateNotebook" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Notebooks;

				let Options = ValueAt(&Parameters, 0);

				let ViewType = Options
					.get("viewType")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				let RawCells = Options
					.pointer("/content/cells")
					.and_then(Value::as_array)
					.cloned()
					.unwrap_or_default();

				let Cells = super::Serializer::NormalizeNotebookData::Fn(
					&json!({ "cells": RawCells }),
				)
				.get("cells")
				.cloned()
				.unwrap_or_else(|| json!([]));

				let Metadata = Options
					.pointer("/content/metadata")
					.cloned()
					.unwrap_or_else(|| json!({}));

				let ID = crate::MainThreadNext!(State.NextDocumentID);

				let Path = format!("/Untitled-{}.ipynb", ID);

				let URI = json!({ "path": Path, "scheme": "untitled" });

				crate::MainThreadWrite!(
					State.Documents,
					Insert(
						Path.clone(),
						json!({
							"cells": Cells,
							"dirty": true,
							"metadata": Metadata,
							"state": "opened",
							"uri": URI,
							"version": 1,
							"viewType": ViewType,
						}),
					)
				);

				// Announce the new untitled document to the ext host so
				// `onDidOpenNotebookDocument` fires there.
				super::Transport::NotifyExtHost::Fn(
					"ExtHostNotebook$acceptDocumentAndEditorsDelta",
					json!({
						"value": {
							"addedDocuments": [super::Document::NotebookModelAddData::Fn(
								&State
									.Documents
									.Get(&Path)
									.unwrap_or(Value::Null),

								&URI,

								&Path,
							)],
						},
					}),
				)
				.await;

				let _ = crate::IPC::SkyEmit::LogSkyEmit(
					&run_time.Environment.ApplicationHandle,
					SkyEvent::Enum::NotebookOpened.AsStr(),
					json!({
						"cells": Cells,
						"metadata": Metadata,
						"uri": URI,
						"viewType": ViewType,
					}),
				);

				super::Document::ProvideCellStatusBar::Fn(
					&run_time, &Path, &URI, &ViewType,
				)
				.await;

				Ok(URI)
			})
		},

		"tryOpenNotebook" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Notebooks;

				let URI = ValueAt(&Parameters, 0);

				let Key = KeyText(&URI);

				let mut Added = false;

				if !Key.is_empty() && !State.Documents.Contains(&Key) {
					crate::MainThreadWrite!(
						State.Documents,
						Insert(
							Key.clone(),
							json!({
								"cells": [],
								"dirty": false,
								"metadata": {},
								"state": "opened",
								"uri": URI,
								"version": 1,
								"viewType": "",
							}),
						)
					);

					Added = true;
				}

				if Added {
					// Deserialize the file bytes through the registered
					// serializer before announcing the document, so the
					// ext-host `addedDocuments` already carries cells.
					let ViewType = State
						.Documents
						.Get(&Key)
						.and_then(|Document| {
							Document
								.get("viewType")
								.and_then(Value::as_str)
								.map(str::to_string)
						})
						.unwrap_or_default();

					let _ = super::Document::HydrateNotebook::Fn(
						&run_time, &Key, &URI, &ViewType,
					)
					.await;

					let Document =
						State.Documents.Get(&Key).unwrap_or(Value::Null);

					let ViewType = Document
						.get("viewType")
						.and_then(Value::as_str)
						.unwrap_or("")
						.to_string();

					super::Transport::NotifyExtHost::Fn(
						"ExtHostNotebook$acceptDocumentAndEditorsDelta",
						json!({
							"value": {
								"addedDocuments": [super::Document::NotebookModelAddData::Fn(
									&Document,

									&URI,

									&Key,
								)],
							},
						}),
					)
					.await;

					let _ = crate::IPC::SkyEmit::LogSkyEmit(
						&run_time.Environment.ApplicationHandle,
						SkyEvent::Enum::NotebookOpened.AsStr(),
						json!({
							"cells": Document.get("cells").cloned().unwrap_or_else(|| json!([])),
							"metadata": Document.get("metadata").cloned().unwrap_or_else(|| json!({})),
							"uri": URI,
							"viewType": ViewType,
						}),
					);

					super::Document::ProvideCellStatusBar::Fn(
						&run_time, &Key, &URI, &ViewType,
					)
					.await;
				}

				Ok(URI)
			})
		},

		"trySaveNotebook" => {
			effect!(run_time, {
				let URI = ValueAt(&Parameters, 0);

				super::Document::SaveNotebook::Fn(&run_time, &URI)
					.await
					.map(|Saved| json!(Saved))
			})
		},

		"tryShowNotebookDocument" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Notebooks;

				let URI = ValueAt(&Parameters, 0);

				let Key = KeyText(&URI);

				let ViewType = KeyAt(&Parameters, 1);

				let Options = ValueAt(&Parameters, 2);

				let EditorID = format!(
					"notebook-editor-{}",
					crate::MainThreadNext!(State.NextEditorID)
				);

				let Selections = Options
					.get("selections")
					.cloned()
					.unwrap_or_else(|| json!([]));

				crate::MainThreadWrite!(
					State.Editors,
					Insert(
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
					)
				);

				let mut AddedDocument = false;

				if !Key.is_empty() && !State.Documents.Contains(&Key) {
					crate::MainThreadWrite!(
						State.Documents,
						Insert(
							Key.clone(),
							json!({
								"cells": [],
								"dirty": false,
								"metadata": {},
								"state": "opened",
								"uri": URI,
								"version": 1,
								"viewType": ViewType,
							}),
						)
					);

					AddedDocument = true;
				}

				// Deserialize the notebook bytes before announcing a newly
				// created document so its `addedDocuments` cells are populated.
				if AddedDocument {
					let _ = super::Document::HydrateNotebook::Fn(
						&run_time, &Key, &URI, &ViewType,
					)
					.await;
				}

				// Announce the editor (and, when newly created, its document)
				// to the ext host so `onDidChangeActiveNotebookEditor` and
				// `onDidChangeVisibleNotebookEditors` fire there.
				{
					let mut Delta = json!({
						"addedEditors": [{
							"documentUri": URI,
							"id": EditorID,
							"selections": Selections,
							"viewColumn": Options
								.get("position")
								.cloned()
								.unwrap_or(Value::Null),
							"viewType": ViewType,
							"visibleRanges": [],
						}],
						"newActiveEditor": EditorID,
						"visibleEditors": [EditorID],
					});

					if AddedDocument {
						if let Some(Object) = Delta.as_object_mut() {
							Object.insert(
								"addedDocuments".to_string(),
								json!([
									super::Document::NotebookModelAddData::Fn(
										&State
											.Documents
											.Get(&Key)
											.unwrap_or(Value::Null),
										&URI,
										&Key,
									)
								]),
							);
						}
					}

					super::Transport::NotifyExtHost::Fn(
						"ExtHostNotebook$acceptDocumentAndEditorsDelta",
						json!({ "value": Delta }),
					)
					.await;

					// Mirror the editor's numeric view column to the ext host
					// (`ViewColumn.to` accepts only a non-negative group
					// index); a non-numeric position keeps the default group.
					let ViewColumn = Options
						.get("position")
						.and_then(Value::as_u64)
						.unwrap_or(0);

					let mut ViewColumns = serde_json::Map::new();

					ViewColumns.insert(EditorID.clone(), json!(ViewColumn));

					super::Transport::NotifyExtHost::Fn(
						"ExtHostNotebookEditors$acceptEditorViewColumns",
						json!(ViewColumns),
					)
					.await;
				}

				// Mirror the stored editor's properties to Sky so its
				// `InstallNotebooks` forwards `acceptEditorPropertiesChanged`
				// (state machine: NotebookEditorOpened -> PropertiesChanged ->
				// Notified).
				super::Transport::EmitNotebookEditorProperties::Fn(
					&run_time,
					&EditorID,
					&URI,
					&ViewType,
					&State.Editors.Get(&EditorID).unwrap_or(Value::Null),
				);

				if AddedDocument {
					let Document =
						State.Documents.Get(&Key).unwrap_or(Value::Null);

					let _ = crate::IPC::SkyEmit::LogSkyEmit(
						&run_time.Environment.ApplicationHandle,
						SkyEvent::Enum::NotebookOpened.AsStr(),
						json!({
							"cells": Document.get("cells").cloned().unwrap_or_else(|| json!([])),
							"metadata": Document.get("metadata").cloned().unwrap_or_else(|| json!({})),
							"uri": URI,
							"viewType": ViewType,
						}),
					);
				}

				super::Document::ProvideCellStatusBar::Fn(
					&run_time, &Key, &URI, &ViewType,
				)
				.await;

				let _ = crate::IPC::SkyEmit::LogSkyEmit(
					&run_time.Environment.ApplicationHandle,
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
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Notebooks;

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

					let mut Payload = Entry.clone();

					if let Some(Object) = Payload.as_object_mut() {
						Object.insert("handle".to_string(), json!(Handle));
					} else {
						Payload = json!({ "handle": Handle });
					}

					crate::MainThreadWrite!(
						State.Kernels,
						Insert(Handle, Entry)
					);

					// KernelRegistered: let Sky register the workbench
					// `INotebookKernelService` kernel with this metadata.
					let _ = crate::IPC::SkyEmit::LogSkyEmit(
						&run_time.Environment.ApplicationHandle,
						SkyEvent::Enum::NotebookKernelRegistered.AsStr(),
						Payload,
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadNotebooks",
					),
				)
			})
		},

		"updateKernel" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Notebooks;

				let Handle = KeyAt(&Parameters, 0);

				let Data = ValueAt(&Parameters, 1);

				if !Handle.is_empty() {
					if State.Kernels.Contains(&Handle) {
						crate::MainThreadWrite!(
							State.Kernels,
							Merge(Handle.clone(), Data)
						);
					} else {
						crate::MainThreadWrite!(
							State.Kernels,
							Insert(Handle.clone(), Data)
						);
					}

					if let Some(Kernel) = State.Kernels.Get(&Handle) {
						let mut Payload = Kernel;

						if let Some(Object) = Payload.as_object_mut() {
							Object.insert("handle".to_string(), json!(Handle));
						} else {
							Payload = json!({ "handle": Handle });
						}

						// KernelRegistered -> metadata update: Sky merges
						// the partial kernel DTO into the workbench kernel
						// and fires its `onDidChange` event.
						let _ = crate::IPC::SkyEmit::LogSkyEmit(
							&run_time.Environment.ApplicationHandle,
							SkyEvent::Enum::NotebookKernelUpdated.AsStr(),
							Payload,
						);
					}
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadNotebooks",
					),
				)
			})
		},

		"removeKernel" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Notebooks;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					let ControllerID = State
						.Kernels
						.Get(&Handle)
						.and_then(|Kernel| {
							Kernel
								.get("id")
								.and_then(Value::as_str)
								.map(str::to_string)
						})
						.unwrap_or_default();

					crate::MainThreadWrite!(State.Kernels, Remove(&Handle));

					crate::MainThreadWrite!(
						State.KernelMessages,
						Remove(&Handle)
					);

					crate::MainThreadWrite!(
						State.KernelSourceActions,
						Remove(&Handle)
					);

					// Drop the disposed kernel's executions so cell and
					// notebook execution state does not outlive it.
					if !ControllerID.is_empty() {
						for Key in State.Executions.Keys() {
							let Belongs = State
								.Executions
								.Get(&Key)
								.and_then(|Execution| {
									Execution
										.get("controllerID")
										.and_then(Value::as_str)
										.map(|Owner| {
											Owner == ControllerID.as_str()
										})
								})
								.unwrap_or(false);

							if Belongs {
								crate::MainThreadWrite!(
									State.Executions,
									Remove(&Key)
								);
							}
						}

						for Key in State.NotebookExecutions.Keys() {
							let Belongs = State
								.NotebookExecutions
								.Get(&Key)
								.and_then(|Execution| {
									Execution
										.get("controllerID")
										.and_then(Value::as_str)
										.map(|Owner| {
											Owner == ControllerID.as_str()
										})
								})
								.unwrap_or(false);

							if Belongs {
								crate::MainThreadWrite!(
									State.NotebookExecutions,
									Remove(&Key)
								);
							}
						}
					}

					// KernelRemoved: Sky disposes the workbench kernel
					// registration (and clears any selection bound to it).
					let _ = crate::IPC::SkyEmit::LogSkyEmit(
						&run_time.Environment.ApplicationHandle,
						SkyEvent::Enum::NotebookKernelRemoved.AsStr(),
						json!({ "handle": Handle }),
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadNotebooks",
					),
				)
			})
		},

		"addKernelDetectionTask" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Notebooks;

				let Handle = KeyAt(&Parameters, 0);

				let ViewType = KeyAt(&Parameters, 1);

				if !Handle.is_empty() {
					crate::MainThreadWrite!(
						State.KernelDetectionTasks,
						Insert(
							Handle.clone(),
							json!({ "handle": Handle, "viewType": ViewType }),
						)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadNotebooks",
					),
				)
			})
		},

		"removeKernelDetectionTask" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Notebooks;

				let Handle = KeyAt(&Parameters, 0);

				crate::MainThreadWrite!(
					State.KernelDetectionTasks,
					Remove(&Handle)
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadNotebooks",
					),
				)
			})
		},

		"addKernelSourceActionProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Notebooks;

				let Handle = KeyAt(&Parameters, 0);

				let ProviderHandle = KeyAt(&Parameters, 1);

				let ViewType = KeyAt(&Parameters, 2);

				if !Handle.is_empty() {
					crate::MainThreadWrite!(
						State.KernelSourceActionProviders,
						Insert(
							Handle.clone(),
							json!({
								"eventHandle": ProviderHandle,
								"handle": Handle,
								"viewType": ViewType,
							}),
						)
					);

					// Pull the provider's initial source actions through the
					// ext host so Sky can render them without an extra round
					// trip.
					let _ = super::Kernel::PullKernelSourceActions::Fn(
						&run_time, &Handle,
					)
					.await;
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadNotebooks",
					),
				)
			})
		},

		"removeKernelSourceActionProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Notebooks;

				let Handle = KeyAt(&Parameters, 0);

				let ProviderHandle = KeyAt(&Parameters, 1);

				crate::MainThreadWrite!(
					State.KernelSourceActionProviders,
					Remove(&Handle)
				);

				crate::MainThreadWrite!(
					State.KernelSourceActionProviders,
					Remove(&ProviderHandle)
				);

				crate::MainThreadWrite!(
					State.KernelSourceActions,
					Remove(&ProviderHandle)
				);

				crate::MainThreadWrite!(
					State.KernelSourceActions,
					Remove(&Handle)
				);

				crate::MainThreadWrite!(
					State.KernelSourceActions,
					Remove(&format!("events:{}", ProviderHandle))
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadNotebooks",
					),
				)
			})
		},

		"emitNotebookKernelSourceActionsChangeEvent" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Notebooks;

				let EventHandle = KeyAt(&Parameters, 0);

				if !EventHandle.is_empty() {
					crate::MainThreadWrite!(
						State.KernelSourceActions,
						Increment(format!("events:{}", EventHandle))
					);

					let Providers:Vec<String> = State
						.KernelSourceActionProviders
						.Keys()
						.into_iter()
						.filter(|Key| {
							Key == &EventHandle
								|| State
									.KernelSourceActionProviders
									.Get(Key)
									.map(|Entry| {
										Entry
											.get("eventHandle")
											.and_then(Value::as_str)
											.map(|Each| Each == EventHandle)
											.unwrap_or(false)
									})
									.unwrap_or(false)
						})
						.collect();

					if Providers.is_empty() {
						let _ = super::Kernel::PullKernelSourceActions::Fn(
							&run_time,
							&EventHandle,
						)
						.await;
					} else {
						for Provider in Providers {
							let _ = super::Kernel::PullKernelSourceActions::Fn(
								&run_time, &Provider,
							)
							.await;
						}
					}
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadNotebooks",
					),
				)
			})
		},

		"updateNotebookPriority" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Notebooks;

				let Handle = KeyAt(&Parameters, 0);

				let NotebookValue = ValueAt(&Parameters, 1);

				let NotebookURI = KeyText(&NotebookValue);

				let Priority = ValueAt(&Parameters, 2);

				if !Handle.is_empty() {
					// The reactor command closure owns its captures; the
					// affinity event below still needs `Priority`.
					let NotebookURIForUpdate = NotebookURI.clone();

					let PriorityForUpdate = Priority.clone();

					let Updated = crate::MainThreadWrite!(
						State.Kernels,
						UpdateEntry(&Handle, move |Kernel| {
							let Affinities = Kernel
								.entry("affinities".to_string())
								.or_insert_with(|| json!({}));

							if let Some(Object) = Affinities.as_object_mut() {
								Object.insert(
									NotebookURIForUpdate.clone(),
									PriorityForUpdate.clone(),
								);
							}
						})
					);

					if Updated {
						// Kernel affinity: Sky applies the preference through
						// `INotebookKernelService.
						// updateKernelNotebookAffinity`.
						let _ = crate::IPC::SkyEmit::LogSkyEmit(
							&run_time.Environment.ApplicationHandle,
							SkyEvent::Enum::NotebookKernelAffinity.AsStr(),
							json!({
								"handle": Handle,
								"priority": Priority,
								"uri": NotebookValue,
							}),
						);
					}
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadNotebooks",
					),
				)
			})
		},

		"createExecution" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Notebooks;

				let Handle = KeyAt(&Parameters, 0);

				let ControllerID = KeyAt(&Parameters, 1);

				let URI = ValueAt(&Parameters, 2);

				let CellHandle = KeyAt(&Parameters, 3);

				if !Handle.is_empty() {
					crate::MainThreadWrite!(
						State.Executions,
						Insert(
							Handle.clone(),
							json!({
								"cellHandle": CellHandle,
								"controllerID": ControllerID,
								"handle": Handle,
								"outputItems": {},
								"outputs": {},
								"state": "init",
								"updates": [],
								"uri": URI,
							}),
						)
					);
				}

				// A `createExecution` may arrive for a notebook the workbench
				// opened without going through Mountain's document registry.
				// Register a minimal synthetic document so the later
				// `updateExecution`/`completeExecution` projection has a
				// stored document to write outputs and execution state into.
				let NotebookKey = KeyText(&URI);

				if !Handle.is_empty()
					&& !NotebookKey.is_empty()
					&& !State.Documents.Contains(&NotebookKey)
				{
					crate::MainThreadWrite!(
						State.Documents,
						Insert(
							NotebookKey,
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

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadNotebooks",
					),
				)
			})
		},

		"updateExecution" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Notebooks;

				let Handle = KeyAt(&Parameters, 0);

				let Updates =
					super::Execution::UpdatesOf::Fn(&ValueAt(&Parameters, 1));

				if !Handle.is_empty() && !Updates.is_empty() {
					// The reactor command closure owns its captures; the
					// projection below still reads `Updates`.
					let UpdatesForExecutions = Updates.clone();

					crate::MainThreadWrite!(
						State.Executions,
						UpdateEntry(&Handle, move |Execution| {
							for Update in &UpdatesForExecutions {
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

										if let Some(Object) =
											Slots.as_object_mut()
										{
											if Append {
												let Slot = Object
													.entry(CellHandle.clone())
													.or_insert_with(|| {
														json!([])
													});

												if !Slot.is_array() {
													*Slot = json!([]);
												}

												if let (
													Some(Target),
													Some(Source),
												) = (
													Slot.as_array_mut(),
													Outputs.as_array(),
												) {
													Target.extend(
														Source.iter().cloned(),
													);
												}
											} else {
												Object.insert(
													CellHandle, Outputs,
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

										if let Some(Object) =
											Slots.as_object_mut()
										{
											if Append {
												let Slot = Object
													.entry(OutputID.clone())
													.or_insert_with(|| {
														json!([])
													});

												if !Slot.is_array() {
													*Slot = json!([]);
												}

												if let (
													Some(Target),
													Some(Source),
												) = (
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

										if Update.get("runStartTime").is_some()
										{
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
						})
					);
				}

				// Project the execution's output slots and execution state
				// back into the notebook document's cells so stored cells
				// carry the live outputs and execution summary.
				if let Some(Execution) = State.Executions.Get(&Handle) {
					let NotebookKey =
						KeyText(Execution.get("uri").unwrap_or(&Value::Null));

					let IncludeExecutionState = Updates.iter().any(|Update| {
						Update.get("editType").and_then(Value::as_u64)
							== Some(3)
					});

					let RawEvents = super::Execution::ProjectExecution::Fn(
						State,
						&Execution,
						true,
						IncludeExecutionState,
					)
					.await;

					if !RawEvents.is_empty() && !NotebookKey.is_empty() {
						if let Some(Document) =
							State.Documents.Get(&NotebookKey)
						{
							super::Transport::EmitNotebookDocumentChanged::Fn(
								&run_time,
								&NotebookKey,
								&Document,
								RawEvents,
							);
						}
					}
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadNotebooks",
					),
				)
			})
		},

		"completeExecution" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Notebooks;

				let Handle = KeyAt(&Parameters, 0);

				let Raw = ValueAt(&Parameters, 1);

				let Completion = Raw.get("value").cloned().unwrap_or(Raw);

				if !Handle.is_empty() {
					// The reactor command closure owns its captures; the
					// completion check below still reads `Completion`.
					let CompletionForUpdate = Completion.clone();

					crate::MainThreadWrite!(
						State.Executions,
						UpdateEntry(&Handle, move |Execution| {
							if let Some(Object) =
								CompletionForUpdate.as_object()
							{
								for (Name, Value_) in Object {
									Execution
										.insert(Name.clone(), Value_.clone());
								}

								// Mirror the completion fields into the
								// execution summary so the projector can merge
								// `runEndTime`/`lastRunSuccess`/`error` into
								// the cell's `executionSummary`.
								let StateSlot = Execution
									.entry("executionState".to_string())
									.or_insert_with(|| json!({}));

								if let Some(StateObject) =
									StateSlot.as_object_mut()
								{
									for (Name, Value_) in Object {
										StateObject.insert(
											Name.clone(),
											Value_.clone(),
										);
									}
								}
							}

							Execution.insert(
								"state".to_string(),
								json!("completed"),
							);

							Execution.insert(
								"completedAt".to_string(),
								json!(NowMillis()),
							);
						})
					);

					if Completion
						.as_object()
						.is_some_and(|Object| !Object.is_empty())
					{
						if let Some(Execution) = State.Executions.Get(&Handle) {
							let NotebookKey = KeyText(
								Execution.get("uri").unwrap_or(&Value::Null),
							);

							let RawEvents =
								super::Execution::ProjectExecution::Fn(
									State, &Execution, false, true,
								)
								.await;

							if !RawEvents.is_empty() && !NotebookKey.is_empty()
							{
								if let Some(Document) =
									State.Documents.Get(&NotebookKey)
								{
									super::Transport::EmitNotebookDocumentChanged::Fn(
										&run_time,

										&NotebookKey,

										&Document,

										RawEvents,
									);
								}
							}
						}
					}
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadNotebooks",
					),
				)
			})
		},

		"createNotebookExecution" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Notebooks;

				let Handle = KeyAt(&Parameters, 0);

				let ControllerID = KeyAt(&Parameters, 1);

				let URI = ValueAt(&Parameters, 2);

				if !Handle.is_empty() {
					crate::MainThreadWrite!(
						State.NotebookExecutions,
						Insert(
							Handle.clone(),
							json!({
								"controllerID": ControllerID,
								"handle": Handle,
								"state": "init",
								"uri": URI,
							}),
						)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadNotebooks",
					),
				)
			})
		},

		"beginNotebookExecution" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Notebooks;

				let Handle = KeyAt(&Parameters, 0);

				crate::MainThreadWrite!(
					State.NotebookExecutions,
					UpdateEntry(&Handle, |Execution| {
						Execution.insert("state".to_string(), json!("started"));

						Execution.insert(
							"startedAt".to_string(),
							json!(NowMillis()),
						);
					})
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadNotebooks",
					),
				)
			})
		},

		"completeNotebookExecution" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Notebooks;

				let Handle = KeyAt(&Parameters, 0);

				crate::MainThreadWrite!(
					State.NotebookExecutions,
					UpdateEntry(&Handle, |Execution| {
						Execution
							.insert("state".to_string(), json!("completed"));

						Execution.insert(
							"completedAt".to_string(),
							json!(NowMillis()),
						);
					})
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadNotebooks",
					),
				)
			})
		},

		"receiveVariable" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Notebooks;

				let RequestID = KeyAt(&Parameters, 0);

				let Variable = ValueAt(&Parameters, 1);

				if !RequestID.is_empty() {
					crate::MainThreadWrite!(
						State.Variables,
						Append(RequestID, Variable)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadNotebooks",
					),
				)
			})
		},

		"variablesUpdated" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Notebooks;

				let Key = KeyText(&ValueAt(&Parameters, 0));

				if !Key.is_empty() {
					crate::MainThreadWrite!(
						State.Documents,
						Update(&Key, |Document| {
							if let Some(Object) = Document.as_object_mut() {
								Object.insert(
									"variablesUpdatedAt".to_string(),
									json!(NowMillis()),
								);
							}
						})
					);

					// Pull root variables for every registered kernel so the
					// ext host streams the current variable list back through
					// `receiveVariable` into `Notebooks.Variables`.
					let NotebookURI = State
						.Documents
						.Get(&Key)
						.and_then(|Document| Document.get("uri").cloned())
						.unwrap_or_else(|| json!(Key));

					for Handle in State.Kernels.Keys() {
						let RequestID = format!(
							"notebook-variables-{}-{}",
							Handle,
							super::Kernel::NextVariablesRequestID::Static
								.fetch_add(
									1,
									std::sync::atomic::Ordering::Relaxed,
								)
						);

						let _ = super::Kernel::PullKernelVariables::Fn(
							&run_time,
							&Handle,
							&RequestID,
							&NotebookURI,
							Value::Null,
							"named",
							0,
						)
						.await;
					}
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadNotebooks",
					),
				)
			})
		},

		"MainThreadNotebookKernelsShape.postMessage" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Notebooks;

				let Handle = KeyAt(&Parameters, 0);

				let EditorID = KeyAt(&Parameters, 1);

				let Message = ValueAt(&Parameters, 2);

				if !Handle.is_empty() {
					crate::MainThreadWrite!(
						State.KernelMessages,
						Append(
							Handle,
							json!({ "editorId": EditorID, "message": Message }),
						)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadNotebooks",
					),
				)
			})
		},

		"MainThreadNotebookRenderersShape.postMessage" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Notebooks;

				// Vanilla `MainThreadNotebookRenderersShape.postMessage` takes
				// `(editorId, rendererId, message)`; older two-argument
				// payloads are treated as `(editorId, message)`.
				let ThreeArguments = Parameters
					.as_array()
					.map(|Array| Array.len() >= 3)
					.unwrap_or(false);

				let (EditorID, RendererID, Message) = if ThreeArguments {
					(
						KeyAt(&Parameters, 0),
						KeyAt(&Parameters, 1),
						ValueAt(&Parameters, 2),
					)
				} else {
					(
						KeyAt(&Parameters, 0),
						String::new(),
						ValueAt(&Parameters, 1),
					)
				};

				if !EditorID.is_empty() || !RendererID.is_empty() {
					let Key = if RendererID.is_empty() {
						EditorID.clone()
					} else {
						RendererID.clone()
					};

					crate::MainThreadWrite!(
						State.RendererMessages,
						Append(
							Key,
							json!({
								"editorId": EditorID,
								"message": Message,
								"rendererId": RendererID,
							}),
						)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadNotebooks",
					),
				)
			})
		},

		"registerNotebookSerializer" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Notebooks;

				let Handle = KeyAt(&Parameters, 0);

				let ViewType = KeyAt(&Parameters, 2);

				if !Handle.is_empty() {
					crate::MainThreadWrite!(
						State.Serializers,
						Insert(
							Handle.clone(),
							json!({
								"data": ValueAt(&Parameters, 1),
								"handle": Handle,
								"options": ValueAt(&Parameters, 3),
								"registration": ValueAt(&Parameters, 4),
								"viewType": ViewType,
							}),
						)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadNotebooks",
					),
				)
			})
		},

		"unregisterNotebookSerializer" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Notebooks;

				crate::MainThreadWrite!(
					State.Serializers,
					Remove(&KeyAt(&Parameters, 0))
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadNotebooks",
					),
				)
			})
		},

		"registerNotebookCellStatusBarItemProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Notebooks;

				let Handle = KeyAt(&Parameters, 0);

				let EventHandle = KeyAt(&Parameters, 1);

				let NotebookType = KeyAt(&Parameters, 2);

				if !Handle.is_empty() {
					crate::MainThreadWrite!(
						State.CellStatusBarProviders,
						Insert(
							Handle.clone(),
							json!({
								"eventHandle": EventHandle,
								"handle": Handle,
								"notebookType": NotebookType,
							}),
						)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadNotebooks",
					),
				)
			})
		},

		"unregisterNotebookCellStatusBarItemProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Notebooks;

				let Handle = KeyAt(&Parameters, 0);

				let EventHandle = KeyAt(&Parameters, 1);

				crate::MainThreadWrite!(
					State.CellStatusBarProviders,
					Remove(&Handle)
				);

				crate::MainThreadWrite!(
					State.CellStatusBarProviders,
					Remove(&EventHandle)
				);

				crate::MainThreadWrite!(
					State.CellStatusBarEvents,
					Remove(&EventHandle)
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadNotebooks",
					),
				)
			})
		},

		"emitCellStatusBarEvent" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Notebooks;

				let EventHandle = KeyAt(&Parameters, 0);

				if !EventHandle.is_empty() {
					crate::MainThreadWrite!(
						State.CellStatusBarEvents,
						Increment(EventHandle)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadNotebooks",
					),
				)
			})
		},

		_ => None,
	}
}

use serde_json::{Value, json};
use tauri::{Emitter, Runtime};
use Common::IPC::SkyEvent;

use crate::Track::Effect::MappedEffectType::MappedEffect::Type as MappedEffect;
use super::super::super::Utilities::{
	KeyAt::Fn as KeyAt,
	KeyText::Fn as KeyText,
	NowMillis::Fn as NowMillis,
	ValueAt::Fn as ValueAt,
};
