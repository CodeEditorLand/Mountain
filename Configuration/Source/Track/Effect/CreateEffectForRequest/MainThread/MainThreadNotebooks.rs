//! # CreateEffectForRequest::MainThread::Families::MainThreadNotebooks: Mountain-origin notebook helpers
//!
//! ## Contract
//!
//! - The MainThread notebook wire methods (`tryCreateNotebook`,
//!   `tryOpenNotebook`, `trySaveNotebook`, `tryShowNotebookDocument`, the
//!   kernel lifecycle and execution methods, serializer and cell-status-bar
//!   registrations and both notebook `postMessage` shapes) are owned by the
//!   stock renderer: every generated `MainThreadProtocol` row for
//!   `MainThreadNotebook*` is `StockRenderer` (`RawRelay=true`,
//!   `MountainForward=false`), and the Mountain `MainThread` ownership gate in
//!   `CreateEffectForRequest::Fn` refuses forwarding before any domain
//!   dispatches. This family therefore declares no `Matches`/`CreateEffect`
//!   arms and keeps no wire claim; stock `MainThreadNotebook*` is the single
//!   owner of ext-host notebook flows.
//! - The helper submodules are the live Mountain-origin owners:
//!   - `Kernel::CloseNotebook::Fn(run_time, parameters)` evicts a closed
//!     document, its editors and its executions, notifies the ext host
//!     (`removedDocuments`/`removedEditors`) and emits `sky://notebook/closed`;
//!     Mountain's `sky:notebook:closed` IPC arm calls it directly because the
//!     ext-host protocol has no notebook-close method.
//!   - `Kernel::PostRendererMessage::Fn`,
//!     `Kernel::ProvideKernelSourceActions::Fn` and
//!     `Kernel::ProvideVariables::Fn` are the `sky:notebook:*` IPC entry
//!     points; `Kernel::PullKernelSourceActions::Fn` and
//!     `Kernel::PullKernelVariables::Fn` implement them.
//!   - `Document::HydrateNotebookFromEnvironment::Fn` (with its
//!     `HydrateNotebook::Fn`, `ReadNotebookBytes::Fn` and
//!     `ProvideCellStatusBar::Fn` leaves) is the
//!     `NotebookProvider::OpenNotebookDocument` hydration path;
//!     `Document::SaveNotebook::Fn` is the
//!     `NotebookProvider::SaveNotebookDocument` serialization path
//!     (`ExtHostNotebook$notebookToData` -> `sky://workspace/save`);
//!     `Document::NotebookModelAddData::Fn` builds the `addedDocuments` entry
//!     that `NotebookProvider::OpenNotebookDocument` sends through
//!     `ExtHostNotebook$acceptDocumentAndEditorsDelta`.
//!   - `Serializer::NormalizeNotebookData::Fn`,
//!     `Serializer::SerializerFor::Fn`, `Serializer::SerializerCellOf::Fn`,
//!     `Serializer::PatternMatches::Fn`, `Serializer::Base64Of::Fn`,
//!     `Serializer::BytesOf::Fn` and `Serializer::NormalizeOutputItem::Fn`
//!     normalize serializer data and select serializers;
//!     `Cell::NotebookCellDTOOf::Fn`, `Cell::CellURIOf::Fn`,
//!     `Cell::SourceLinesOf::Fn` and `Cell::URIComponentsOfText::Fn` map cell
//!     DTOs and URIs; `Transport::NotifyExtHost::Fn` sends ext-host
//!     notifications.
//! - `MUST` keep real state in `ApplicationState.Feature.MainThread.Notebooks`:
//!   documents, editors, kernels, executions, variables, serializers,
//!   cell-status-bar providers and posted messages.
//!
//! ## Limits
//!
//! - Stock `MainThreadNotebook*` owns every ext-host notebook flow under native
//!   extension-host RPC (documents, editors, kernels, executions, renderers,
//!   serializers, cell status bar, save, versioned model changes and output
//!   events). Sky's `InstallNotebooks` yields to it and keeps only the
//!   Mountain-origin DOM mirror plus a non-native fallback.
//! - `NotebookProvider` serves Mountain-origin callers of the
//!   `Notebook::WorkbenchNotebook` surface; it is not a second owner for
//!   ext-host notebook frames.
//! - Hydration is limited to `file:` URIs (`ReadNotebookBytes::Fn`):
//!   `untitled:` notebooks open empty and other schemes stay empty with an
//!   `ipc` warning.
//! - Serializer selection matches the document `viewType` first, then the
//!   registration's `filenamePattern`, then (when no viewType is known) the
//!   sole registered serializer; an unmatched document opens with zero cells.
//! - Status-bar cache ids are released immediately after the
//!   `sky://notebook/cell-status-bar` emit (the mirror is fire-and-forget); a
//!   provider pull failure skips that cell/provider silently.
//! - A stored cell's `handle` is preserved when present and otherwise defaults
//!   to its cell index; a missing cell URI is synthesized as
//!   `vscode-notebook-cell:<notebook path>/cell-<index>`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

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

/// Ext-host notebook notification helpers.
#[path = "MainThreadNotebooks/Transport.rs"]
pub mod Transport;
