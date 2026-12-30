//! # CreateEffectForRequest::MainThread::Families::MainThreadEditors::CreateEffect: editor/tab/inset effect constructor
//!
//! ## Contract
//!
//! - `Fn<R:Runtime>(&str, Value) -> Option<Result<MappedEffect, String>>`:
//!   builds the effect for each claimed editor/tab/inset method, or returns
//!   `None` when the method is not in the set.
//!
//! ## Limits
//!
//! - Reads and updates `ApplicationState.Feature.MainThread.Editors` and the
//!   notebook editor selections; the `MainThreadEditors` module contract owns
//!   the full state machine.

/// Builds the editor effect for `MethodName`, or `None` when not matched.
pub fn Fn<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		"registerTextEditorDecorationType" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Editors;

				let Key = super::Arguments::KeyAt::Fn(&Parameters, 1);

				let Options = super::Arguments::ValueAt::Fn(&Parameters, 2);

				if !Key.is_empty() {
					crate::MainThreadWrite!(
						State.DecorationTypes,
						Insert(
							Key.clone(),
							json!({
								"extensionId": super::Arguments::ValueAt::Fn(&Parameters, 0),
								"key": Key,
								"options": Options,
							}),
						)
					);

					if let Err(Error) =
						run_time.Environment.ApplicationHandle.emit_to(
							"main",
							"sky://decoration/createTextEditorDecorationType",
							json!({ "batch": [{ "key": Key, "options": Options }] }),
						) {
						crate::dev_log!(
							"ipc",
							"warn: [SkyEmit] targeted renderer emit failed: {:?}",
							Error
						);
					}
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadEditors",
					),
				)
			})
		},

		"removeTextEditorDecorationType" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Editors;

				let Key = super::Arguments::KeyAt::Fn(&Parameters, 0);

				if !Key.is_empty() {
					crate::MainThreadWrite!(
						State.DecorationTypes,
						Remove(&Key)
					);

					if let Err(Error) =
						run_time.Environment.ApplicationHandle.emit_to(
							"main",
							"sky://decoration/disposeTextEditorDecorationType",
							json!({ "batch": [{ "key": Key }] }),
						) {
						crate::dev_log!(
							"ipc",
							"warn: [SkyEmit] targeted renderer emit failed: {:?}",
							Error
						);
					}
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadEditors",
					),
				)
			})
		},

		"trySetDecorations" | "trySetDecorationsFast" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Editors;

				let ID = super::Arguments::KeyAt::Fn(&Parameters, 0);

				let Key = super::Arguments::KeyAt::Fn(&Parameters, 1);

				let Ranges = super::Arguments::ValueAt::Fn(&Parameters, 2);

				let URI =
					super::Arguments::ResolveEditorURI::Fn(&run_time, &ID);

				if !ID.is_empty() {
					let KeyForUpdate = Key.clone();

					let RangesForUpdate = Ranges.clone();

					crate::MainThreadWrite!(
						State.TextEditors,
						UpdateEntry(&ID, move |Editor| {
							let Decorations = Editor
								.entry("decorations".to_string())
								.or_insert_with(|| json!({}));

							if let Some(Object) = Decorations.as_object_mut() {
								Object.insert(
									KeyForUpdate.clone(),
									RangesForUpdate.clone(),
								);
							}
						})
					);
				}

				if !Key.is_empty() && !URI.is_empty() {
					if let Err(Error) =
						run_time.Environment.ApplicationHandle.emit_to(
							"main",
							"sky://decoration/set-ranges",
							json!({
								"batch": [{
									"decorationTypeKey": Key,
									"uri": URI,
									"rangesOrOptions": Ranges,
								}],
							}),
						) {
						crate::dev_log!(
							"ipc",
							"warn: [SkyEmit] targeted renderer emit failed: {:?}",
							Error
						);
					}
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadEditors",
					),
				)
			})
		},

		"tryRevealRange" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Editors;

				let ID = super::Arguments::KeyAt::Fn(&Parameters, 0);

				let Range = super::Arguments::ValueAt::Fn(&Parameters, 1);

				let RevealType = super::Arguments::ValueAt::Fn(&Parameters, 2);

				let URI =
					super::Arguments::ResolveEditorURI::Fn(&run_time, &ID);

				if !ID.is_empty() {
					if let Some(Editor) = run_time
						.Environment
						.ApplicationState
						.Feature
						.MainThread
						.Notebooks
						.Editors
						.Get(&ID)
					{
						if let Some(Selections) =
							Editor.get("selections").cloned()
						{
							crate::MainThreadWrite!(
								State.TextEditors,
								UpdateEntry(&ID, move |Record| {
									Record.insert(
										"selections".to_string(),
										Selections,
									);
								})
							);
						}
					}

					let RangeForUpdate = Range.clone();

					let RevealTypeForUpdate = RevealType.clone();

					crate::MainThreadWrite!(
						State.TextEditors,
						UpdateEntry(&ID, move |Record| {
							Record.insert(
								"reveal".to_string(),
								json!({
									"range": RangeForUpdate,
									"revealType": RevealTypeForUpdate,
								}),
							);
						})
					);
				}

				if !URI.is_empty() {
					if let Err(Error) =
						run_time.Environment.ApplicationHandle.emit_to(
							"main",
							"sky://editor/revealRange",
							json!({
								"id": ID,
								"range": Range,
								"revealType": RevealType,
								"uri": URI,
							}),
						) {
						crate::dev_log!(
							"ipc",
							"warn: [SkyEmit] targeted renderer emit failed: {:?}",
							Error
						);
					}
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadEditors",
					),
				)
			})
		},

		"tryApplyEdits" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Editors;

				let ID = super::Arguments::KeyAt::Fn(&Parameters, 0);

				let VersionID = super::Arguments::ValueAt::Fn(&Parameters, 1);

				let Edits = super::Arguments::ValueAt::Fn(&Parameters, 2);

				let Options = super::Arguments::ValueAt::Fn(&Parameters, 3);

				let URI =
					super::Arguments::ResolveEditorURI::Fn(&run_time, &ID);

				if !ID.is_empty() {
					let EditsForUpdate = Edits.clone();

					let OptionsForUpdate = Options.clone();

					let VersionIDForUpdate = VersionID.clone();

					crate::MainThreadWrite!(
						State.TextEditors,
						UpdateEntry(&ID, move |Record| {
							Record.insert(
								"lastEdit".to_string(),
								json!({
									"edits": EditsForUpdate,
									"options": OptionsForUpdate,
									"versionId": VersionIDForUpdate,
								}),
							);
						})
					);
				}

				if !URI.is_empty() {
					match run_time.Environment.ApplicationHandle.emit_to(
						"main",
						"sky://editor/apply-text-edits",
						json!({ "edits": Edits, "uri": URI }),
					) {
						Ok(()) => Ok(json!(true)),

						Err(Error) => {
							dev_log!(
								"ipc",
								"warn: [tryApplyEdits] emit failed: {}",
								Error
							);

							Ok(json!(false))
						},
					}
				} else {
					match run_time.Environment.ApplicationHandle.emit_to(
						"main",
						"sky://editor/applyEdits",
						json!({ "edits": Edits, "uri": ID }),
					) {
						Ok(()) => Ok(json!(true)),

						Err(Error) => {
							dev_log!(
								"ipc",
								"warn: [tryApplyEdits] emit failed: {}",
								Error
							);

							Ok(json!(false))
						},
					}
				}
			})
		},

		"tryInsertSnippet" => {
			effect!(run_time, {
				super::TryInsertSnippet::Fn(&run_time, &Parameters)
			})
		},

		"tryShowEditor" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Editors;

				let ID = super::Arguments::KeyAt::Fn(&Parameters, 0);

				let Column = super::Arguments::ValueAt::Fn(&Parameters, 1);

				if !ID.is_empty() {
					if !State.TextEditors.Contains(&ID) {
						crate::MainThreadWrite!(
							State.TextEditors,
							Insert(ID.clone(), json!({ "id": ID }))
						);
					}

					crate::MainThreadWrite!(
						State.TextEditors,
						UpdateEntry(&ID, move |Record| {
							Record.insert("visible".to_string(), json!(true));

							Record.insert("viewColumn".to_string(), Column);
						})
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadEditors",
					),
				)
			})
		},

		"tryHideEditor" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Editors;

				let ID = super::Arguments::KeyAt::Fn(&Parameters, 0);

				if !ID.is_empty() {
					crate::MainThreadWrite!(
						State.TextEditors,
						UpdateEntry(&ID, move |Record| {
							Record.insert("visible".to_string(), json!(false));
						})
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadEditors",
					),
				)
			})
		},

		"trySetOptions" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Editors;

				let ID = super::Arguments::KeyAt::Fn(&Parameters, 0);

				let Options = super::Arguments::ValueAt::Fn(&Parameters, 1);

				if !ID.is_empty() {
					if !State.TextEditors.Contains(&ID) {
						crate::MainThreadWrite!(
							State.TextEditors,
							Insert(ID.clone(), json!({ "id": ID }))
						);
					}

					crate::MainThreadWrite!(
						State.TextEditors,
						UpdateEntry(&ID, move |Record| {
							let Current = Record
								.entry("options".to_string())
								.or_insert_with(|| json!({}));

							if Current.is_object() && Options.is_object() {
								if let (Some(Target), Some(Source)) = (
									Current.as_object_mut(),
									Options.as_object(),
								) {
									for (Name, Value_) in Source {
										Target.insert(
											Name.clone(),
											Value_.clone(),
										);
									}
								}
							} else {
								*Current = Options;
							}
						})
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadEditors",
					),
				)
			})
		},

		"trySetSelections" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Editors;

				let ID = super::Arguments::KeyAt::Fn(&Parameters, 0);

				let Selections = super::Arguments::ValueAt::Fn(&Parameters, 1);

				if !ID.is_empty() {
					let mut Updated = false;

					// The notebook-editor reactor closure owns its captures;
					// the TextEditors fallback below still needs `Selections`.
					let SelectionsForNotebookEditor = Selections.clone();

					Updated = crate::MainThreadWrite!(
						run_time
							.Environment
							.ApplicationState
							.Feature
							.MainThread
							.Notebooks
							.Editors,
						UpdateEntry(&ID, move |Editor| {
							Editor.insert(
								"selections".to_string(),
								SelectionsForNotebookEditor.clone(),
							);
						})
					) || Updated;

					if !Updated {
						if !State.TextEditors.Contains(&ID) {
							crate::MainThreadWrite!(
								State.TextEditors,
								Insert(ID.clone(), json!({ "id": ID }))
							);
						}

						crate::MainThreadWrite!(
							State.TextEditors,
							UpdateEntry(&ID, move |Record| {
								Record.insert(
									"selections".to_string(),
									Selections,
								);
							})
						);
					}
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadEditors",
					),
				)
			})
		},

		"getDiffInformation" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Editors;

				let ID = super::Arguments::KeyAt::Fn(&Parameters, 0);

				Ok(State.DiffInformation.Get(&ID).unwrap_or_else(|| json!([])))
			})
		},

		"closeTab" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Editors;

				let Raw = super::Arguments::ValueAt::Fn(&Parameters, 0);

				let IDs:Vec<String> = match &Raw {
					Value::Array(Array) => {
						Array
							.iter()
							.map(super::Arguments::KeyText::Fn)
							.collect()
					},

					Value::Null => Vec::new(),

					Other => vec![super::Arguments::KeyText::Fn(Other)],
				};

				let PreserveFocus =
					Parameters.get(1).and_then(Value::as_bool).unwrap_or(false);

				let Requested:Vec<String> = IDs.clone();

				let mut Removed = false;

				let mut Notifications:Vec<Value> = Vec::new();

				let mut CloseEntries:Vec<Value> = Vec::new();

				for ID in IDs {
					let Tab = State.Tabs.Get(&ID);

					let GroupID = Tab
						.as_ref()
						.and_then(|Tab| {
							Tab.get("groupId").and_then(Value::as_str)
						})
						.unwrap_or("")
						.to_string();

					let Index = Tab
						.as_ref()
						.and_then(|Tab| {
							Tab.get("index").and_then(Value::as_u64)
						})
						.unwrap_or(0) as usize;

					let RemovedWasActive = Tab
						.as_ref()
						.and_then(|Tab| {
							Tab.get("active").and_then(Value::as_bool)
						})
						.unwrap_or(false);

					let DTO = Tab.as_ref().map(|Tab| {
						let mut DTO = json!({
							"id": ID,
							"label": Tab.get("label").and_then(Value::as_str).unwrap_or(""),
							"uri": Tab.get("uri").and_then(Value::as_str).unwrap_or(""),
							"isActive": Tab.get("active").and_then(Value::as_bool).unwrap_or(false),
							"isDirty": Tab.get("dirty").and_then(Value::as_bool).unwrap_or(false),
							"isPinned": Tab.get("pinned").and_then(Value::as_bool).unwrap_or(false),
							"isPreview": Tab.get("preview").and_then(Value::as_bool).unwrap_or(false),
						});

						if let Some(Input) =
							Tab.get("input").filter(|Input| !Input.is_null())

						{
							DTO["input"] = Input.clone();
						}

						DTO
					});

					if crate::MainThreadWrite!(State.Tabs, Remove(&ID))
						.is_some()
					{
						Removed = true;
					}

					for GroupKey in State.Groups.Keys() {
						let IDForGroup = ID.clone();

						crate::MainThreadWrite!(
							State.Groups,
							UpdateEntry(&GroupKey, move |Group| {
								if let Some(Tabs) = Group
									.get_mut("tabs")
									.and_then(Value::as_array_mut)
								{
									Tabs.retain(|Tab| {
										super::Arguments::KeyText::Fn(Tab)
											!= IDForGroup
									});
								}
							})
						);
					}

					if let Some(DTO) = DTO {
						CloseEntries.push(json!({
							"groupId": GroupID.clone(),
							"id": ID.clone(),
							"index": Index,
							"uri": Tab
								.as_ref()
								.and_then(|Tab| Tab.get("uri").and_then(Value::as_str))
								.unwrap_or(""),
						}));

						if !GroupID.is_empty() {
							// Keep the group's `activeTab` and the remaining
							// tabs' indices coherent after the removal, then
							// notify Cocoon so ext-host `onDidChangeTabs` sees
							// the close (`Closed -> Notified`).
							if RemovedWasActive {
								crate::MainThreadWrite!(
									State.Groups,
									UpdateEntry(&GroupID, move |Group| {
										let Active = Group
											.get("tabs")
											.and_then(Value::as_array)
											.and_then(|Tabs| {
												Tabs.first().cloned()
											})
											.unwrap_or(Value::Null);

										Group.insert(
											"activeTab".to_string(),
											Active,
										);
									},)
								);
							}

							let mut Remaining:Vec<(i64, String)> = State
								.Tabs
								.Values()
								.into_iter()
								.filter(|Tab| {
									Tab.get("groupId").and_then(Value::as_str)
										== Some(GroupID.as_str())
								})
								.map(|Tab| {
									(
										Tab.get("index")
											.and_then(Value::as_i64)
											.unwrap_or(i64::MAX),
										Tab.get("id")
											.and_then(Value::as_str)
											.unwrap_or("")
											.to_string(),
									)
								})
								.collect();

							Remaining.sort_by_key(|(Index, _)| *Index);

							for (Position, (_, TabID)) in
								Remaining.iter().enumerate()
							{
								crate::MainThreadWrite!(
									State.Tabs,
									UpdateEntry(TabID, move |Tab| {
										Tab.insert(
											"index".to_string(),
											json!(Position),
										);

										if RemovedWasActive {
											Tab.insert(
												"active".to_string(),
												json!(false),
											);
										}
									})
								);
							}

							Notifications.push(json!({
								"kind": 1,
								"groupId": GroupID,
								"index": Index,
								"tabDTO": DTO,
							}));
						}
					}
				}

				for Notification in Notifications {
					#[cfg(feature = "ReactorBestEffort")]
					{
						crate::IPC::WindServiceHandlers::Shared::Utilities::ReactorNotify::Notify(
							"cocoon-main",

							&("$acceptTabOperation".to_string()),

							Notification,
						);
					}

					#[cfg(not(feature = "ReactorBestEffort"))]
					{
						match crate::Vine::Client::Dispatch::SendNotification::Fn(
							"cocoon-main".to_string(),

							"$acceptTabOperation".to_string(),

							Notification,
						)
						.await
						{
							Ok(()) => {},

							Err(Error) => {
								crate::dev_log!(
									"ipc",

									"warn: [SkyEmit] Cocoon notification failed: {:?}",

									Error
								);
							},
						}
					}
				}

				// Ask Sky to actually close the workbench tabs, after the
				// ext-host close notifications are queued. The mirror above
				// already dropped them; when Sky's next tab snapshot arrives
				// it agrees with the mirror, so no duplicate
				// `$acceptTabOperation` close is emitted. A vetoed close
				// (dirty editor) makes the next snapshot re-open the tab.
				if !Requested.is_empty() {
					if let Err(Error) =
						run_time.Environment.ApplicationHandle.emit_to(
							"main",
							"sky://editor/tab-close",
							json!({
								"preserveFocus": PreserveFocus,
								"tabIDs": Requested,
								"tabs": CloseEntries,
							}),
						) {
						crate::dev_log!(
							"ipc",
							"warn: [SkyEmit] targeted renderer emit failed: {:?}",
							Error
						);
					}
				}

				Ok(json!(Removed))
			})
		},

		"closeGroup" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Editors;

				let Raw = super::Arguments::ValueAt::Fn(&Parameters, 0);

				let IDs:Vec<String> = match &Raw {
					Value::Array(Array) => {
						Array
							.iter()
							.map(super::Arguments::KeyText::Fn)
							.collect()
					},

					Value::Null => Vec::new(),

					Other => vec![super::Arguments::KeyText::Fn(Other)],
				};

				let PreserveFocus =
					Parameters.get(1).and_then(Value::as_bool).unwrap_or(false);

				let Requested:Vec<String> = IDs.clone();

				let mut Handled = false;

				let mut Notifications:Vec<Value> = Vec::new();

				let mut CloseGroups:Vec<Value> = Vec::new();

				for ID in IDs {
					let Group = State.Groups.Get(&ID);

					let GroupIndex = Group
						.as_ref()
						.and_then(|Group| {
							Group.get("index").and_then(Value::as_i64)
						})
						.unwrap_or(0);

					// Collect this group's tabs, highest index first so each
					// emitted TAB_CLOSE index still addresses the tab that is
					// present in the ext-host model when the close is applied.
					let mut Tabs:Vec<(usize, String)> = State
						.Tabs
						.Values()
						.into_iter()
						.filter(|Tab| {
							Tab.get("groupId").and_then(Value::as_str)
								== Some(ID.as_str())
						})
						.map(|Tab| {
							(
								Tab.get("index")
									.and_then(Value::as_u64)
									.unwrap_or(0)
									as usize,
								Tab.get("id")
									.and_then(Value::as_str)
									.unwrap_or("")
									.to_string(),
							)
						})
						.collect();

					Tabs.sort_by(|(Left, _), (Right, _)| Right.cmp(Left));

					for (Index, TabID) in Tabs {
						let Tab = State.Tabs.Get(&TabID);

						let DTO = Tab.as_ref().map(|Tab| {
							let mut DTO = json!({
								"id": TabID.clone(),
								"label": Tab.get("label").and_then(Value::as_str).unwrap_or(""),
								"uri": Tab.get("uri").and_then(Value::as_str).unwrap_or(""),
								"isActive": Tab.get("active").and_then(Value::as_bool).unwrap_or(false),
								"isDirty": Tab.get("dirty").and_then(Value::as_bool).unwrap_or(false),
								"isPinned": Tab.get("pinned").and_then(Value::as_bool).unwrap_or(false),
								"isPreview": Tab.get("preview").and_then(Value::as_bool).unwrap_or(false),
							});

							if let Some(Input) = Tab
								.get("input")
								.filter(|Input| !Input.is_null())

							{
								DTO["input"] = Input.clone();
							}

							DTO
						});

						if crate::MainThreadWrite!(State.Tabs, Remove(&TabID))
							.is_some()
						{
							Handled = true;
						}

						if let Some(DTO) = DTO {
							Notifications.push(json!({
								"kind": 1,
								"groupId": ID.clone(),
								"index": Index,
								"tabDTO": DTO,
							}));
						}
					}

					if Group.is_some() {
						Handled = true;

						CloseGroups.push(json!({
							"id": ID.clone(),
							"index": GroupIndex,
						}));

						// Keep the group record until Sky's next snapshot
						// reports the workbench group removal (a structural
						// `$acceptTabsChanged` resync) or the surviving last
						// empty group; clearing its tabs keeps the mirror
						// coherent in both cases.
						crate::MainThreadWrite!(
							State.Groups,
							UpdateEntry(&ID, move |Group| {
								Group.insert(
									"activeTab".to_string(),
									Value::Null,
								);

								Group.insert("tabs".to_string(), json!([]));
							})
						);
					}
				}

				for Notification in Notifications {
					#[cfg(feature = "ReactorBestEffort")]
					{
						crate::IPC::WindServiceHandlers::Shared::Utilities::ReactorNotify::Notify(
							"cocoon-main",

							&("$acceptTabOperation".to_string()),

							Notification,
						);
					}

					#[cfg(not(feature = "ReactorBestEffort"))]
					{
						match crate::Vine::Client::Dispatch::SendNotification::Fn(
							"cocoon-main".to_string(),

							"$acceptTabOperation".to_string(),

							Notification,
						)
						.await
						{
							Ok(()) => {},

							Err(Error) => {
								crate::dev_log!(
									"ipc",

									"warn: [SkyEmit] Cocoon notification failed: {:?}",

									Error
								);
							},
						}
					}
				}

				// Ask Sky to close every tab in the requested groups and drop
				// the emptied groups (the last root group is kept by the
				// workbench), after the per-tab `$acceptTabOperation` closes
				// above mirror vanilla `closeAllEditors()`. The group-removal
				// notification comes from Sky's next snapshot, so the ext host
				// sees the tab closes before the structural resync.
				if !Requested.is_empty() {
					if let Err(Error) =
						run_time.Environment.ApplicationHandle.emit_to(
							"main",
							"sky://editor/tab-group-close",
							json!({
								"groupIDs": Requested,
								"groups": CloseGroups,
								"preserveFocus": PreserveFocus,
							}),
						) {
						crate::dev_log!(
							"ipc",
							"warn: [SkyEmit] targeted renderer emit failed: {:?}",
							Error
						);
					}
				}

				Ok(json!(Handled))
			})
		},

		"moveTab" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Editors;

				let TabID = super::Arguments::KeyAt::Fn(&Parameters, 0);

				let GroupID = super::Arguments::KeyAt::Fn(&Parameters, 1);

				let Index = super::Arguments::ValueAt::Fn(&Parameters, 2);

				if !TabID.is_empty() {
					crate::MainThreadWrite!(
						State.Tabs,
						UpdateEntry(&TabID, move |Tab| {
							Tab.insert("groupId".to_string(), json!(GroupID));

							Tab.insert("index".to_string(), Index);
						})
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadEditors",
					),
				)
			})
		},

		"createEditorInset" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Editors;

				let Handle = super::Arguments::KeyAt::Fn(&Parameters, 0);

				if !Handle.is_empty() {
					crate::MainThreadWrite!(
						State.Insets,
						Insert(
							Handle.clone(),
							json!({
								"editorId": super::Arguments::KeyAt::Fn(&Parameters, 1),
								"extensionId": super::Arguments::ValueAt::Fn(&Parameters, 6),
								"extensionLocation": super::Arguments::ValueAt::Fn(&Parameters, 7),
								"handle": Handle.clone(),
								"height": super::Arguments::ValueAt::Fn(&Parameters, 4),
								"html": "",
								"line": super::Arguments::ValueAt::Fn(&Parameters, 3),
								"messages": [],
								"options": super::Arguments::ValueAt::Fn(&Parameters, 5),
								"uri": super::Arguments::ValueAt::Fn(&Parameters, 2),
							}),
						)
					);

					if let Err(Error) =
						run_time.Environment.ApplicationHandle.emit_to(
							"main",
							"sky://editor/inset-created",
							json!({
								"editorId": super::Arguments::KeyAt::Fn(&Parameters, 1),
								"extensionId": super::Arguments::ValueAt::Fn(&Parameters, 6),
								"extensionLocation": super::Arguments::ValueAt::Fn(&Parameters, 7),
								"handle": Handle,
								"height": super::Arguments::ValueAt::Fn(&Parameters, 4),
								"html": "",
								"line": super::Arguments::ValueAt::Fn(&Parameters, 3),
								"options": super::Arguments::ValueAt::Fn(&Parameters, 5),
								"uri": super::Arguments::ValueAt::Fn(&Parameters, 2),
							}),
						) {
						crate::dev_log!(
							"ipc",
							"warn: [SkyEmit] targeted renderer emit failed: {:?}",
							Error
						);
					}
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadEditors",
					),
				)
			})
		},

		"disposeEditorInset" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Editors;

				let Handle = super::Arguments::KeyAt::Fn(&Parameters, 0);

				if crate::MainThreadWrite!(State.Insets, Remove(&Handle))
					.is_some()
				{
					if let Err(Error) =
						run_time.Environment.ApplicationHandle.emit_to(
							"main",
							"sky://editor/inset-disposed",
							json!({ "handle": Handle }),
						) {
						crate::dev_log!(
							"ipc",
							"warn: [SkyEmit] targeted renderer emit failed: {:?}",
							Error
						);
					}
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadEditors",
					),
				)
			})
		},

		"MainThreadEditorInsetsShape.postMessage" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Editors;

				let Handle = super::Arguments::KeyAt::Fn(&Parameters, 0);

				let Message = super::Arguments::ValueAt::Fn(&Parameters, 1);

				if !Handle.is_empty() && State.Insets.Contains(&Handle) {
					let MessageForUpdate = Message.clone();

					crate::MainThreadWrite!(
						State.Insets,
						UpdateEntry(&Handle, move |Inset| {
							let Messages = Inset
								.entry("messages".to_string())
								.or_insert_with(|| json!([]));

							if let Some(Array) = Messages.as_array_mut() {
								Array.push(MessageForUpdate.clone());
							}
						})
					);

					if let Err(Error) =
						run_time.Environment.ApplicationHandle.emit_to(
							"main",
							"sky://editor/inset-message",
							json!({ "handle": Handle, "message": Message }),
						) {
						crate::dev_log!(
							"ipc",
							"warn: [SkyEmit] targeted renderer emit failed: {:?}",
							Error
						);
					}

					Ok(json!(true))
				} else {
					Ok(json!(false))
				}
			})
		},

		"MainThreadEditorInsetsShape.setHtml" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Editors;

				let Handle = super::Arguments::KeyAt::Fn(&Parameters, 0);

				let HTML = super::Arguments::ValueAt::Fn(&Parameters, 1);

				if !Handle.is_empty() {
					let HTMLForUpdate = HTML.clone();

					if crate::MainThreadWrite!(
						State.Insets,
						UpdateEntry(&Handle, move |Inset| {
							Inset.insert(
								"html".to_string(),
								HTMLForUpdate.clone(),
							);
						})
					) {
						if let Err(Error) =
							run_time.Environment.ApplicationHandle.emit_to(
								"main",
								"sky://editor/inset-set-html",
								json!({ "handle": Handle, "html": HTML }),
							) {
							crate::dev_log!(
								"ipc",
								"warn: [SkyEmit] targeted renderer emit failed: {:?}",
								Error
							);
						}
					}
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadEditors",
					),
				)
			})
		},

		"MainThreadEditorInsetsShape.setOptions" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Editors;

				let Handle = super::Arguments::KeyAt::Fn(&Parameters, 0);

				let Options = super::Arguments::ValueAt::Fn(&Parameters, 1);

				if !Handle.is_empty() {
					let OptionsForUpdate = Options.clone();

					if crate::MainThreadWrite!(
						State.Insets,
						UpdateEntry(&Handle, move |Inset| {
							Inset.insert(
								"options".to_string(),
								OptionsForUpdate.clone(),
							);
						})
					) {
						if let Err(Error) =
							run_time.Environment.ApplicationHandle.emit_to(
								"main",
								"sky://editor/inset-set-options",
								json!({ "handle": Handle, "options": Options }),
							) {
							crate::dev_log!(
								"ipc",
								"warn: [SkyEmit] targeted renderer emit failed: {:?}",
								Error
							);
						}
					}
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadEditors",
					),
				)
			})
		},

		_ => None,
	}
}

use serde_json::{Value, json};
use tauri::{Emitter, Runtime};

use crate::{
	Track::Effect::MappedEffectType::MappedEffect::Type as MappedEffect,
	dev_log,
};
