//! # CreateEffectForRequest::MainThread::MainThreadEditors: stateful editor, tab and inset family
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: true for the MainThread text-editor methods
//!   (`registerTextEditorDecorationType`, `removeTextEditorDecorationType`,
//!   `trySetDecorations`, `trySetDecorationsFast`, `tryRevealRange`,
//!   `tryApplyEdits`, `tryInsertSnippet`, `tryHideEditor`, `trySetOptions`,
//!   `trySetSelections`, `tryShowEditor`, `getDiffInformation`), the editor
//!   tab/group methods (`closeTab`, `closeGroup`, `moveTab`) and the editor
//!   inset methods (`createEditorInset`, `disposeEditorInset`, the
//!   `MainThreadEditorInsetsShape.*` notifications).
//! - `CreateEffect<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for each claimed method, or returns `None`
//!   when the method is not in the set.
//! - `MUST` keep real state in
//!   `ApplicationState.Feature.MainThread.Editors` (tabs, groups, insets,
//!   decoration types, text-editor records, diff information) and update the
//!   notebook editor selections in
//!   `ApplicationState.Feature.MainThread.Notebooks.Editors` when the id is a
//!   notebook editor.
//! - `MUST` resolve the editor id to a URI through the notebook/text editor
//!   registries before emitting `sky://decoration/set-ranges`,
//!   `sky://editor/revealRange` and `sky://editor/apply-text-edits`; when the
//!   id is not a known editor but already looks like a URI it is used as-is.
//!   `tryApplyEdits` falls back to `sky://editor/applyEdits` when no URI can
//!   be resolved.
//! - `MUST` answer awaited calls with typed values: `closeTab`/`closeGroup`
//!   return whether any tracked tab/group was removed, `tryApplyEdits` returns
//!   the emit result, `MainThreadEditorInsetsShape.postMessage` returns
//!   whether the inset exists, `getDiffInformation` returns the stored diff
//!   array (or `[]`), and every other notification returns `null`.
//! - Refuses an empty editor id by dropping the update (mechanism: `if`
//!   guards).
//!
//! ## Limits
//!
//! - Tab and group records are populated from the extHost close/move calls
//!   and inset creation only; Sky's workbench tab feed is not consumed here.
//! - `tryInsertSnippet` still returns `false`: no Sky channel expands
//!   snippets.
//! - Inset HTML/options/messages are stored in memory; no Sky inset channel
//!   exists.

use serde_json::{Value, json};
use tauri::{Emitter, Runtime};

use crate::{
	RunTime::ApplicationRunTime::ApplicationRunTime,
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

/// Resolves an editor id to a URI through the notebook and text editor
/// registries, falling back to the id itself when it already looks like a URI.
fn ResolveEditorURI(RunTime:&ApplicationRunTime, ID:&str) -> String {
	if ID.is_empty() {
		return String::new();
	}

	let Feature = &RunTime.Environment.ApplicationState.Feature;

	for Registry in [
		&Feature.MainThread.Notebooks.Editors,
		&Feature.MainThread.Editors.TextEditors,
	] {
		if let Some(Editor) = Registry.Get(ID) {
			if let Some(URI) = Editor.get("uri") {
				let Text = KeyText(URI);

				if !Text.is_empty() {
					return Text;
				}
			}
		}
	}

	if ID.contains("://") || ID.starts_with('/') || ID.starts_with("untitled:") {
		return ID.to_string();
	}

	if ID.len() > 2 {
		let Bytes = ID.as_bytes();

		if Bytes[1] == b':' && (Bytes[0] as char).is_ascii_alphabetic() {
			return ID.to_string();
		}
	}

	String::new()
}

/// Returns whether `MethodName` belongs to the editor/tab/inset family.
pub fn Matches(MethodName:&str) -> bool {
	matches!(
		MethodName,
		"registerTextEditorDecorationType"
			| "removeTextEditorDecorationType"
			| "trySetDecorations"
			| "trySetDecorationsFast"
			| "tryRevealRange"
			| "tryApplyEdits"
			| "tryInsertSnippet"
			| "tryHideEditor"
			| "trySetOptions"
			| "trySetSelections"
			| "tryShowEditor"
			| "getDiffInformation"
			| "closeTab"
			| "closeGroup"
			| "moveTab"
			| "createEditorInset"
			| "disposeEditorInset"
			| "MainThreadEditorInsetsShape.postMessage"
			| "MainThreadEditorInsetsShape.setHtml"
			| "MainThreadEditorInsetsShape.setOptions"
	)
}

/// Builds the editor effect for `MethodName`, or `None` when not matched.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		"registerTextEditorDecorationType" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Editors;

				let Key = KeyAt(&Parameters, 1);

				let Options = ValueAt(&Parameters, 2);

				if !Key.is_empty() {
					State.DecorationTypes.Insert(
						Key.clone(),
						json!({
							"extensionId": ValueAt(&Parameters, 0),
							"key": Key,
							"options": Options,
						}),
					);

					let _ = run_time.Environment.ApplicationHandle.emit_to(
						"main",
						"sky://decoration/createTextEditorDecorationType",
						json!({ "batch": [{ "key": Key, "options": Options }] }),
					);
				}

				Ok(json!(null))
			})
		},

		"removeTextEditorDecorationType" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Editors;

				let Key = KeyAt(&Parameters, 0);

				if !Key.is_empty() {
					State.DecorationTypes.Remove(&Key);

					let _ = run_time.Environment.ApplicationHandle.emit_to(
						"main",
						"sky://decoration/disposeTextEditorDecorationType",
						json!({ "batch": [{ "key": Key }] }),
					);
				}

				Ok(json!(null))
			})
		},

		"trySetDecorations" | "trySetDecorationsFast" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Editors;

				let ID = KeyAt(&Parameters, 0);

				let Key = KeyAt(&Parameters, 1);

				let Ranges = ValueAt(&Parameters, 2);

				let URI = ResolveEditorURI(&run_time, &ID);

				if !ID.is_empty() {
					State.TextEditors.UpdateEntry(&ID, |Editor| {
						let Decorations = Editor
							.entry("decorations".to_string())
							.or_insert_with(|| json!({}));

						if let Some(Object) = Decorations.as_object_mut() {
							Object.insert(Key.clone(), Ranges.clone());
						}
					});
				}

				if !Key.is_empty() && !URI.is_empty() {
					let _ = run_time.Environment.ApplicationHandle.emit_to(
						"main",
						"sky://decoration/set-ranges",
						json!({
							"batch": [{
								"decorationTypeKey": Key,
								"uri": URI,
								"rangesOrOptions": Ranges,
							}],
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"tryRevealRange" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Editors;

				let ID = KeyAt(&Parameters, 0);

				let Range = ValueAt(&Parameters, 1);

				let RevealType = ValueAt(&Parameters, 2);

				let URI = ResolveEditorURI(&run_time, &ID);

				if !ID.is_empty() {
					if let Some(Editor) =
						run_time.Environment.ApplicationState.Feature.MainThread.Notebooks.Editors.Get(&ID)
					{
						if let Some(Selections) = Editor.get("selections") {
							State.TextEditors.UpdateEntry(&ID, |Record| {
								Record.insert(
									"selections".to_string(),
									Selections.clone(),
								);
							});
						}
					}

					State.TextEditors.UpdateEntry(&ID, |Record| {
						Record.insert("reveal".to_string(), json!({ "range": Range, "revealType": RevealType }));
					});
				}

				if !URI.is_empty() {
					let _ = run_time.Environment.ApplicationHandle.emit_to(
						"main",
						"sky://editor/revealRange",
						json!({
							"id": ID,
							"range": Range,
							"revealType": RevealType,
							"uri": URI,
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"tryApplyEdits" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Editors;

				let ID = KeyAt(&Parameters, 0);

				let VersionID = ValueAt(&Parameters, 1);

				let Edits = ValueAt(&Parameters, 2);

				let Options = ValueAt(&Parameters, 3);

				let URI = ResolveEditorURI(&run_time, &ID);

				if !ID.is_empty() {
					State.TextEditors.UpdateEntry(&ID, |Record| {
						Record.insert("lastEdit".to_string(), json!({ "edits": Edits, "options": Options, "versionId": VersionID }));
					});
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
			effect!(_run_time, {
				dev_log!(
					"ipc",
					"warn: [tryInsertSnippet] snippet expansion is not \
					 bridged to Sky; returning false"
				);

				Ok(json!(false))
			})
		},

		"tryShowEditor" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Editors;

				let ID = KeyAt(&Parameters, 0);

				let Column = ValueAt(&Parameters, 1);

				if !ID.is_empty() {
					if !State.TextEditors.Contains(&ID) {
						State.TextEditors.Insert(
							ID.clone(),
							json!({ "id": ID }),
						);
					}

					State.TextEditors.UpdateEntry(&ID, |Record| {
						Record.insert("visible".to_string(), json!(true));

						Record.insert("viewColumn".to_string(), Column);
					});
				}

				Ok(json!(null))
			})
		},

		"tryHideEditor" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Editors;

				let ID = KeyAt(&Parameters, 0);

				if !ID.is_empty() {
					State.TextEditors.UpdateEntry(&ID, |Record| {
						Record.insert("visible".to_string(), json!(false));
					});
				}

				Ok(json!(null))
			})
		},

		"trySetOptions" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Editors;

				let ID = KeyAt(&Parameters, 0);

				let Options = ValueAt(&Parameters, 1);

				if !ID.is_empty() {
					if !State.TextEditors.Contains(&ID) {
						State.TextEditors.Insert(
							ID.clone(),
							json!({ "id": ID }),
						);
					}

					State.TextEditors.UpdateEntry(&ID, |Record| {
						let Current = Record
							.entry("options".to_string())
							.or_insert_with(|| json!({}));

						if Current.is_object() && Options.is_object() {
							if let (Some(Target), Some(Source)) =
								(Current.as_object_mut(), Options.as_object())
							{
								for (Name, Value_) in Source {
									Target.insert(Name.clone(), Value_.clone());
								}
							}
						} else {
							*Current = Options;
						}
					});
				}

				Ok(json!(null))
			})
		},

		"trySetSelections" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Editors;

				let ID = KeyAt(&Parameters, 0);

				let Selections = ValueAt(&Parameters, 1);

				if !ID.is_empty() {
					let mut Updated = false;

					Updated = run_time
						.Environment
						.ApplicationState
						.Feature
						.MainThread
						.Notebooks
						.Editors
						.UpdateEntry(&ID, |Editor| {
							Editor.insert(
								"selections".to_string(),
								Selections.clone(),
							);
						})
						|| Updated;

					if !Updated {
						if !State.TextEditors.Contains(&ID) {
							State.TextEditors.Insert(
								ID.clone(),
								json!({ "id": ID }),
							);
						}

						State.TextEditors.UpdateEntry(&ID, |Record| {
							Record.insert(
								"selections".to_string(),
								Selections,
							);
						});
					}
				}

				Ok(json!(null))
			})
		},

		"getDiffInformation" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Editors;

				let ID = KeyAt(&Parameters, 0);

				Ok(State
					.DiffInformation
					.Get(&ID)
					.unwrap_or_else(|| json!([])))
			})
		},

		"closeTab" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Editors;

				let Raw = ValueAt(&Parameters, 0);

				let IDs:Vec<String> = match &Raw {
					Value::Array(Array) => {
						Array.iter().map(KeyText).collect()
					},

					Value::Null => Vec::new(),

					Other => vec![KeyText(Other)],
				};

				let mut Removed = false;

				for ID in IDs {
					if State.Tabs.Remove(&ID).is_some() {
						Removed = true;
					}

					for GroupKey in State.Groups.Keys() {
						State.Groups.UpdateEntry(&GroupKey, |Group| {
							if let Some(Tabs) =
								Group.get_mut("tabs").and_then(Value::as_array_mut)
							{
								Tabs.retain(|Tab| KeyText(Tab) != ID);
							}
						});
					}
				}

				Ok(json!(Removed))
			})
		},

		"closeGroup" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Editors;

				let Raw = ValueAt(&Parameters, 0);

				let IDs:Vec<String> = match &Raw {
					Value::Array(Array) => {
						Array.iter().map(KeyText).collect()
					},

					Value::Null => Vec::new(),

					Other => vec![KeyText(Other)],
				};

				let mut Removed = false;

				for ID in IDs {
					if State.Groups.Remove(&ID).is_some() {
						Removed = true;
					}

					for TabKey in State.Tabs.Keys() {
						let Belongs = State
							.Tabs
							.Get(&TabKey)
							.and_then(|Tab| {
								Tab
									.get("groupId")
									.and_then(Value::as_str)
									.map(|Text| Text == ID.as_str())
							})
							.unwrap_or(false);

						if Belongs {
							State.Tabs.Remove(&TabKey);
						}
					}
				}

				Ok(json!(Removed))
			})
		},

		"moveTab" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Editors;

				let TabID = KeyAt(&Parameters, 0);

				let GroupID = KeyAt(&Parameters, 1);

				let Index = ValueAt(&Parameters, 2);

				if !TabID.is_empty() {
					State.Tabs.UpdateEntry(&TabID, |Tab| {
						Tab.insert("groupId".to_string(), json!(GroupID));

						Tab.insert("index".to_string(), Index);
					});
				}

				Ok(json!(null))
			})
		},

		"createEditorInset" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Editors;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State.Insets.Insert(
						Handle.clone(),
						json!({
							"editorId": KeyAt(&Parameters, 1),
							"extensionId": ValueAt(&Parameters, 6),
							"extensionLocation": ValueAt(&Parameters, 7),
							"handle": Handle,
							"height": ValueAt(&Parameters, 4),
							"html": "",
							"line": ValueAt(&Parameters, 3),
							"messages": [],
							"options": ValueAt(&Parameters, 5),
							"uri": ValueAt(&Parameters, 2),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"disposeEditorInset" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Editors;

				State.Insets.Remove(&KeyAt(&Parameters, 0));

				Ok(json!(null))
			})
		},

		"MainThreadEditorInsetsShape.postMessage" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Editors;

				let Handle = KeyAt(&Parameters, 0);

				let Message = ValueAt(&Parameters, 1);

				if !Handle.is_empty() && State.Insets.Contains(&Handle) {
					State.Insets.UpdateEntry(&Handle, |Inset| {
						let Messages = Inset
							.entry("messages".to_string())
							.or_insert_with(|| json!([]));

						if let Some(Array) = Messages.as_array_mut() {
							Array.push(Message.clone());
						}
					});

					Ok(json!(true))
				} else {
					Ok(json!(false))
				}
			})
		},

		"MainThreadEditorInsetsShape.setHtml" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Editors;

				let Handle = KeyAt(&Parameters, 0);

				let HTML = ValueAt(&Parameters, 1);

				if !Handle.is_empty() {
					State.Insets.UpdateEntry(&Handle, |Inset| {
						Inset.insert("html".to_string(), HTML.clone());
					});
				}

				Ok(json!(null))
			})
		},

		"MainThreadEditorInsetsShape.setOptions" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Editors;

				let Handle = KeyAt(&Parameters, 0);

				let Options = ValueAt(&Parameters, 1);

				if !Handle.is_empty() {
					State.Insets.UpdateEntry(&Handle, |Inset| {
						Inset.insert("options".to_string(), Options.clone());
					});
				}

				Ok(json!(null))
			})
		},

		_ => None,
	}
}
