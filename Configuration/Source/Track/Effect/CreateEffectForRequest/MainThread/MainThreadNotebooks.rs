//! # CreateEffectForRequest::MainThread::MainThreadNotebooks: stateful notebook family
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: true for the MainThread notebook methods
//!   (`tryCreateNotebook`, `tryOpenNotebook`, `trySaveNotebook`,
//!   `tryShowNotebookDocument`, the kernel lifecycle methods, the notebook
//!   execution methods, serializer and cell-status-bar provider registrations
//!   and both notebook `postMessage` shapes). The close-notebook eviction
//!   effect is the standalone `CloseNotebook(run_time, parameters)` function,
//!   not a MainThread wire method: Sky's `sky:notebook:closed` IPC arm calls it
//!   directly.
//! - `CreateEffect<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for each claimed method, or returns `None`
//!   when the method is not in the set.
//! - `MUST` keep real state in `ApplicationState.Feature.MainThread.Notebooks`:
//!   documents (cells, dirty flag, version), editors, kernels, detection tasks,
//!   source-action providers, executions, variables, serializers,
//!   cell-status-bar providers and posted messages.
//! - `MUST` route to Sky where a channel exists: `tryCreateNotebook` returns a
//!   fresh `untitled` URI, `tryOpenNotebook` returns the canonical URI and
//!   registers the document, `trySaveNotebook` requests `sky://workspace/save`,
//!   and `tryShowNotebookDocument` emits `sky://editor/openDocument` and
//!   returns the minted editor id. Opening or creating a document emits
//!   `sky://notebook/opened` with `{ uri, viewType, cells, metadata }`;
//!   `closeNotebook` emits `sky://notebook/closed`; per-cell status-bar pulls
//!   emit `sky://notebook/cell-status-bar`.
//! - `MUST` answer awaited calls with typed values: `tryCreateNotebook` and
//!   `tryOpenNotebook` return URI components, `tryShowNotebookDocument` returns
//!   an editor id, `trySaveNotebook` returns a boolean, and every notification
//!   returns `null` (not `false`).
//! - `MUST` record a document lifecycle state in `Document.state`: `opened`
//!   (created or opened, no serializer content yet), `hydrated` (serializer
//!   cells/metadata stored), `edited` (cells or outputs changed through
//!   `ApplyNotebookDocumentChanges`/`updateExecution`), `saved`
//!   (`trySaveNotebook`/`SaveNotebook` succeeded) and removed on
//!   `closeNotebook`. `trySaveNotebook` serializes the stored document through
//!   the matching serializer (`ExtHostNotebook$notebookToData`) and sends the
//!   real bytes (`{ uri, bytes, versionId, viewType }`) to Sky's
//!   `sky://workspace/save`; the dirty/version update and the
//!   `acceptDirtyStateChanged`/`acceptModelSaved` notifications happen only
//!   after Sky acknowledges the save. A failed or absent serializer falls back
//!   to the URI-only save request.
//! - `MUST` pull kernel source actions through
//!   `ExtHostNotebookKernels$provideKernelSourceActions` when a provider is
//!   registered or its change event fires (cached in
//!   `Notebooks.KernelSourceActions[handle]` as `{ handle, actions, updatedAt
//!   }`, with the change counter under `events:<eventHandle>`), pull notebook
//!   variables through `ExtHostNotebookKernels$provideVariables` on
//!   `variablesUpdated` (the ext host streams each variable back through
//!   `receiveVariable` into `Notebooks.Variables[requestId]`), and send
//!   renderer-to-extension messages through
//!   `ExtHostNotebookRenderers$postRendererMessage`.
//! - `MUST` mirror document/editor lifecycle to the ext host through Cocoon
//!   reverse notifications: `tryCreateNotebook`/`tryOpenNotebook` send
//!   `ExtHostNotebook$acceptDocumentAndEditorsDelta` with `addedDocuments`
//!   whose `cells` are the stored document cells mapped to the ext-host
//!   `NotebookCellDto` shape (handle, cell URI, eol, source lines, language,
//!   mime, cellKind, outputs, metadata and internalMetadata/executionSummary);
//!   `tryShowNotebookDocument` sends the delta with `addedEditors`,
//!   `visibleEditors`, `newActiveEditor` and, when it created the document,
//!   `addedDocuments`; `trySaveNotebook` sends
//!   `ExtHostNotebookDocuments$acceptDirtyStateChanged(uri, false)` and
//!   `ExtHostNotebookDocuments$acceptModelSaved(uri)`.
//! - `updateExecution` projects its edits back into the stored document's
//!   cells: `editType` 1 (`outputs`, keyed by `cellHandle`) replaces or appends
//!   the matched cell's `outputs`, `editType` 2 (`outputItems`, keyed by
//!   `outputId`) replaces or appends the matching output's `items`, and
//!   `editType` 3 (`executionState`) merges `executionOrder`/`runStartTime`/
//!   `didPause`/`isPaused` into the cell's `executionSummary` (and an existing
//!   `internalMetadata` object) and mirrors it as a
//!   `NotebookCellsChangeType.ChangeCellInternalMetadata` (kind 12) raw event.
//!   `createExecution` registers a minimal synthetic document when the
//!   execution's URI is not in `Notebooks.Documents`, so its later
//!   output/execution updates still project; cells are appended on demand for
//!   the execution's cell handle. `completeExecution` also merges
//!   `runEndTime`/`lastRunSuccess`/`error` into the cell's `executionSummary`
//!   and emits a kind 12 raw event.
//! - `removeKernel` removes the kernel, its messages and source actions and
//!   drops cell/notebook executions whose `controllerId` equals the removed
//!   kernel's `id`.
//! - `MUST` mirror kernel lifecycle to Sky through
//!   `sky://notebook/kernel-registered` (`addKernel`, payload `{ handle,
//!   ...kernel data }`), `sky://notebook/kernel-updated` (`updateKernel`, the
//!   merged kernel with `handle`), `sky://notebook/kernel-removed`
//!   (`removeKernel`, `{ handle }`) and `sky://notebook/kernel-affinity`
//!   (`updateNotebookPriority`, `{ handle, uri, priority }`); Sky registers
//!   each kernel with the workbench `INotebookKernelService`, applies its
//!   metadata/affinity and drives execution/cancellation from the kernel
//!   object.
//! - `MUST` normalize serializer `NotebookData` output items: every item's
//!   `valueBytes` (or textual `value`) becomes a canonical base64 string under
//!   `valueBytes`; the Cocoon `Reverse` routes revive it into a `VSBuffer`
//!   (`valueBytes.buffer`) for the ext-host `NotebookCellOutputItem.to` shape
//!   and for `$acceptDocumentAndEditorsDelta` cells.
//! - `tryOpenNotebook`/`tryShowNotebookDocument` hydrate a newly created
//!   `file:` document through the matching registered serializer: bytes are
//!   read through the file service (`Reader::ReadFile`), the ext host is called
//!   through `ExtHostNotebook$dataToNotebook`, and the normalized
//!   cells/metadata are stored before the document is announced. Cell
//!   status-bar providers matching the document `viewType` are pulled through
//!   `ExtHostNotebook$provideNotebookCellStatusBarItems`, and each returned
//!   `cacheId` is released through
//!   `ExtHostNotebook$releaseNotebookCellStatusBarItems` after the
//!   `sky://notebook/cell-status-bar` emit.
//! - `closeNotebook` evicts the document, its editors, its cell and notebook
//!   executions, then sends `ExtHostNotebook$acceptDocumentAndEditorsDelta`
//!   with `removedDocuments`/`removedEditors` and emits
//!   `sky://notebook/closed`.
//! - `tryShowNotebookDocument` emits `sky://notebook/editor-properties-changed`
//!   with `{ editorId, uri, viewType, selections, visibleRanges, options,
//!   viewColumn }` for the stored editor, so Sky can forward
//!   `ExtHostNotebookEditors$acceptEditorPropertiesChanged` (state machine:
//!   `NotebookEditorOpened` -> `PropertiesChanged` -> `Notified`).
//!   `updateExecution` bumps the document version and, after projecting its
//!   output edits into the stored cells, emits
//!   `sky://notebook/document-changed` with `{ uri, versionId, dirty, metadata,
//!   rawEvents }`; each projected edit becomes a
//!   `NotebookCellsChangeType.Output` (kind 8, `index`/`outputs`/`append`),
//!   `OutputItem` (kind 9, `index`/`outputId`/`outputItems`/`append`) or
//!   `ChangeCellInternalMetadata` (kind 12, `index`/`internalMetadata`) raw
//!   event for Sky's `ExtHostNotebookDocuments$acceptModelChanged` sender. Both
//!   channels have generated `SkyEvent` variants
//!   (`NotebookEditorPropertiesChanged`/`NotebookDocumentChanged`) and are
//!   emitted here as literal wire names. Workbench cell edits, moves and
//!   language/mime/metadata changes are converted to
//!   `NotebookCellsChangedEventDto` kinds 1/2/5/7/10/12/13 by Sky's
//!   `InstallNotebooks` workbench-model listeners (kind 11 becomes the
//!   `newMetadata` argument); those edits do not round-trip through Mountain.
//! - Refuses an empty kernel/execution handle by dropping the update
//!   (mechanism: `if` guards).
//!
//! ## Limits
//!
//! - Notebook execution output and execution state are recorded on the
//!   execution record and projected into stored document cells by
//!   `updateExecution`/`completeExecution`; a document that is not in
//!   `Notebooks.Documents` is created as a minimal synthetic document with
//!   cells appended on demand for the execution's cell handle. A cell that
//!   already exists in a real document is never appended implicitly: an unknown
//!   cell handle in a known document is skipped. Raw event indices are the
//!   synthetic cell's position in the stored document, so for a synthetic
//!   document the workbench model index is only correct when the handle order
//!   matches the document order.
//! - Kernel/execution/renderer state is stored in Mountain; the events emitted
//!   to Sky are document open/close, cell status bar, editor properties,
//!   document changes and the four kernel lifecycle channels
//!   (`sky://notebook/kernel-registered|updated|removed|affinity`). Kernel
//!   selection and execution are workbench-owned: Sky registers the kernel with
//!   `INotebookKernelService`, forwards `$acceptNotebookAssociation` to Cocoon
//!   and calls `ExtHostNotebookKernels$executeCells`/`$cancelCells` through
//!   `cocoon:request`; Mountain does not store the selected kernel.
//!   `trySaveNotebook` serializes through `ExtHostNotebook$notebookToData` and
//!   sends the real bytes in the `sky://workspace/save` payload; when no
//!   serializer matches or serialization fails, the URI alone is sent (Sky
//!   saves by URI).
//! - Serializer selection matches the document `viewType` first, then the
//!   registration's `filenamePattern`, then (when no viewType is known) the
//!   sole registered serializer; an unmatched document opens with zero cells.
//!   Only `file:` URIs are hydrated: a URI with `scheme: "file"`, a
//!   `file://` string, or a bare absolute `/path` is read through
//!   `Reader::ReadFile`. `untitled:` notebooks are created empty by
//!   `tryCreateNotebook`, and `vscode-remote:`, `vscode-notebook-cell:`,
//!   `memfs:` and every other scheme return `None` from `ReadNotebookBytes`
//!   with a warning in the `ipc` log, so those documents stay empty. Extending
//!   hydration to a scheme would need a file-service reader for it; a failed
//!   read or serializer reply also leaves the document empty.
//! - Status-bar cache ids are released immediately after the
//!   `sky://notebook/cell-status-bar` emit (the mirror is fire-and-forget, so a
//!   Sky consumer must read the emitted payload); a provider pull failure skips
//!   that cell/provider silently.
//! - `addedDocuments` cells are mapped from stored document cells; a document
//!   created by `tryOpenNotebook`/`tryShowNotebookDocument` before content is
//!   stored opens with zero cells until `ApplyNotebookDocumentChanges` or the
//!   output projector populates them. A stored cell's `handle` is preserved
//!   when present and otherwise defaults to its cell index; a missing cell URI
//!   is synthesized as `vscode-notebook-cell:<notebook path>/cell-<index>`.
//! - `ExtHostNotebookEditors$acceptEditorPropertiesChanged`/
//!   `$acceptEditorViewColumns`, `ExtHostNotebookDocuments$acceptModelChanged`,
//!   `ExtHostNotebookKernels$acceptNotebookAssociation` and
//!   `$acceptKernelMessageFromRenderer` routes exist in Cocoon. Mountain emits
//!   editor properties only when an editor is opened (`tryShowNotebookDocument`
//!   also mirrors the editor's numeric view column through
//!   `ExtHostNotebookEditors$acceptEditorViewColumns`) and emits document
//!   changes only for output projections in `updateExecution`; workbench-driven
//!   cell text edits, cell moves, language/mime/metadata changes and
//!   selection/visible-range changes made in Sky are forwarded by Sky's
//!   `InstallNotebooks` directly to Cocoon (`cocoon:notify`), not round-tripped
//!   through Mountain: workbench `INotebookService` models get an
//!   `onDidChangeContent` listener that converts raw events to
//!   `NotebookCellsChangedEventDto` kinds 1/2/5/7/10/12/13 and sends
//!   `ExtHostNotebookDocuments$acceptModelChanged` with the workbench
//!   `versionId` and `NotebookModelResolver.isDirty(uri)`; kind 11 becomes the
//!   `newMetadata` argument and kinds 8/9 stay on Mountain's
//!   `sky://notebook/document-changed` projection.
//!   `ExtHostNotebookEditors$acceptEditorPropertiesChanged` accepts only
//!   `selections`/`visibleRanges`; the emitted `options`/`viewColumn` fields
//!   have no ext-host properties-changed field (view column goes through
//!   `$acceptEditorViewColumns`).
//!   `ExtHostNotebookKernels$acceptNotebookAssociation` is sent by Sky from
//!   `INotebookKernelService.onDidChangeSelectedNotebooks` (Mountain has no
//!   selection state); `$acceptKernelMessageFromRenderer` is sent by Sky's
//!   `cel:notebook:kernel-message` listener. Kernel source actions and
//!   variables are pulled into Mountain state (there is no dedicated
//!   `sky://notebook/*` channel for them; Sky pulls them through the
//!   `sky:notebook:provideKernelSourceActions`/`sky:notebook:provideVariables`
//!   IPC commands). A renderer `postMessage` from the ext host is stored in
//!   `Notebooks.RendererMessages` keyed by renderer id; Sky renderers post back
//!   through the `sky:notebook:postRendererMessage` IPC command
//!   (`ExtHostNotebookRenderers$postRendererMessage`). `closeNotebook` is
//!   triggered by Sky's `cel:notebook:close` -> `sky:notebook:closed` IPC
//!   command (there is no ext-host MainThread close method).

use std::{path::PathBuf, sync::Arc};

use base64::{Engine as _, engine::general_purpose::STANDARD as B64};
use Common::{
	Environment::Requires::Trait as _,
	FileSystem::Reader,
	IPC::SkyEvent,
};
use serde_json::{Value, json};
use tauri::{Emitter, Manager, Runtime};

use crate::{
	ApplicationState::State::FeatureState::MainThreadFeatures::NotebookState,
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
	Raw.get("value")
		.and_then(Value::as_array)
		.cloned()
		.or_else(|| Raw.as_array().cloned())
		.unwrap_or_default()
}

/// Sends one notebook acceptance notification to the extension host.
async fn NotifyExtHost(Method:&str, Parameters:Value) {
	let _ = crate::Vine::Client::SendNotification::Fn(
		"cocoon-main".to_string(),
		Method.to_string(),
		Parameters,
	)
	.await;
}

/// Emits one notebook editor's properties so Sky can forward
/// `ExtHostNotebookEditors$acceptEditorPropertiesChanged` (selections and
/// visible ranges) and `$acceptEditorViewColumns` (view column). The wire
/// channel is a literal wire name matching the generated
/// `SkyEvent::NotebookEditorPropertiesChanged` variant.
fn EmitNotebookEditorProperties(
	run_time:&Arc<ApplicationRunTime>,

	EditorID:&str,

	URI:&Value,

	ViewType:&str,

	Editor:&Value,
) {
	let _ = run_time.Environment.ApplicationHandle.emit(
		"sky://notebook/editor-properties-changed",
		json!({
			"editorId": EditorID,
			"options": Editor
				.get("options")
				.cloned()
				.unwrap_or_else(|| json!({})),
			"selections": Editor
				.get("selections")
				.cloned()
				.unwrap_or_else(|| json!([])),
			"uri": URI,
			"viewColumn": Editor
				.get("viewColumn")
				.cloned()
				.unwrap_or(Value::Null),
			"viewType": ViewType,
			"visibleRanges": Editor
				.get("visibleRanges")
				.cloned()
				.unwrap_or_else(|| json!([])),
		}),
	);
}

/// Emits one notebook document change batch (`rawEvents`) so Sky can forward
/// `ExtHostNotebookDocuments$acceptModelChanged`. The wire channel is a
/// literal wire name matching the generated
/// `SkyEvent::NotebookDocumentChanged` variant.
fn EmitNotebookDocumentChanged(
	run_time:&Arc<ApplicationRunTime>,

	Key:&str,

	Document:&Value,

	RawEvents:Vec<Value>,
) {
	let _ = run_time.Environment.ApplicationHandle.emit(
		"sky://notebook/document-changed",
		json!({
			"dirty": Document
				.get("dirty")
				.and_then(Value::as_bool)
				.unwrap_or(true),
			"metadata": Document
				.get("metadata")
				.cloned()
				.unwrap_or_else(|| json!({})),
			"rawEvents": RawEvents,
			"uri": Document
				.get("uri")
				.cloned()
				.unwrap_or_else(|| json!(Key)),
			"versionId": Document
				.get("version")
				.cloned()
				.unwrap_or_else(|| json!(1)),
		}),
	);
}

/// Sends one reverse request to the extension host and maps failures to text.
async fn ReverseRequest(
	run_time:&Arc<ApplicationRunTime>,

	Method:&str,

	Parameters:Value,

	Timeout:u64,
) -> Result<Value, String> {
	crate::Vine::Client::SendRequest::Fn(
		"cocoon-main",
		Method.to_string(),
		Parameters,
		Timeout,
	)
	.await
	.map_err(|Error| format!("{}: {:?}", Method, Error))
}

/// Converts a stored provider handle key into the numeric handle the vanilla
/// ext-host maps expect, keeping the raw text when it is not numeric.
fn HandleValue(Text:&str) -> Value {
	match Text.parse::<u64>() {
		Ok(Number) => json!(Number),

		Err(_) => json!(Text),
	}
}

/// Decodes a buffer-shaped JSON value into bytes: padded base64 string, byte
/// array, numeric-key map (JSON.stringify of a `Uint8Array`) or an envelope
/// (`buffer`/`valueBytes`/`bytes`/`base64`/`data`/`value`).
fn BytesOf(Raw:&Value) -> Option<Vec<u8>> {
	match Raw {
		Value::String(Text) => {
			let Compact:String = Text
				.chars()
				.filter(|Character| !Character.is_whitespace())
				.collect();

			let LooksBase64 = !Compact.is_empty()
				&& Compact.len() % 4 == 0
				&& Compact.chars().all(|Character| {
					Character.is_ascii_alphanumeric()
						|| Character == '+'
						|| Character == '/'
						|| Character == '='
				});

			if LooksBase64 {
				Some(
					B64.decode(&Compact)
						.unwrap_or_else(|_| Text.as_bytes().to_vec()),
				)
			} else {
				Some(Text.as_bytes().to_vec())
			}
		},

		Value::Array(Items) => {
			if Items.iter().all(Value::is_number) {
				Some(
					Items
						.iter()
						.filter_map(Value::as_u64)
						.map(|Number| Number as u8)
						.collect(),
				)
			} else {
				None
			}
		},

		Value::Object(Object) => {
			let NumericKeys = !Object.is_empty()
				&& Object.keys().all(|Key| {
					Key.chars().all(|Character| Character.is_ascii_digit())
				});

			if NumericKeys {
				let Length = Object
					.keys()
					.filter_map(|Key| Key.parse::<usize>().ok())
					.max()
					.map(|Maximum| Maximum + 1)
					.unwrap_or(0);

				let mut Bytes = vec![0u8; Length];

				for (Key, Field) in Object {
					if let Ok(Index) = Key.parse::<usize>() {
						if Index < Length {
							Bytes[Index] = Field.as_u64().unwrap_or(0) as u8;
						}
					}
				}

				return Some(Bytes);
			}

			for Field in [
				"buffer",
				"valueBytes",
				"ValueBytes",
				"bytes",
				"base64",
				"data",
				"value",
				"Value",
			] {
				if let Some(Inner) = Object.get(Field) {
					if let Some(Bytes) = BytesOf(Inner) {
						return Some(Bytes);
					}
				}
			}

			None
		},

		_ => None,
	}
}

/// Base64-encodes a buffer-shaped value (the canonical JSON wire form).
fn Base64Of(Raw:&Value) -> Option<String> {
	BytesOf(Raw).map(|Bytes| B64.encode(Bytes))
}

/// Converts a stored notebook cell into the ext-host `NotebookCellData` DTO
/// shape (`ExtHostNotebook$notebookToData` input): textual `source`,
/// `language`, numeric `cellKind`, outputs keyed by `outputId`/`items` and
/// `executionSummary` carried as `internalMetadata`.
fn SerializerCellOf(Cell:&Value) -> Value {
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

/// Normalizes one notebook output item to `{ mime, valueBytes: "<base64>" }`.
fn NormalizeOutputItem(Item:&Value) -> Value {
	let mut Out = Item.clone();

	let Source = Item
		.get("valueBytes")
		.or_else(|| Item.get("ValueBytes"))
		.or_else(|| Item.get("value"))
		.or_else(|| Item.get("Value"));

	if let Some(Source) = Source {
		if let Some(Encoded) = Base64Of(Source) {
			if let Some(Object) = Out.as_object_mut() {
				Object.insert("valueBytes".to_string(), json!(Encoded));

				Object.remove("value");

				Object.remove("Value");

				Object.remove("ValueBytes");
			}
		}
	}

	Out
}

/// Normalizes a serializer `NotebookData` (cells/output items) to the
/// canonical JSON shape: every output item's `valueBytes` is base64 text.
fn NormalizeNotebookData(Raw:&Value) -> Value {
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

	let mut NormalizedCells:Vec<Value> = Vec::with_capacity(Cells.len());

	for Cell in Cells {
		let mut CellOut = Cell.clone();

		let Outputs = Cell
			.get("outputs")
			.and_then(Value::as_array)
			.cloned()
			.unwrap_or_default();

		let mut NormalizedOutputs:Vec<Value> =
			Vec::with_capacity(Outputs.len());

		for Output in Outputs {
			let mut OutputOut = Output.clone();

			let Items = Output
				.get("items")
				.and_then(Value::as_array)
				.cloned()
				.unwrap_or_default();

			let NormalizedItems:Vec<Value> =
				Items.iter().map(NormalizeOutputItem).collect();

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

/// Matches one notebook `filenamePattern` against a URI/path.
fn PatternMatches(Pattern:&Value, Candidate:&str) -> bool {
	match Pattern {
		Value::String(Text) => {
			match globset::Glob::new(Text) {
				Ok(Glob) => Glob.compile_matcher().is_match(Candidate),

				Err(_) => false,
			}
		},

		Value::Object(Object) => {
			let Include = Object
				.get("include")
				.map(|Each| PatternMatches(Each, Candidate))
				.unwrap_or(false);

			let Exclude = Object
				.get("exclude")
				.map(|Each| PatternMatches(Each, Candidate))
				.unwrap_or(false);

			Include && !Exclude
		},

		_ => false,
	}
}

/// Resolves the registered serializer handle for `ViewType`/`URI`.
fn SerializerFor(
	State:&NotebookState,

	ViewType:&str,

	URI:&str,
) -> Option<(String, String)> {
	let Path = URI.split('?').next().unwrap_or(URI);

	let mut Fallback:Option<(String, String)> = None;

	for Key in State.Serializers.Keys() {
		let Some(Entry) = State.Serializers.Get(&Key) else {
			continue;
		};

		let EntryViewType = Entry
			.get("viewType")
			.or_else(|| Entry.get("notebookType"))
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string();

		if !ViewType.is_empty()
			&& !EntryViewType.is_empty()
			&& EntryViewType != ViewType
		{
			continue;
		}

		if !ViewType.is_empty() && EntryViewType == ViewType {
			return Some((Key, EntryViewType));
		}

		if let Some(Registration) = Entry.get("registration") {
			let Patterns = Registration
				.get("filenamePattern")
				.and_then(Value::as_array)
				.cloned()
				.unwrap_or_default();

			if Patterns.iter().any(|Pattern| {
				PatternMatches(Pattern, Path) || PatternMatches(Pattern, URI)
			}) {
				return Some((Key, EntryViewType));
			}
		}

		if Fallback.is_none() {
			Fallback = Some((Key, EntryViewType));
		}
	}

	if ViewType.is_empty() { Fallback } else { None }
}

/// Reads the bytes behind a `file:` notebook URI through the file service.
async fn ReadNotebookBytes(
	run_time:&Arc<ApplicationRunTime>,

	URI:&str,

	Components:&Value,
) -> Option<Vec<u8>> {
	let Scheme = Components.get("scheme").and_then(Value::as_str).unwrap_or("");

	let IsFile = URI.starts_with("file://")
		|| Scheme == "file"
		|| (Components.is_string() && URI.starts_with('/'));

	if !IsFile {
		dev_log!(
			"ipc",
			"warn: [Notebooks] hydration skipped for non-file notebook URI \
			 '{}' (scheme '{}'): only file: notebooks are hydrated",
			URI,
			Scheme
		);

		return None;
	}

	let URI_Text = if URI.starts_with("file://") {
		URI.to_string()
	} else if URI.starts_with('/') {
		format!("file://{}", URI)
	} else {
		format!("file:///{}", URI)
	};

	let Path:PathBuf =
		crate::Track::Effect::CreateEffectForRequest::Utilities::Params::StripFileURI(
			&URI_Text,
		);

	let FsReader:Arc<dyn Reader::Trait> = run_time.Environment.Require();

	FsReader.ReadFile(&Path).await.ok()
}

/// Deserializes a newly opened notebook through the matching ext-host
/// serializer (`ExtHostNotebook$dataToNotebook`) and stores the normalized
/// cells/metadata on the document.
async fn HydrateNotebook(
	run_time:&Arc<ApplicationRunTime>,

	Key:&str,

	URI:&Value,

	ViewType:&str,
) -> Option<Value> {
	let State =
		&run_time.Environment.ApplicationState.Feature.MainThread.Notebooks;

	let (Handle, SerializerViewType) = SerializerFor(State, ViewType, Key)?;

	let Bytes = ReadNotebookBytes(run_time, Key, URI).await?;

	let Answer = ReverseRequest(
		run_time,
		"ExtHostNotebook$dataToNotebook",
		json!([HandleValue(&Handle), { "buffer": B64.encode(&Bytes) }]),
		15000,
	)
	.await
	.ok()?;

	let Normalized = NormalizeNotebookData(&Answer);

	let Cells = Normalized.get("cells").cloned().unwrap_or_else(|| json!([]));

	let Metadata =
		Normalized.get("metadata").cloned().unwrap_or_else(|| json!({}));

	State.Documents.UpdateEntry(Key, |Document| {
		Document.insert("cells".to_string(), Cells.clone());

		Document.insert("metadata".to_string(), Metadata.clone());

		if !SerializerViewType.is_empty() {
			Document.insert("viewType".to_string(), json!(SerializerViewType));
		}

		Document.insert("hydratedAt".to_string(), json!(NowMillis()));

		Document.insert("state".to_string(), json!("hydrated"));
	});

	let _ = URI;

	Some(Normalized)
}

/// Environment-based hydration helper for
/// `NotebookProvider::OpenNotebookDocument`: resolves the managed run time,
/// deserializes a `file:` notebook through the matching serializer and pulls
/// its cell status-bar items.
pub async fn HydrateNotebookFromEnvironment(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	Key:&str,

	URI:&Value,

	ViewType:&str,
) -> Option<Value> {
	let RunTime = Environment
		.ApplicationHandle
		.try_state::<Arc<ApplicationRunTime>>()
		.map(|State| State.inner().clone())?;

	let Normalized = HydrateNotebook(&RunTime, Key, URI, ViewType).await;

	if Normalized.is_some() {
		let StatusViewType = Environment
			.ApplicationState
			.Feature
			.MainThread
			.Notebooks
			.Documents
			.Get(Key)
			.and_then(|Document| {
				Document
					.get("viewType")
					.and_then(Value::as_str)
					.map(str::to_string)
			})
			.unwrap_or_else(|| ViewType.to_string());

		ProvideCellStatusBar(&RunTime, Key, URI, &StatusViewType).await;
	}

	Normalized
}

/// Monotonic counter for notebook variable pull request identifiers.
static NextVariablesRequestID:std::sync::atomic::AtomicU64 =
	std::sync::atomic::AtomicU64::new(1);

/// Pulls the kernel source actions for one provider handle through
/// `ExtHostNotebookKernels$provideKernelSourceActions` and stores them under
/// `Notebooks.KernelSourceActions[handle]`.
async fn PullKernelSourceActions(
	run_time:&Arc<ApplicationRunTime>,

	Handle:&str,
) -> Vec<Value> {
	let State =
		&run_time.Environment.ApplicationState.Feature.MainThread.Notebooks;

	let Answer = ReverseRequest(
		run_time,
		"ExtHostNotebookKernels$provideKernelSourceActions",
		json!([HandleValue(Handle)]),
		5000,
	)
	.await
	.unwrap_or_else(|_| json!([]));

	let Actions = Answer
		.as_array()
		.cloned()
		.or_else(|| Answer.get("value").and_then(Value::as_array).cloned())
		.unwrap_or_default();

	State.KernelSourceActions.Insert(
		Handle.to_string(),
		json!({
			"actions": Actions,
			"handle": HandleValue(Handle),
			"updatedAt": NowMillis(),
		}),
	);

	Actions
}

/// Pulls notebook variables for one kernel through
/// `ExtHostNotebookKernels$provideVariables`; each variable arrives back
/// through `receiveVariable` and is appended to
/// `Notebooks.Variables[requestId]`.
async fn PullKernelVariables(
	run_time:&Arc<ApplicationRunTime>,

	Handle:&str,

	RequestID:&str,

	NotebookURI:&Value,

	ParentID:Value,

	Kind:&str,

	Start:u64,
) -> Vec<Value> {
	let State =
		&run_time.Environment.ApplicationState.Feature.MainThread.Notebooks;

	State.Variables.Insert(RequestID.to_string(), json!([]));

	let _ = ReverseRequest(
		run_time,
		"ExtHostNotebookKernels$provideVariables",
		json!([
			HandleValue(Handle),
			RequestID,
			NotebookURI,
			ParentID,
			Kind,
			Start
		]),
		15000,
	)
	.await;

	State
		.Variables
		.Get(RequestID)
		.and_then(|Stored| Stored.as_array().cloned())
		.unwrap_or_default()
}

/// Sends one renderer-to-extension message through
/// `ExtHostNotebookRenderers$postRendererMessage(editorId, rendererId,
/// message)`.
pub async fn PostRendererMessage(
	run_time:&Arc<ApplicationRunTime>,

	EditorID:&str,

	RendererID:&str,

	Message:Value,
) -> Result<Value, String> {
	let _ = run_time;

	let _ = crate::Vine::Client::SendNotification::Fn(
		"cocoon-main".to_string(),
		"ExtHostNotebookRenderers$postRendererMessage".to_string(),
		json!([EditorID, RendererID, Message]),
	)
	.await;

	Ok(json!(null))
}

/// Public entry point for Sky: pulls kernel source actions for `Handle`.
pub async fn ProvideKernelSourceActions(
	run_time:&Arc<ApplicationRunTime>,

	Handle:&str,
) -> Result<Value, String> {
	Ok(json!(PullKernelSourceActions(run_time, Handle).await))
}

/// Public entry point for Sky: pulls notebook variables for `Handle`.
pub async fn ProvideVariables(
	run_time:&Arc<ApplicationRunTime>,

	Handle:&str,

	RequestID:&str,

	NotebookURI:Value,

	ParentID:Value,

	Kind:&str,

	Start:u64,
) -> Result<Value, String> {
	Ok(json!(
		PullKernelVariables(
			run_time,
			Handle,
			RequestID,
			&NotebookURI,
			ParentID,
			Kind,
			Start,
		)
		.await
	))
}

/// Serializes the stored notebook document through its matching serializer
/// (`ExtHostNotebook$notebookToData`) and sends the real bytes to Sky's
/// `sky://workspace/save` request; marks the document saved and mirrors the
/// dirty/saved transition to the ext host only after Sky acknowledges.
pub async fn SaveNotebook(
	run_time:&Arc<ApplicationRunTime>,

	URI:&Value,
) -> Result<bool, String> {
	let State =
		&run_time.Environment.ApplicationState.Feature.MainThread.Notebooks;

	let Key = KeyText(URI);

	if Key.is_empty() {
		return Ok(false);
	}

	let Some(Document) = State.Documents.Get(&Key) else {
		return Ok(false);
	};

	let ViewType = Document
		.get("viewType")
		.and_then(Value::as_str)
		.unwrap_or("")
		.to_string();

	let Version = Document.get("version").and_then(Value::as_u64).unwrap_or(0);

	let Serialized =
		if let Some((Handle, _)) = SerializerFor(State, &ViewType, &Key) {
			let Cells:Vec<Value> = Document
				.get("cells")
				.and_then(Value::as_array)
				.map(|Cells| Cells.iter().map(SerializerCellOf).collect())
				.unwrap_or_default();

			let Data = json!({
				"cells": Cells,
				"metadata": Document
					.get("metadata")
					.cloned()
					.unwrap_or_else(|| json!({})),
			});

			ReverseRequest(
				run_time,
				"ExtHostNotebook$notebookToData",
				json!([HandleValue(&Handle), Data]),
				15000,
			)
			.await
			.ok()
			.and_then(|Answer| Base64Of(&Answer))
		} else {
			None
		};

	let Payload = match &Serialized {
		Some(Bytes) => {
			json!({
				"bytes": Bytes,
				"dirty": false,
				"uri": URI,
				"versionId": Version,
				"viewType": ViewType,
			})
		},

		None => URI.clone(),
	};

	if let Err(Error) =
		crate::Environment::UserInterfaceProvider::SendUserInterfaceRequest(
			&run_time.Environment,
			"sky://workspace/save",
			Payload,
		)
		.await
	{
		dev_log!(
			"ipc",
			"warn: [trySaveNotebook] Sky did not answer ({:?}); returning false",
			Error
		);

		return Ok(false);
	}

	State.Documents.UpdateEntry(&Key, |Document| {
		Document.insert("dirty".to_string(), json!(false));

		Document.insert("state".to_string(), json!("saved"));

		let Version =
			Document.get("version").and_then(Value::as_u64).unwrap_or(0) + 1;

		Document.insert("version".to_string(), json!(Version));

		Document.insert("savedAt".to_string(), json!(NowMillis()));

		Document.insert("serialized".to_string(), json!(Serialized.is_some()));
	});

	NotifyExtHost(
		"ExtHostNotebookDocuments$acceptDirtyStateChanged",
		json!([URI, false]),
	)
	.await;

	NotifyExtHost("ExtHostNotebookDocuments$acceptModelSaved", json!([URI]))
		.await;

	Ok(true)
}

/// Pulls the cell status-bar items for every cell of `Key` through the
/// matching ext-host providers and emits `sky://notebook/cell-status-bar`.
async fn ProvideCellStatusBar(
	run_time:&Arc<ApplicationRunTime>,

	Key:&str,

	URI:&Value,

	ViewType:&str,
) {
	let State =
		&run_time.Environment.ApplicationState.Feature.MainThread.Notebooks;

	let Some(Cells) = State.Documents.Get(Key).and_then(|Document| {
		Document.get("cells").and_then(Value::as_array).cloned()
	}) else {
		return;
	};

	let Handles:Vec<String> = State
		.CellStatusBarProviders
		.Keys()
		.into_iter()
		.filter(|Handle| {
			State
				.CellStatusBarProviders
				.Get(Handle)
				.map(|Entry| {
					let NotebookType = Entry
						.get("notebookType")
						.and_then(Value::as_str)
						.unwrap_or("");

					NotebookType.is_empty() || NotebookType == ViewType
				})
				.unwrap_or(false)
		})
		.collect();

	if Handles.is_empty() {
		return;
	}

	for Index in 0..Cells.len() {
		for Handle in &Handles {
			let Ok(Answer) = ReverseRequest(
				run_time,
				"ExtHostNotebook$provideNotebookCellStatusBarItems",
				json!([HandleValue(Handle), URI, Index]),
				5000,
			)
			.await
			else {
				continue;
			};

			if Answer.is_null() {
				continue;
			}

			let _ = run_time.Environment.ApplicationHandle.emit(
				SkyEvent::Enum::NotebookCellStatusBar.AsStr(),
				json!({
					"cacheId": Answer.get("cacheId").cloned().unwrap_or(Value::Null),
					"index": Index,
					"items": Answer.get("items").cloned().unwrap_or_else(|| json!([])),
					"providerHandle": HandleValue(Handle),
					"uri": URI,
				}),
			);

			if let Some(CacheId) = Answer
				.get("cacheId")
				.cloned()
				.filter(|CacheId| !CacheId.is_null())
			{
				let _ = crate::Vine::Client::SendNotification::Fn(
					"cocoon-main".to_string(),
					"ExtHostNotebook$releaseNotebookCellStatusBarItems"
						.to_string(),
					json!([CacheId]),
				)
				.await;
			}
		}
	}
}

/// Splits a cell source (string or line array) into the ext-host `source`
/// line array.
fn SourceLinesOf(Source:&Value) -> Vec<String> {
	match Source {
		Value::Array(Items) => {
			Items
				.iter()
				.map(|Each| Each.as_str().unwrap_or("").to_string())
				.collect()
		},

		Value::String(Text) => Text.split('\n').map(str::to_string).collect(),

		_ => Vec::new(),
	}
}

/// Converts a URI string into `UriComponents` for the ext host.
fn UriComponentsOfText(Text:&str) -> Value {
	if let Some(Rest) = Text.strip_prefix("file://") {
		return json!({ "path": Rest, "scheme": "file" });
	}

	if let Some((Scheme, Rest)) = Text.split_once("://") {
		if let Some((Authority, Path)) = Rest.split_once('/') {
			return json!({
				"authority": Authority,
				"path": format!("/{}", Path),
				"scheme": Scheme,
			});
		}

		return json!({ "authority": Rest, "path": "", "scheme": Scheme });
	}

	if let Some((Scheme, Rest)) = Text.split_once(':') {
		return json!({ "path": Rest, "scheme": Scheme });
	}

	json!({ "path": Text, "scheme": "file" })
}

/// Builds the `UriComponents` for one stored notebook cell, preferring the
/// cell's own document URI and otherwise synthesizing a stable cell URI.
fn CellUriOf(
	Cell:&Value,

	NotebookURI:&Value,

	DocumentKey:&str,

	Index:usize,
) -> Value {
	if let Some(Uri) = Cell
		.get("document")
		.or_else(|| Cell.get("documentUri"))
		.or_else(|| Cell.get("uri"))
	{
		if Uri.is_object() && Uri.get("scheme").is_some() {
			return Uri.clone();
		}

		if let Some(Text) = Uri.as_str().filter(|Each| !Each.is_empty()) {
			return UriComponentsOfText(Text);
		}
	}

	let Path =
		NotebookURI.get("path").and_then(Value::as_str).unwrap_or(DocumentKey);

	json!({
		"path": format!("{}/cell-{}", Path, Index),
		"scheme": "vscode-notebook-cell",
	})
}

/// Maps one stored notebook cell into the ext-host `NotebookCellDto` shape
/// (`INotebookModelAddedData.cells`), accepting both the ext-host cell-data
/// spelling (`kind`/`value`/`languageId`) and the raw cell spelling.
fn NotebookCellDtoOf(
	Cell:&Value,

	Index:usize,

	NotebookURI:&Value,

	DocumentKey:&str,
) -> Value {
	let Source = Cell
		.get("source")
		.or_else(|| Cell.get("value"))
		.map(SourceLinesOf)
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
		"uri": CellUriOf(Cell, NotebookURI, DocumentKey, Index),
	})
}

/// Finds the index of the stored cell addressed by `CellHandle`, preferring an
/// explicit `handle` match and falling back to treating the handle as a cell
/// index when no stored cell carries an explicit `handle`.
fn CellIndexForHandle(Cells:&[Value], CellHandle:&str) -> Option<usize> {
	if let Some(Position) = Cells.iter().position(|Cell| {
		Cell.get("handle")
			.and_then(|Handle| {
				Handle
					.as_u64()
					.map(|Number| Number.to_string())
					.or_else(|| Handle.as_str().map(str::to_string))
			})
			.map(|Handle| Handle == CellHandle)
			.unwrap_or(false)
	}) {
		return Some(Position);
	}

	CellHandle.parse::<usize>().ok().filter(|Index| *Index < Cells.len())
}

/// Projects one execution's accumulated outputs (`IncludeOutputs`) and/or
/// execution state (`IncludeExecutionState`) into the stored notebook
/// document. A missing document is created as a minimal synthetic document so
/// a `createExecution` for an unknown document still projects its later
/// updates; the synthetic document's cells are appended on demand for the
/// execution's cell handle. Returns the `NotebookCellsChangeType` raw events
/// (`kind` 8/9/12) for Sky.
fn ProjectExecution(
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

		State.Documents.Insert(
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
		);
	}

	let Synthetic = State
		.Documents
		.Get(&NotebookKey)
		.and_then(|Document| Document.get("synthetic").and_then(Value::as_bool))
		.unwrap_or(false);

	let CellHandle =
		KeyText(Execution.get("cellHandle").unwrap_or(&Value::Null));

	let mut RawEvents:Vec<Value> = Vec::new();

	State.Documents.UpdateEntry(&NotebookKey, |Document| {
		let Some(Cells) =
			Document.get_mut("cells").and_then(Value::as_array_mut)
		else {
			return;
		};

		let EnsureCell = |Cells:&mut Vec<Value>,
		                  Handle:&str|
		 -> Option<usize> {
			if let Some(Index) = CellIndexForHandle(Cells.as_slice(), Handle) {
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
						.map(|Id| Id == OutputID.as_str())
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

					let RawMetadata = match Cell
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
					};

					RawEvents.push(json!({
						"index": Index,
						"internalMetadata": RawMetadata,
						"kind": 12,
					}));
				}
			}
		}

		Document.insert("dirty".to_string(), json!(true));

		Document.insert("state".to_string(), json!("edited"));

		let Version =
			Document.get("version").and_then(Value::as_u64).unwrap_or(1) + 1;

		Document.insert("version".to_string(), json!(Version));
	});

	RawEvents
}

/// Builds the vanilla `INotebookModelAddData` for a stored document, mapping
/// its stored cells into the ext-host `NotebookCellDto` shape.
fn NotebookModelAddData(
	Document:&Value,

	URI:&Value,

	DocumentKey:&str,
) -> Value {
	let Cells:Vec<Value> = Document
		.get("cells")
		.and_then(Value::as_array)
		.map(|Array| {
			Array
				.iter()
				.enumerate()
				.map(|(Index, Cell)| {
					NotebookCellDtoOf(Cell, Index, URI, DocumentKey)
				})
				.collect()
		})
		.unwrap_or_default();

	json!({
		"cells": Cells,
		"metadata": Document
			.get("metadata")
			.cloned()
			.unwrap_or_else(|| json!({})),
		"uri": URI,
		"versionId": Document.get("version").cloned().unwrap_or(json!(1)),
		"viewType": Document
			.get("viewType")
			.and_then(Value::as_str)
			.unwrap_or(""),
	})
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

/// Close-notebook effect: evicts the document, its editors, its cell and
/// notebook executions, tells the ext host (`removedDocuments`/
/// `removedEditors`) and emits `sky://notebook/closed`.
///
/// This is not a MainThread wire method (the ext host protocol has no
/// notebook-close call): Sky's `sky:notebook:closed` IPC arm invokes it
/// directly, which is why it is a standalone function rather than a
/// `Matches`/`CreateEffect` arm.
pub async fn CloseNotebook(
	run_time:&Arc<ApplicationRunTime>,

	Parameters:Value,
) -> Result<Value, String> {
	let State =
		&run_time.Environment.ApplicationState.Feature.MainThread.Notebooks;

	let URI = Parameters
		.get(0)
		.and_then(|Item| Item.get("uri"))
		.cloned()
		.or_else(|| Parameters.get("uri").cloned())
		.unwrap_or_else(|| ValueAt(&Parameters, 0));

	let Key = KeyText(&URI);

	if !Key.is_empty() {
		let RemovedURI = match &URI {
			Value::String(Text) => UriComponentsOfText(Text),

			_ => URI.clone(),
		};

		let RemovedEditors:Vec<String> = State
			.Editors
			.Keys()
			.into_iter()
			.filter(|EditorID| {
				State
					.Editors
					.Get(EditorID)
					.map(|Editor| {
						let EditorURI =
							Editor.get("uri").unwrap_or(&Value::Null);

						KeyText(EditorURI) == Key
							|| EditorURI.as_str() == Some(Key.as_str())
					})
					.unwrap_or(false)
			})
			.collect();

		for EditorID in &RemovedEditors {
			State.Editors.Remove(EditorID);
		}

		let RemainingVisible:Vec<String> = State
			.Editors
			.Keys()
			.into_iter()
			.filter(|EditorID| {
				State
					.Editors
					.Get(EditorID)
					.and_then(|Editor| {
						Editor.get("visible").and_then(Value::as_bool)
					})
					.unwrap_or(false)
			})
			.collect();

		// Evict the closed document and every execution bound to it; the ext
		// host and Sky are told about the close.
		State.Documents.Remove(&Key);

		for ExecutionKey in State.Executions.Keys() {
			let Belongs = State
				.Executions
				.Get(&ExecutionKey)
				.map(|Execution| {
					KeyText(Execution.get("uri").unwrap_or(&Value::Null)) == Key
				})
				.unwrap_or(false);

			if Belongs {
				State.Executions.Remove(&ExecutionKey);
			}
		}

		for ExecutionKey in State.NotebookExecutions.Keys() {
			let Belongs = State
				.NotebookExecutions
				.Get(&ExecutionKey)
				.map(|Execution| {
					KeyText(Execution.get("uri").unwrap_or(&Value::Null)) == Key
				})
				.unwrap_or(false);

			if Belongs {
				State.NotebookExecutions.Remove(&ExecutionKey);
			}
		}

		NotifyExtHost(
			"ExtHostNotebook$acceptDocumentAndEditorsDelta",
			json!({
				"value": {
					"newActiveEditor": Value::Null,
					"removedDocuments": [RemovedURI],
					"removedEditors": RemovedEditors,
					"visibleEditors": RemainingVisible,
				},
			}),
		)
		.await;

		let _ = run_time.Environment.ApplicationHandle.emit(
			SkyEvent::Enum::NotebookClosed.AsStr(),
			json!({ "uri": URI }),
		);
	}

	Ok(json!(null))
}

/// Builds the notebook effect for `MethodName`, or `None` when not matched.
pub fn CreateEffect<R:Runtime>(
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

				let Cells =
					NormalizeNotebookData(&json!({ "cells": RawCells }))
						.get("cells")
						.cloned()
						.unwrap_or_else(|| json!([]));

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
						"state": "opened",
						"uri": URI,
						"version": 1,
						"viewType": ViewType,
					}),
				);

				// Announce the new untitled document to the ext host so
				// `onDidOpenNotebookDocument` fires there.
				NotifyExtHost(
					"ExtHostNotebook$acceptDocumentAndEditorsDelta",
					json!({
						"value": {
							"addedDocuments": [NotebookModelAddData(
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

				let _ = run_time.Environment.ApplicationHandle.emit(
					SkyEvent::Enum::NotebookOpened.AsStr(),
					json!({
						"cells": Cells,
						"metadata": Metadata,
						"uri": URI,
						"viewType": ViewType,
					}),
				);

				ProvideCellStatusBar(&run_time, &Path, &URI, &ViewType).await;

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
					State.Documents.Insert(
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

					let _ =
						HydrateNotebook(&run_time, &Key, &URI, &ViewType).await;

					let Document =
						State.Documents.Get(&Key).unwrap_or(Value::Null);

					let ViewType = Document
						.get("viewType")
						.and_then(Value::as_str)
						.unwrap_or("")
						.to_string();

					NotifyExtHost(
						"ExtHostNotebook$acceptDocumentAndEditorsDelta",
						json!({
							"value": {
								"addedDocuments": [NotebookModelAddData(
									&Document,

									&URI,

									&Key,
								)],
							},
						}),
					)
					.await;

					let _ = run_time.Environment.ApplicationHandle.emit(
						SkyEvent::Enum::NotebookOpened.AsStr(),

						json!({
							"cells": Document.get("cells").cloned().unwrap_or_else(|| json!([])),
							"metadata": Document.get("metadata").cloned().unwrap_or_else(|| json!({})),
							"uri": URI,
							"viewType": ViewType,
						}),
					);

					ProvideCellStatusBar(&run_time, &Key, &URI, &ViewType)
						.await;
				}

				Ok(URI)
			})
		},

		"trySaveNotebook" => {
			effect!(run_time, {
				let URI = ValueAt(&Parameters, 0);

				SaveNotebook(&run_time, &URI).await.map(|Saved| json!(Saved))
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

				let EditorID =
					format!("notebook-editor-{}", State.NextEditorID.Next());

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

				let mut AddedDocument = false;

				if !Key.is_empty() && !State.Documents.Contains(&Key) {
					State.Documents.Insert(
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
					);

					AddedDocument = true;
				}

				// Deserialize the notebook bytes before announcing a newly
				// created document so its `addedDocuments` cells are populated.
				if AddedDocument {
					let _ =
						HydrateNotebook(&run_time, &Key, &URI, &ViewType).await;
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
								json!([NotebookModelAddData(
									&State
										.Documents
										.Get(&Key)
										.unwrap_or(Value::Null),
									&URI,
									&Key,
								)]),
							);
						}
					}

					NotifyExtHost(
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

					NotifyExtHost(
						"ExtHostNotebookEditors$acceptEditorViewColumns",
						json!(ViewColumns),
					)
					.await;
				}

				// Mirror the stored editor's properties to Sky so its
				// `InstallNotebooks` forwards `acceptEditorPropertiesChanged`
				// (state machine: NotebookEditorOpened -> PropertiesChanged ->
				// Notified).
				EmitNotebookEditorProperties(
					&run_time,
					&EditorID,
					&URI,
					&ViewType,
					&State.Editors.Get(&EditorID).unwrap_or(Value::Null),
				);

				if AddedDocument {
					let Document =
						State.Documents.Get(&Key).unwrap_or(Value::Null);

					let _ = run_time.Environment.ApplicationHandle.emit(
						SkyEvent::Enum::NotebookOpened.AsStr(),

						json!({
							"cells": Document.get("cells").cloned().unwrap_or_else(|| json!([])),
							"metadata": Document.get("metadata").cloned().unwrap_or_else(|| json!({})),
							"uri": URI,
							"viewType": ViewType,
						}),
					);
				}

				ProvideCellStatusBar(&run_time, &Key, &URI, &ViewType).await;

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

					State.Kernels.Insert(Handle, Entry);

					// KernelRegistered: let Sky register the workbench
					// `INotebookKernelService` kernel with this metadata.
					let _ = run_time.Environment.ApplicationHandle.emit(
						SkyEvent::Enum::NotebookKernelRegistered.AsStr(),
						Payload,
					);
				}

				Ok(json!(null))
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
						State.Kernels.Merge(Handle.clone(), Data);
					} else {
						State.Kernels.Insert(Handle.clone(), Data);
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
						let _ = run_time.Environment.ApplicationHandle.emit(
							SkyEvent::Enum::NotebookKernelUpdated.AsStr(),
							Payload,
						);
					}
				}

				Ok(json!(null))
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

					State.Kernels.Remove(&Handle);

					State.KernelMessages.Remove(&Handle);

					State.KernelSourceActions.Remove(&Handle);

					// Drop the disposed kernel's executions so cell and
					// notebook execution state does not outlive it.
					if !ControllerID.is_empty() {
						for Key in State.Executions.Keys() {
							let Belongs = State
								.Executions
								.Get(&Key)
								.and_then(|Execution| {
									Execution
										.get("controllerId")
										.and_then(Value::as_str)
										.map(|Owner| {
											Owner == ControllerID.as_str()
										})
								})
								.unwrap_or(false);

							if Belongs {
								State.Executions.Remove(&Key);
							}
						}

						for Key in State.NotebookExecutions.Keys() {
							let Belongs = State
								.NotebookExecutions
								.Get(&Key)
								.and_then(|Execution| {
									Execution
										.get("controllerId")
										.and_then(Value::as_str)
										.map(|Owner| {
											Owner == ControllerID.as_str()
										})
								})
								.unwrap_or(false);

							if Belongs {
								State.NotebookExecutions.Remove(&Key);
							}
						}
					}

					// KernelRemoved: Sky disposes the workbench kernel
					// registration (and clears any selection bound to it).
					let _ = run_time.Environment.ApplicationHandle.emit(
						SkyEvent::Enum::NotebookKernelRemoved.AsStr(),
						json!({ "handle": Handle }),
					);
				}

				Ok(json!(null))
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
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Notebooks;

				let Handle = KeyAt(&Parameters, 0);

				State.KernelDetectionTasks.Remove(&Handle);

				Ok(json!(null))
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
					State.KernelSourceActionProviders.Insert(
						Handle.clone(),
						json!({
							"eventHandle": ProviderHandle,
							"handle": Handle,
							"viewType": ViewType,
						}),
					);

					// Pull the provider's initial source actions through the
					// ext host so Sky can render them without an extra round
					// trip.
					let _ = PullKernelSourceActions(&run_time, &Handle).await;
				}

				Ok(json!(null))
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

				State.KernelSourceActionProviders.Remove(&Handle);

				State.KernelSourceActionProviders.Remove(&ProviderHandle);

				State.KernelSourceActions.Remove(&ProviderHandle);

				State.KernelSourceActions.Remove(&Handle);

				State
					.KernelSourceActions
					.Remove(&format!("events:{}", ProviderHandle));

				Ok(json!(null))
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
					State
						.KernelSourceActions
						.Increment(format!("events:{}", EventHandle));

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
						let _ =
							PullKernelSourceActions(&run_time, &EventHandle)
								.await;
					} else {
						for Provider in Providers {
							let _ =
								PullKernelSourceActions(&run_time, &Provider)
									.await;
						}
					}
				}

				Ok(json!(null))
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
					let Updated =
						State.Kernels.UpdateEntry(&Handle, |Kernel| {
							let Affinities = Kernel
								.entry("affinities".to_string())
								.or_insert_with(|| json!({}));

							if let Some(Object) = Affinities.as_object_mut() {
								Object.insert(
									NotebookURI.clone(),
									Priority.clone(),
								);
							}
						});

					if Updated {
						// Kernel affinity: Sky applies the preference through
						// `INotebookKernelService.
						// updateKernelNotebookAffinity`.
						let _ = run_time.Environment.ApplicationHandle.emit(
							SkyEvent::Enum::NotebookKernelAffinity.AsStr(),
							json!({
								"handle": Handle,
								"priority": Priority,
								"uri": NotebookValue,
							}),
						);
					}
				}

				Ok(json!(null))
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
					State.Documents.Insert(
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
					);
				}

				Ok(json!(null))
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

									if let Some(Object) = Slots.as_object_mut()
									{
										if Append {
											let Slot = Object
												.entry(CellHandle.clone())
												.or_insert_with(|| json!([]));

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
											Object.insert(CellHandle, Outputs);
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

									if let Some(Object) = Slots.as_object_mut()
									{
										if Append {
											let Slot = Object
												.entry(OutputID.clone())
												.or_insert_with(|| json!([]));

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
										if let Some(Source) = Update.as_object()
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

					let RawEvents = ProjectExecution(
						State,
						&Execution,
						true,
						IncludeExecutionState,
					);

					if !RawEvents.is_empty() && !NotebookKey.is_empty() {
						if let Some(Document) =
							State.Documents.Get(&NotebookKey)
						{
							EmitNotebookDocumentChanged(
								&run_time,
								&NotebookKey,
								&Document,
								RawEvents,
							);
						}
					}
				}

				Ok(json!(null))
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
					State.Executions.UpdateEntry(&Handle, |Execution| {
						if let Some(Object) = Completion.as_object() {
							for (Name, Value_) in Object {
								Execution.insert(Name.clone(), Value_.clone());
							}

							// Mirror the completion fields into the
							// execution summary so the projector can merge
							// `runEndTime`/`lastRunSuccess`/`error` into the
							// cell's `executionSummary`.
							let StateSlot = Execution
								.entry("executionState".to_string())
								.or_insert_with(|| json!({}));

							if let Some(StateObject) = StateSlot.as_object_mut()
							{
								for (Name, Value_) in Object {
									StateObject
										.insert(Name.clone(), Value_.clone());
								}
							}
						}

						Execution
							.insert("state".to_string(), json!("completed"));

						Execution.insert(
							"completedAt".to_string(),
							json!(NowMillis()),
						);
					});

					if Completion
						.as_object()
						.is_some_and(|Object| !Object.is_empty())
					{
						if let Some(Execution) = State.Executions.Get(&Handle) {
							let NotebookKey = KeyText(
								Execution.get("uri").unwrap_or(&Value::Null),
							);

							let RawEvents = ProjectExecution(
								State, &Execution, false, true,
							);

							if !RawEvents.is_empty() && !NotebookKey.is_empty()
							{
								if let Some(Document) =
									State.Documents.Get(&NotebookKey)
								{
									EmitNotebookDocumentChanged(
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

				Ok(json!(null))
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
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Notebooks;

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
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Notebooks;

				let Handle = KeyAt(&Parameters, 0);

				State.NotebookExecutions.UpdateEntry(&Handle, |Execution| {
					Execution.insert("state".to_string(), json!("completed"));

					Execution
						.insert("completedAt".to_string(), json!(NowMillis()));
				});

				Ok(json!(null))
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
					State.Variables.Append(RequestID, Variable);
				}

				Ok(json!(null))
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
					State.Documents.Update(&Key, |Document| {
						if let Some(Object) = Document.as_object_mut() {
							Object.insert(
								"variablesUpdatedAt".to_string(),
								json!(NowMillis()),
							);
						}
					});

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
							NextVariablesRequestID.fetch_add(
								1,
								std::sync::atomic::Ordering::Relaxed,
							)
						);

						let _ = PullKernelVariables(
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

				Ok(json!(null))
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

					State.RendererMessages.Append(
						Key,
						json!({
							"editorId": EditorID,
							"message": Message,
							"rendererId": RendererID,
						}),
					);
				}

				Ok(json!(null))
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
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Notebooks;

				State.Serializers.Remove(&KeyAt(&Parameters, 0));

				Ok(json!(null))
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
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Notebooks;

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
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Notebooks;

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
