//! # LibraryMountain::Environment::Workspace::CustomEditorProvider: custom editor provider and document state
//!
//! ## Contract
//!
//! - `CustomEditor::ContractCustomEditor` for `MountainEnvironment`: maintains
//!   a process-global `ViewType -> SidecarID` provider registry and a `ViewType
//!   -> Options` provider-options registry; `RegisterCustomEditorProvider`
//!   validates a non-empty `ViewType`, reads `sidecarId` from options (default
//!   `cocoon-main`) and records `ProviderRegistered`;
//!   `UnregisterCustomEditorProvider` removes the entry and disposes every
//!   document registered for the view type.
//! - One `CustomEditorDocumentState` per `(ViewType, Resource)` is kept in a
//!   process-global registry and mirrored into
//!   `ApplicationState.Feature.Markers.ActiveCustomDocuments` as a
//!   `CustomDocumentStateDTO`. The state machine is
//!   `ProviderRegistered(ViewType)` -> `ResourceOpened` (recording the restore
//!   `backupId` when opening from a hot-exit backup) -> `Resolved(Handle,
//!   InitData, Position)` -> `Edited` -> `Saved` ->
//!   `Reverted`/`Undone`/`Redone` -> `Disposed`.
//! - `NoteCustomEditorEdit`, `NoteCustomEditorContentChange`,
//!   `NoteCustomEditorOutline` and `NoteCustomEditorSelection` (called by
//!   `MainThreadServices` for the ext-host `$onDidEdit`, `$onContentChange`,
//!   `$onDidChangeCustomEditorOutline` and
//!   `$onDidChangeCustomTextEditorSelection` relays) update the state, mark
//!   edits dirty, record edit ids/labels and the outline/selection snapshot,
//!   and emit Sky document/UI updates: `sky://editor/apply-text-edits` for
//!   edits/content changes/reverts/undo/redo/outline and
//!   `sky://customEditor/saved` for saves. Disposal emits
//!   `sky://webview/dispose` for a live handle and removes the mirrored DTO.
//! - `ResolveCustomEditor` / `ResolveCustomEditorDetailed` require a registered
//!   provider and a non-empty handle, route to the registered sidecar, and mark
//!   the document `Resolved` with a live webview panel; `OnSaveCustomDocument`
//!   proxies `ExtHostCustomEditors$onSave` (30 s), marks the document `Saved`
//!   and emits `sky://customEditor/saved`.
//! - `CreateCustomEditorDocument`, `SaveCustomEditorDocumentAs`,
//!   `UndoCustomEditor`, `RedoCustomEditor`, `RevertCustomEditor`,
//!   `ResolveCustomEditorOutline`, `ResolveCustomEditorInlineDiff`,
//!   `ResolveCustomEditorSideBySideDiff`, `DisposeCustomEditorDocument` and
//!   `DisposeCustomEditorEdits` send the matching vanilla
//!   `ExtHostCustomEditors$*` reverse requests/notifications and update the
//!   state machine.
//! - `LookupSidecarForViewType(<ViewType>) -> String`: returns the registered
//!   sidecar or `cocoon-main`.
//! - `LookupSidecarForHandle(<Handle>) -> String`: returns the sidecar of the
//!   live document bound to `<Handle>`, or `cocoon-main` when none matches.
//! - Refuses empty `ViewType`/handle/URI (mechanism: `Result` returning
//!   `InvalidArgument`), an unregistered provider (mechanism: `Result`
//!   returning `FeatureNotAvailable`), and save proxy failures become
//!   `IPCError` with the sidecar error text.
//!
//! ## Limits
//!
//! - The document state registry is process-global and not persisted; it is
//!   rebuilt as documents are reopened. `BackupIdentifier` records the restore
//!   `backupId` passed to `$createCustomDocument` and mirrors it on the
//!   `CustomDocumentStateDTO`. A fresh custom-document backup is taken by Sky's
//!   fallback custom-editor model through the `webview.customEditor.backup`
//!   effect (which proxies `$backup` and records the returned id in
//!   `BackupIdentifier`), so the backup payload lives with the extension host
//!   and hot-exit restore passes the serialized `backupId` back through
//!   `$createCustomDocument`.
//! - `sky://editor/apply-text-edits` updates carry no text content because the
//!   ext-host `$onDidEdit`/`$onContentChange` relays carry none; the emitted
//!   `edits` array is empty and Sky's text-edit handler ignores it. The dirty
//!   flag, edit id/label, outline, selection and phase are carried in the event
//!   payload for Sky observers: `InstallWebView`'s custom-editor working-copy
//!   model consumes `phase`/`editID`/`label`/`dirty` (pushing undo/redo
//!   elements and updating the workbench dirty indicator), while the webview
//!   content itself is updated by the extension through the existing webview
//!   message/HTML channels.
//! - Outline and selection snapshots are stored in Mountain state and emitted
//!   on `sky://editor/apply-text-edits`; Sky's custom-editor reviver installs
//!   them on the workbench `CustomEditorInput` (`outline`/`navigation`) through
//!   the `webview.customEditor.*` effects below.
//! - Reverse requests resolve the owning sidecar through
//!   `LookupSidecarForViewType` when the method receives a `ViewType`, and
//!   through `LookupSidecarForHandle` for handle-only navigation methods; both
//!   fall back to `cocoon-main` when the view type/handle is unknown.
//! - `ResolveCustomEditorDetailed` only proxies `$resolveCustomEditor` and
//!   records the resolved document; the caller drives outline/navigation
//!   resolution through the `webview.customEditor.resolveOutline` /
//!   `resolveNavigation` effects (Sky's custom-editor reviver does so for
//!   providers advertising `supportsOutline` / `supportsNavigation`).
//!   `RevealCustomEditorOutlineSymbol`, `RevealCustomTextEditorRange`,
//!   `CaptureCustomTextEditorViewState`, `RestoreCustomTextEditorViewState`,
//!   `ReleaseCustomTextEditorViewState` and `DisposeCustomTextEditorNavigation`
//!   are driven by Sky through the matching `webview.customEditor.*` effects,
//!   which proxy the ext-host reverse routes and update
//!   `CustomEditorNavigationState`. `ResolveCustomEditorInlineDiff` and
//!   `ResolveCustomEditorSideBySideDiff` remain exposed helpers with no
//!   Sky/workbench consumer yet: no Sky UI flow paints the returned diff.
//!
//! Cohesive mechanism: the provider registries, the document state registry,
//! `NoteCustomEditor*`, the reverse helpers and the
//! `CustomEditor::ContractCustomEditor` impl share one process-wide
//! view-type/document model.

pub mod Contract;

pub mod Documents;

pub mod Methods;

pub mod Operations;

pub mod Registry;

pub mod State;

pub mod Types;
