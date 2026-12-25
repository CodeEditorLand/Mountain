//! # LibraryMountain::Environment::Workspace::CustomEditorProvider: custom editor provider and document state
//!
//! ## Contract
//!
//! - `CustomEditor::Trait` for `MountainEnvironment`: maintains a
//!   process-global `ViewType -> SidecarID` provider registry and a `ViewType
//!   -> Options` provider-options registry; `RegisterCustomEditorProvider`
//!   validates a non-empty `ViewType`, reads `sidecarId` from options (default
//!   `cocoon-main`) and records `ProviderRegistered`;
//!   `UnregisterCustomEditorProvider` removes the entry and disposes every
//!   document registered for the view type.
//! - One `CustomEditorDocumentState` per `(ViewType, Resource)` is kept in a
//!   process-global registry and mirrored into
//!   `ApplicationState.Feature.Markers.ActiveCustomDocuments` as a
//!   `CustomDocumentStateDTO`. The state machine is
//!   `ProviderRegistered(ViewType)` -> `ResourceOpened` -> `Resolved(Handle,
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
//!   rebuilt as documents are reopened. Custom-document backups
//!   (`CustomDocumentBackup`/`backupId`) and hot-exit state are not persisted:
//!   the ext-host `$onDidEdit`/`$onContentChange` relays carry no document
//!   text, so there is nothing durable to write, and Sky's custom-editor model
//!   reports `canHotExit: false` (`InstallWebView` Limits).
//! - `sky://editor/apply-text-edits` updates carry no text content because the
//!   ext-host `$onDidEdit`/`$onContentChange` relays carry none; the emitted
//!   `edits` array is empty and Sky's text-edit handler ignores it. The dirty
//!   flag, edit id/label, outline, selection and phase are carried in the event
//!   payload for Sky observers: `InstallWebView`'s custom-editor working-copy
//!   model consumes `phase`/`editId`/`label`/`dirty` (pushing undo/redo
//!   elements and updating the workbench dirty indicator), while the webview
//!   content itself is updated by the extension through the existing webview
//!   message/HTML channels.
//! - Outline and selection snapshots are stored in Mountain state and emitted
//!   on `sky://editor/apply-text-edits`; there is no dedicated Sky outline UI.
//! - Reverse requests resolve the owning sidecar through
//!   `LookupSidecarForViewType` when the method receives a `ViewType`, and
//!   through `LookupSidecarForHandle` for handle-only navigation methods; both
//!   fall back to `cocoon-main` when the view type/handle is unknown.
//! - `ResolveCustomEditorOutline`, `ResolveCustomEditorInlineDiff`,
//!   `ResolveCustomEditorSideBySideDiff`, `ResolveCustomTextEditorNavigation`,
//!   `DisposeCustomTextEditorNavigation`, `RevealCustomTextEditorRange`,
//!   `CaptureCustomTextEditorViewState`, `RestoreCustomTextEditorViewState`,
//!   `ReleaseCustomTextEditorViewState` and `RevealCustomEditorOutlineSymbol`
//!   are exposed helpers with no Sky/workbench caller yet (the workbench
//!   custom-editor navigation surface is a proposed API): Mountain can send the
//!   outline/inline-diff/side-by-side-diff/navigation/reveal requests to the
//!   ext host, but no Sky UI flow consumes the returned outline, diff or
//!   navigation controller or paints the navigation state. The custom-editor
//!   outline and selection snapshots are still mirrored on
//!   `sky://editor/apply-text-edits`.
//!
//! Cohesive mechanism: the provider registries, the document state registry,
//! `NoteCustomEditor*`, the reverse helpers and the `CustomEditor::Trait` impl
//! share one process-wide view-type/document model.

pub mod Contract;

pub mod Documents;

pub mod Methods;

pub mod Operations;

pub mod Registry;

pub mod State;

pub mod Types;
