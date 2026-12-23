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
//! - `MUST` keep real state in `ApplicationState.Feature.MainThread.Editors`
//!   (tabs, groups, insets, decoration types, text-editor records, diff
//!   information) and update the notebook editor selections in
//!   `ApplicationState.Feature.MainThread.Notebooks.Editors` when the id is a
//!   notebook editor.
//! - `MUST` resolve the editor id to a URI through the notebook/text editor
//!   registries before emitting `sky://decoration/set-ranges`,
//!   `sky://editor/revealRange` and `sky://editor/apply-text-edits`; when the
//!   id is not a known editor but already looks like a URI it is used as-is.
//!   `tryApplyEdits` falls back to `sky://editor/applyEdits` when no URI can be
//!   resolved.
//! - `MUST` answer awaited calls with typed values: `closeTab`/`closeGroup`
//!   return whether any tracked tab/group was handled, `tryApplyEdits` returns
//!   the emit result, `MainThreadEditorInsetsShape.postMessage` returns whether
//!   the inset exists, `getDiffInformation` returns the stored diff array (or
//!   `[]`), and every other notification returns `null`.
//! - `closeTab(tabIds, preserveFocus?)` removes each known tab from
//!   `Editors.Tabs` and its group's `tabs`, reindexes the remaining tabs in
//!   that group, moves the group's `activeTab` when the removed tab was active,
//!   sends `$acceptTabOperation` close (`{ kind: 1, groupId, index, tabDto }`)
//!   to Cocoon so the ext host drops the tab and fires `onDidChangeTabs`, and
//!   emits `sky://editor/tab-close` (`{ preserveFocus, tabIds, tabs: [{ id,
//!   groupId, index, uri }] }`) so Sky closes the live workbench tabs through
//!   `IEditorGroupsService` (`group.closeEditors([editor], { preserveFocus })`,
//!   falling back to `IEditorService.closeEditors`). State machine: `TabClosed`
//!   (mirror) -> `Notified` (`$acceptTabOperation` close); the next Sky
//!   snapshot either agrees with the mirror or re-opens the tab when the close
//!   was vetoed or Sky could not close it. Returns true when at least one tab
//!   was removed from the mirror.
//! - `closeGroup(groupIds, preserveFocus?)` removes every tab of each known
//!   group from `Editors.Tabs` (highest index first, so each emitted close
//!   index still addresses the tab present in the ext-host model), sends one
//!   `$acceptTabOperation` close per tab, clears the group's `tabs` and
//!   `activeTab`, and emits `sky://editor/tab-group-close` (`{ preserveFocus,
//!   groupIds, groups: [{ id, index }] }`) so Sky closes all editors in the
//!   group (`group.closeAllEditors()`, then `EditorGroups.removeGroup(group)`
//!   when the group is empty). The group record stays in the mirror until Sky's
//!   next snapshot reports the workbench group removal (the structural
//!   `$acceptTabsChanged` resync) or the surviving last empty group. State
//!   machine: `TabClosed` -> `GroupClosed` -> `Notified`. Returns true when at
//!   least one requested group was tracked or a tab was removed.
//! - `tryInsertSnippet(id, versionId, snippet, ranges, options)` expands the
//!   snippet text to plain text (`ExpandSnippet`) and emits one
//!   `sky://editor/apply-text-edits` per call: one edit per supplied range,
//!   with the editor id resolved to a URI through `ResolveEditorURI`. It
//!   records the last snippet on the editor entry and returns whether the emit
//!   succeeded. State machine: SnippetRequested -> Expanded -> EditsEmitted (or
//!   EmitFailed); ranges absent fall back to the editor's stored selections.
//! - Refuses an empty editor id by dropping the update (mechanism: `if`
//!   guards).
//! - Editor insets: `createEditorInset(handle, id, uri, line, height, options,
//!   extensionId, extensionLocation)` stores the inset in
//!   `ApplicationState.Feature.MainThread.Editors.Insets` and emits
//!   `sky://editor/inset-created`; `disposeEditorInset(handle)` removes it and
//!   emits `sky://editor/inset-disposed` only when an entry was removed. The
//!   `MainThreadEditorInsetsShape.postMessage`/`setHtml`/`setOptions`
//!   notifications update the stored inset and emit
//!   `sky://editor/inset-message`, `sky://editor/inset-set-html` and
//!   `sky://editor/inset-set-options`; a `postMessage` for an unknown handle is
//!   not emitted and returns `false`. State machine: `Created ->
//!   Html/OptionsUpdated -> MessagePosted -> Disposed`.
//!
//! ## Limits
//!
//! - Tab and group records are populated from the authoritative Sky workbench
//!   tab/group snapshot (`sky:editor:tabsChanged`, diffed in `DispatchMatch`
//!   into `$acceptTabOperation` / `$acceptTabGroupUpdate`). Tab ids are the
//!   stable Sky ids (`<groupId>~<editorId>-<typeId>-<resource>`); a snapshot
//!   prunes groups/tabs that disappeared.
//! - Extension-initiated `closeTab`/`closeGroup` drive the workbench only
//!   through Sky's `sky://editor/tab-close` / `sky://editor/tab-group-close`
//!   handler and the exposed `IEditorGroupsService`/`IEditorService`; without
//!   Sky (or when the workbench vetoes a dirty close) the next snapshot
//!   re-opens the tab/group in the mirror. The effect returns before Sky
//!   finishes closing, so the ext-host `tabGroups.close()` result reflects the
//!   mirror update, not a workbench veto. `closeGroup` leaves the group record
//!   for the snapshot to prune and never removes the last root group (the
//!   workbench keeps it). `moveTab` only updates the mirror.
//! - Snippet expansion is textual, not a snippet session: tabstop placeholders
//!   are replaced by their default text, choices by their first option, and
//!   transformations by empty text. Known variables (date/time, random, UUID,
//!   `TM_FILENAME`, `TM_FILENAME_BASE`, `TM_DIRECTORY`, `TM_FILEPATH`,
//!   `RELATIVE_FILEPATH`, `WORKSPACE_NAME`) expand; unknown braced variables
//!   expand to empty text, unknown bare `$NAME` stays literal. Selection and
//!   clipboard variables (`TM_SELECTED_TEXT`, `CLIPBOARD`, `TM_CURRENT_LINE`,
//!   `TM_CURRENT_WORD`) and language comment variables expand to empty text
//!   because the request carries no selection/clipboard or language context.
//!   There is no tabstop navigation or final-cursor placement. The ext host
//!   still sees `true` when Sky accepted the edit.
//! - Insets are stored and emitted here; Sky's bridge paints the view zone and
//!   inset webview when `__CEL_SERVICES__.WebviewService` (the workbench
//!   `IWebviewService`) and a matching code editor are exposed, and otherwise
//!   keeps the state mirror plus `cel:editor:inset-*` DOM events. Mountain
//!   itself never creates an iframe or view zone, and the
//!   `ExtHostEditorInsets$onDidReceiveMessage`/`$onDidDispose` relays stay
//!   owned by Sky. The `sky://webview/*` fallback arms in `MainThread.rs` are
//!   unreachable for the `MainThreadEditorInsetsShape.*` names because this
//!   module claims them.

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

		Value::Object(Object) => {
			Object
				.get("external")
				.or_else(|| Object.get("value"))
				.or_else(|| Object.get("path"))
				.or_else(|| Object.get("fsPath"))
				.or_else(|| Object.get("id"))
				.or_else(|| Object.get("handle"))
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string()
		},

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

	if ID.contains("://") || ID.starts_with('/') || ID.starts_with("untitled:")
	{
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

/// Reads a positional or named argument from the effect parameters.
fn ArgAt(Parameters:&Value, Index:usize, Name:&str) -> Value {
	if let Some(Array) = Parameters.as_array() {
		return Array.get(Index).cloned().unwrap_or(Value::Null);
	}

	if let Some(Object) = Parameters.as_object() {
		if let Some(Found) = Object.get(Name) {
			return Found.clone();
		}
	}

	Value::Null
}

/// Reads snippet text until `Terminator`, honoring backslash escapes and
/// (for `}`) one level of nested braces. Returns the text and the index after
/// the terminator.
fn ReadSnippetUntil(
	Chars:&[char],

	Start:usize,

	Terminator:char,
) -> (String, usize) {
	let mut Out = String::new();

	let mut Index = Start;

	let mut Depth = 0usize;

	while Index < Chars.len() {
		let Char = Chars[Index];

		if Char == '\\' && Index + 1 < Chars.len() {
			Out.push(Chars[Index + 1]);

			Index += 2;

			continue;
		}

		if Terminator == '}' && Char == '{' {
			Depth += 1;

			Out.push(Char);

			Index += 1;

			continue;
		}

		if Char == Terminator {
			if Depth == 0 {
				return (Out, Index + 1);
			}

			Depth -= 1;

			Out.push(Char);

			Index += 1;

			continue;
		}

		Out.push(Char);

		Index += 1;
	}

	(Out, Index)
}

/// Document context available to snippet variables.
struct SnippetContext {
	/// Editor URI used to derive the file name, base name and directory.
	URI:String,
}

impl SnippetContext {
	/// Derives the file parts from an editor URI string.
	fn FromURI(URI:&str) -> Self { Self { URI:URI.to_string() } }

	/// The path portion of the URI, without a leading `file://`.
	fn Path(&self) -> String {
		self.URI.strip_prefix("file://").unwrap_or(&self.URI).replace('\\', "/")
	}

	/// The last path segment.
	fn FileName(&self) -> String {
		let Path = self.Path();

		Path.rsplit('/').next().unwrap_or("").to_string()
	}

	/// The file name without its final extension.
	fn FileBaseName(&self) -> String {
		let Name = self.FileName();

		match Name.rfind('.') {
			Some(Dot) if Dot > 0 => Name[..Dot].to_string(),

			_ => Name,
		}
	}

	/// The directory portion of the path.
	fn Directory(&self) -> String {
		let Path = self.Path();

		match Path.rfind('/') {
			Some(Slash) => Path[..Slash].to_string(),

			None => String::new(),
		}
	}

	/// The last segment of the directory path.
	fn WorkspaceName(&self) -> String {
		self.Directory().rsplit('/').next().unwrap_or("").to_string()
	}
}

/// Expands a snippet variable by name, or `None` when the variable is not
/// known or its context is unavailable.
fn ExpandSnippetVariable(Name:&str, Context:&SnippetContext) -> Option<String> {
	let Now = chrono::Local::now();

	let Value = match Name {
		"TM_FILENAME" => Context.FileName(),

		"TM_FILENAME_BASE" => Context.FileBaseName(),

		"TM_DIRECTORY" => Context.Directory(),

		"TM_FILEPATH" | "RELATIVE_FILEPATH" => Context.Path(),

		"WORKSPACE_NAME" => Context.WorkspaceName(),

		"CURRENT_YEAR" => Now.format("%Y").to_string(),

		"CURRENT_YEAR_SHORT" => Now.format("%y").to_string(),

		"CURRENT_MONTH" => Now.format("%m").to_string(),

		"CURRENT_MONTH_NAME" => Now.format("%B").to_string(),

		"CURRENT_MONTH_NAME_SHORT" => Now.format("%b").to_string(),

		"CURRENT_DATE" => Now.format("%d").to_string(),

		"CURRENT_DAY_NAME" => Now.format("%A").to_string(),

		"CURRENT_DAY_NAME_SHORT" => Now.format("%a").to_string(),

		"CURRENT_HOUR" => Now.format("%H").to_string(),

		"CURRENT_MINUTE" => Now.format("%M").to_string(),

		"CURRENT_SECOND" => Now.format("%S").to_string(),

		"CURRENT_SECONDS_UNIX" => Now.timestamp().to_string(),

		"RANDOM" => format!("{:06}", rand::random::<u32>() % 1_000_000),

		"RANDOM_HEX" => format!("{:06x}", rand::random::<u32>() & 0xFF_FFFF),

		"UUID" => uuid::Uuid::new_v4().to_string(),

		_ => return None,
	};

	Some(Value)
}

/// Expands the braced body of `${...}` starting after the opening brace.
fn ExpandSnippetBraced(
	Chars:&[char],

	Start:usize,

	Context:&SnippetContext,
) -> (String, usize) {
	let mut Index = Start;

	while Index < Chars.len()
		&& (Chars[Index].is_ascii_alphanumeric() || Chars[Index] == '_')
	{
		Index += 1;
	}

	let Name:String = Chars[Start..Index].iter().collect();

	let Some(Next) = Chars.get(Index).copied() else {
		return (String::new(), Index);
	};

	match Next {
		'}' => {
			(
				ExpandSnippetVariable(&Name, Context).unwrap_or_default(),
				Index + 1,
			)
		},

		':' => {
			let (Default, End) = ReadSnippetUntil(Chars, Index + 1, '}');

			match ExpandSnippetVariable(&Name, Context) {
				Some(Value) => (Value, End),

				None => (ExpandSnippet(&Default, Context), End),
			}
		},

		'|' => {
			let (Choices, End) = ReadSnippetUntil(Chars, Index + 1, '|');

			let First = Choices.split(',').next().unwrap_or("").to_string();

			let End = if Chars.get(End) == Some(&'}') { End + 1 } else { End };

			(ExpandSnippet(&First, Context), End)
		},

		'/' => {
			let (_, End) = ReadSnippetUntil(Chars, Index + 1, '}');

			(String::new(), End)
		},

		_ => (String::new(), Index + 1),
	}
}

/// Expands a snippet string into plain text. Placeholders become their
/// default text, choices their first option, known variables their value and
/// unknown braced variables empty text. Escaped characters are emitted
/// literally.
fn ExpandSnippet(Snippet:&str, Context:&SnippetContext) -> String {
	let Chars:Vec<char> = Snippet.chars().collect();

	let mut Out = String::new();

	let mut Index = 0usize;

	while Index < Chars.len() {
		let Char = Chars[Index];

		if Char == '\\' && Index + 1 < Chars.len() {
			Out.push(Chars[Index + 1]);

			Index += 2;

			continue;
		}

		if Char != '$' {
			Out.push(Char);

			Index += 1;

			continue;
		}

		let Next = Chars.get(Index + 1).copied();

		if matches!(Next, Some(Each) if Each.is_ascii_digit()) {
			Index += 2;

			while Index < Chars.len() && Chars[Index].is_ascii_digit() {
				Index += 1;
			}

			continue;
		}

		if Next == Some('{') {
			let (Text, End) = ExpandSnippetBraced(&Chars, Index + 2, Context);

			Out.push_str(&Text);

			Index = End;

			continue;
		}

		if matches!(Next, Some(Each) if Each.is_ascii_alphabetic() || Each == '_')
		{
			let mut End = Index + 1;

			while End < Chars.len()
				&& (Chars[End].is_ascii_alphanumeric() || Chars[End] == '_')
			{
				End += 1;
			}

			let Name:String = Chars[Index + 1..End].iter().collect();

			match ExpandSnippetVariable(&Name, Context) {
				Some(Value) => Out.push_str(&Value),

				None => {
					// Leave an unknown bare `$NAME` literal so shell-style
					// text in a snippet is not silently dropped.
					Out.push('$');

					Out.push_str(&Name);
				},
			}

			Index = End;

			continue;
		}

		Out.push('$');

		Index += 1;
	}

	Out
}

/// Reads one line/column field: a 1-based `Name` on the range or a 0-based
/// `Pointer` path that is converted to 1-based.
fn SnippetPositionOf(Range:&Value, Name:&str, Pointer:&str) -> Option<i64> {
	if let Some(Value) = Range.get(Name).and_then(Value::as_i64) {
		return Some(Value);
	}

	Range.pointer(Pointer).and_then(Value::as_i64).map(|Each| Each + 1)
}

/// Reads one 1-based range from a snippet range or a stored selection.
fn SnippetRangeOf(Range:&Value) -> Option<Value> {
	let StartLine = SnippetPositionOf(Range, "startLineNumber", "/start/line")
		.or_else(|| {
			SnippetPositionOf(Range, "startLineNumber", "/start/_line")
		});

	let StartColumn =
		SnippetPositionOf(Range, "startColumn", "/start/character").or_else(
			|| SnippetPositionOf(Range, "startColumn", "/start/_character"),
		);

	let EndLine = SnippetPositionOf(Range, "endLineNumber", "/end/line")
		.or_else(|| SnippetPositionOf(Range, "endLineNumber", "/end/_line"));

	let EndColumn = SnippetPositionOf(Range, "endColumn", "/end/character")
		.or_else(|| SnippetPositionOf(Range, "endColumn", "/end/_character"));

	match (StartLine, StartColumn, EndLine, EndColumn) {
		(Some(SL), Some(SC), Some(EL), Some(EC)) => {
			Some(json!({
				"endColumn": EC.max(1),
				"endLineNumber": EL.max(1),
				"startColumn": SC.max(1),
				"startLineNumber": SL.max(1),
			}))
		},

		_ => None,
	}
}

/// Expands `snippet` and emits `sky://editor/apply-text-edits` for `ranges`
/// (or the editor's stored selections when `ranges` is empty). Returns
/// whether Sky accepted the edit.
pub fn TryInsertSnippet(
	RunTime:&std::sync::Arc<ApplicationRunTime>,

	Parameters:&Value,
) -> Result<Value, String> {
	let State =
		&RunTime.Environment.ApplicationState.Feature.MainThread.Editors;

	let ID = KeyAt(Parameters, 0);

	let Snippet = match ArgAt(Parameters, 2, "snippet") {
		Value::String(Text) => Text,

		_ => String::new(),
	};

	let Options = ArgAt(Parameters, 4, "options");

	let RawRanges = ArgAt(Parameters, 3, "ranges");

	let mut Ranges:Vec<Value> = RawRanges
		.as_array()
		.map(|Items| {
			Items.iter().filter_map(SnippetRangeOf).collect::<Vec<Value>>()
		})
		.unwrap_or_default();

	if Ranges.is_empty() {
		if let Some(Selections) = State
			.TextEditors
			.Get(&ID)
			.and_then(|Editor| Editor.get("selections").cloned())
		{
			Ranges = Selections
				.as_array()
				.map(|Items| {
					Items
						.iter()
						.filter_map(SnippetRangeOf)
						.collect::<Vec<Value>>()
				})
				.unwrap_or_default();
		}
	}

	let URI = ResolveEditorURI(RunTime, &ID);

	if ID.is_empty() || URI.is_empty() || Ranges.is_empty() {
		return Ok(json!(false));
	}

	let Context = SnippetContext::FromURI(&URI);

	let Expanded = ExpandSnippet(&Snippet, &Context);

	let Edits:Vec<Value> = Ranges
		.iter()
		.map(|Range| {
			json!({
				"forceMoveMarkers": true,
				"range": Range,
				"text": Expanded,
			})
		})
		.collect();

	State.TextEditors.UpdateEntry(&ID, |Record| {
		Record.insert(
			"lastSnippet".to_string(),
			json!({
				"expanded": Expanded,
				"options": Options,
				"ranges": Ranges,
				"snippet": Snippet,
			}),
		);
	});

	match RunTime.Environment.ApplicationHandle.emit_to(
		"main",
		"sky://editor/apply-text-edits",
		json!({ "edits": Edits, "uri": URI }),
	) {
		Ok(()) => Ok(json!(true)),

		Err(Error) => {
			dev_log!("ipc", "warn: [tryInsertSnippet] emit failed: {}", Error);

			Ok(json!(false))
		},
	}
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
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Editors;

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
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Editors;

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
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Editors;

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
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Editors;

				let ID = KeyAt(&Parameters, 0);

				let Range = ValueAt(&Parameters, 1);

				let RevealType = ValueAt(&Parameters, 2);

				let URI = ResolveEditorURI(&run_time, &ID);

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
						Record.insert(
							"reveal".to_string(),
							json!({ "range": Range, "revealType": RevealType }),
						);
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
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Editors;

				let ID = KeyAt(&Parameters, 0);

				let VersionID = ValueAt(&Parameters, 1);

				let Edits = ValueAt(&Parameters, 2);

				let Options = ValueAt(&Parameters, 3);

				let URI = ResolveEditorURI(&run_time, &ID);

				if !ID.is_empty() {
					State.TextEditors.UpdateEntry(&ID, |Record| {
						Record.insert(
							"lastEdit".to_string(),
							json!({ "edits": Edits, "options": Options, "versionId": VersionID }),
						);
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
			effect!(run_time, { TryInsertSnippet(&run_time, &Parameters) })
		},

		"tryShowEditor" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Editors;

				let ID = KeyAt(&Parameters, 0);

				let Column = ValueAt(&Parameters, 1);

				if !ID.is_empty() {
					if !State.TextEditors.Contains(&ID) {
						State
							.TextEditors
							.Insert(ID.clone(), json!({ "id": ID }));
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
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Editors;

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
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Editors;

				let ID = KeyAt(&Parameters, 0);

				let Options = ValueAt(&Parameters, 1);

				if !ID.is_empty() {
					if !State.TextEditors.Contains(&ID) {
						State
							.TextEditors
							.Insert(ID.clone(), json!({ "id": ID }));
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
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Editors;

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
							State
								.TextEditors
								.Insert(ID.clone(), json!({ "id": ID }));
						}

						State.TextEditors.UpdateEntry(&ID, |Record| {
							Record.insert("selections".to_string(), Selections);
						});
					}
				}

				Ok(json!(null))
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

				let ID = KeyAt(&Parameters, 0);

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

				let Raw = ValueAt(&Parameters, 0);

				let IDs:Vec<String> = match &Raw {
					Value::Array(Array) => Array.iter().map(KeyText).collect(),

					Value::Null => Vec::new(),

					Other => vec![KeyText(Other)],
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

					let Dto = Tab.as_ref().map(|Tab| {
						let mut Dto = json!({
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
							Dto["input"] = Input.clone();
						}

						Dto
					});

					if State.Tabs.Remove(&ID).is_some() {
						Removed = true;
					}

					for GroupKey in State.Groups.Keys() {
						State.Groups.UpdateEntry(&GroupKey, |Group| {
							if let Some(Tabs) = Group
								.get_mut("tabs")
								.and_then(Value::as_array_mut)
							{
								Tabs.retain(|Tab| KeyText(Tab) != ID);
							}
						});
					}

					if let Some(Dto) = Dto {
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
								State.Groups.UpdateEntry(&GroupID, |Group| {
									let Active = Group
										.get("tabs")
										.and_then(Value::as_array)
										.and_then(|Tabs| Tabs.first().cloned())
										.unwrap_or(Value::Null);

									Group.insert(
										"activeTab".to_string(),
										Active,
									);
								});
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
								State.Tabs.UpdateEntry(TabID, |Tab| {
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
								});
							}

							Notifications.push(json!({
								"kind": 1,
								"groupId": GroupID,
								"index": Index,
								"tabDto": Dto,
							}));
						}
					}
				}

				for Notification in Notifications {
					let _ = crate::Vine::Client::SendNotification::Fn(
						"cocoon-main".to_string(),
						"$acceptTabOperation".to_string(),
						Notification,
					)
					.await;
				}

				// Ask Sky to actually close the workbench tabs, after the
				// ext-host close notifications are queued. The mirror above
				// already dropped them; when Sky's next tab snapshot arrives
				// it agrees with the mirror, so no duplicate
				// `$acceptTabOperation` close is emitted. A vetoed close
				// (dirty editor) makes the next snapshot re-open the tab.
				if !Requested.is_empty() {
					let _ = run_time.Environment.ApplicationHandle.emit_to(
						"main",
						"sky://editor/tab-close",
						json!({
							"preserveFocus": PreserveFocus,
							"tabIds": Requested,
							"tabs": CloseEntries,
						}),
					);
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

				let Raw = ValueAt(&Parameters, 0);

				let IDs:Vec<String> = match &Raw {
					Value::Array(Array) => Array.iter().map(KeyText).collect(),

					Value::Null => Vec::new(),

					Other => vec![KeyText(Other)],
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

						let Dto = Tab.as_ref().map(|Tab| {
							let mut Dto = json!({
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
								Dto["input"] = Input.clone();
							}

							Dto
						});

						if State.Tabs.Remove(&TabID).is_some() {
							Handled = true;
						}

						if let Some(Dto) = Dto {
							Notifications.push(json!({
								"kind": 1,
								"groupId": ID.clone(),
								"index": Index,
								"tabDto": Dto,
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
						State.Groups.UpdateEntry(&ID, |Group| {
							Group.insert("activeTab".to_string(), Value::Null);

							Group.insert("tabs".to_string(), json!([]));
						});
					}
				}

				for Notification in Notifications {
					let _ = crate::Vine::Client::SendNotification::Fn(
						"cocoon-main".to_string(),
						"$acceptTabOperation".to_string(),
						Notification,
					)
					.await;
				}

				// Ask Sky to close every tab in the requested groups and drop
				// the emptied groups (the last root group is kept by the
				// workbench), after the per-tab `$acceptTabOperation` closes
				// above mirror vanilla `closeAllEditors()`. The group-removal
				// notification comes from Sky's next snapshot, so the ext host
				// sees the tab closes before the structural resync.
				if !Requested.is_empty() {
					let _ = run_time.Environment.ApplicationHandle.emit_to(
						"main",
						"sky://editor/tab-group-close",
						json!({
							"groupIds": Requested,
							"groups": CloseGroups,
							"preserveFocus": PreserveFocus,
						}),
					);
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
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Editors;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State.Insets.Insert(
						Handle.clone(),
						json!({
							"editorId": KeyAt(&Parameters, 1),
							"extensionId": ValueAt(&Parameters, 6),
							"extensionLocation": ValueAt(&Parameters, 7),
							"handle": Handle.clone(),
							"height": ValueAt(&Parameters, 4),
							"html": "",
							"line": ValueAt(&Parameters, 3),
							"messages": [],
							"options": ValueAt(&Parameters, 5),
							"uri": ValueAt(&Parameters, 2),
						}),
					);

					let _ = run_time.Environment.ApplicationHandle.emit_to(
						"main",
						"sky://editor/inset-created",
						json!({
							"editorId": KeyAt(&Parameters, 1),
							"extensionId": ValueAt(&Parameters, 6),
							"extensionLocation": ValueAt(&Parameters, 7),
							"handle": Handle,
							"height": ValueAt(&Parameters, 4),
							"html": "",
							"line": ValueAt(&Parameters, 3),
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
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Editors;

				let Handle = KeyAt(&Parameters, 0);

				if State.Insets.Remove(&Handle).is_some() {
					let _ = run_time.Environment.ApplicationHandle.emit_to(
						"main",
						"sky://editor/inset-disposed",
						json!({ "handle": Handle }),
					);
				}

				Ok(json!(null))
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

					let _ = run_time.Environment.ApplicationHandle.emit_to(
						"main",
						"sky://editor/inset-message",
						json!({ "handle": Handle, "message": Message }),
					);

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

				let Handle = KeyAt(&Parameters, 0);

				let HTML = ValueAt(&Parameters, 1);

				if !Handle.is_empty() {
					if State.Insets.UpdateEntry(&Handle, |Inset| {
						Inset.insert("html".to_string(), HTML.clone());
					}) {
						let _ = run_time.Environment.ApplicationHandle.emit_to(
							"main",
							"sky://editor/inset-set-html",
							json!({ "handle": Handle, "html": HTML }),
						);
					}
				}

				Ok(json!(null))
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

				let Handle = KeyAt(&Parameters, 0);

				let Options = ValueAt(&Parameters, 1);

				if !Handle.is_empty() {
					if State.Insets.UpdateEntry(&Handle, |Inset| {
						Inset.insert("options".to_string(), Options.clone());
					}) {
						let _ = run_time.Environment.ApplicationHandle.emit_to(
							"main",
							"sky://editor/inset-set-options",
							json!({ "handle": Handle, "options": Options }),
						);
					}
				}

				Ok(json!(null))
			})
		},

		_ => None,
	}
}
