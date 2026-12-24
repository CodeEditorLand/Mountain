//! # CreateEffectForRequest::MainThread::Families::MainThreadNotebooks: stateful notebook family
//!
//! ## Contract
//!
//! - `Matches::Fn(&str) -> bool`: true for the MainThread notebook methods
//!   (`tryCreateNotebook`, `tryOpenNotebook`, `trySaveNotebook`,
//!   `tryShowNotebookDocument`, the kernel lifecycle methods, the notebook
//!   execution methods, serializer and cell-status-bar provider registrations
//!   and both notebook `postMessage` shapes). The close-notebook eviction
//!   effect is the standalone `Kernel::CloseNotebook::Fn(run_time, parameters)`
//!   function, not a MainThread wire method: Sky's `sky:notebook:closed` IPC arm
//!   calls it directly.
//! - `CreateEffect::Fn<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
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
//!   `sky://notebook/opened` with `{ uri, viewType, cells, metadata }`; the
//!   close effect (`Kernel::CloseNotebook::Fn`) emits `sky://notebook/closed`;
//!   per-cell status-bar pulls emit `sky://notebook/cell-status-bar`.
//! - `MUST` answer awaited calls with typed values: `tryCreateNotebook` and
//!   `tryOpenNotebook` return URI components, `tryShowNotebookDocument` returns
//!   an editor id, `trySaveNotebook` returns a boolean, and every notification
//!   returns `null` (not `false`).
//! - `MUST` record a document lifecycle state in `Document.state`: `opened`
//!   (created or opened, no serializer content yet), `hydrated` (serializer
//!   cells/metadata stored), `edited` (cells or outputs changed through
//!   `ApplyNotebookDocumentChanges`/`updateExecution`), `saved`
//!   (`trySaveNotebook`/`Document::SaveNotebook::Fn` succeeded) and removed by
//!   `Kernel::CloseNotebook::Fn`. `trySaveNotebook` serializes the stored
//!   document through the matching serializer
//!   (`ExtHostNotebook$notebookToData`) and sends the real bytes
//!   (`{ uri, bytes, versionId, viewType }`) to Sky's `sky://workspace/save`;
//!   the dirty/version update and the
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
//! - `Kernel::CloseNotebook::Fn` evicts the document, its editors, its cell and
//!   notebook executions, then sends
//!   `ExtHostNotebook$acceptDocumentAndEditorsDelta` with
//!   `removedDocuments`/`removedEditors` and emits `sky://notebook/closed`.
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
//!   `memfs:` and every other scheme return `None` from
//!   `Document::ReadNotebookBytes::Fn` with a warning in the `ipc` log, so those
//!   documents stay empty. Extending hydration to a scheme would need a
//!   file-service reader for it; a failed read or serializer reply also leaves
//!   the document empty.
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
//!   (`ExtHostNotebookRenderers$postRendererMessage`).
//!   `Kernel::CloseNotebook::Fn` is triggered by Sky's `cel:notebook:close` ->
//!   `sky:notebook:closed` IPC command (there is no ext-host MainThread close
//!   method).
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Notebook method predicate.
#[path = "MainThreadNotebooks/Matches.rs"]
pub mod Matches;

/// Notebook effect constructor.
#[path = "MainThreadNotebooks/CreateEffect.rs"]
pub mod CreateEffect;

/// Kernel, renderer-message and close-notebook helpers.
#[path = "MainThreadNotebooks/Kernel.rs"]
pub mod Kernel;

/// Document hydration, saving and status-bar helpers.
#[path = "MainThreadNotebooks/Document.rs"]
pub mod Document;

/// Serializer selection, normalization and encoding helpers.
#[path = "MainThreadNotebooks/Serializer.rs"]
pub mod Serializer;

/// Cell DTO, URI and handle helpers.
#[path = "MainThreadNotebooks/Cell.rs"]
pub mod Cell;

/// Execution update extraction and output projection helpers.
#[path = "MainThreadNotebooks/Execution.rs"]
pub mod Execution;

/// Ext-host notebook notification and Sky emit helpers.
#[path = "MainThreadNotebooks/Transport.rs"]
pub mod Transport;
