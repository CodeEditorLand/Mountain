//! # LibraryMountain::Environment::Workspace::DocumentProvider::SaveOperations: saves one document, saves as to a new target and saves all dirty documents
//!
//! ## Contract
//!
//! - `SaveDocument(<Environment>, <URI>) -> Result<bool, Error_Common::Enum>`:
//!   clears `IsDirty`, writes the text, emits `sky://documents/saved`, sends
//!   `$acceptDirtyStateChanged(uri, false)` when the document was dirty and
//!   sends `$acceptModelSaved`.
//! - `SaveDocumentAs(<Environment>, <OriginalURI>, <NewTargetURI>) ->
//!   Result<Option<URL>, Error_Common::Enum>`: shows a native save dialog when
//!   no target is given, writes, re-keys `OpenDocuments` (preserving the
//!   language, read-only flag and encoding), notifies removed/added and emits
//!   `sky://documents/renamed`.
//! - `SaveAllDocuments(<Environment>, <IncludeUntitled>) -> Result<Vec<bool>,
//!   Error_Common::Enum>`: saves each dirty document (including non-file URIs
//!   only when `IncludeUntitled`), returning one `bool` per attempt.
//! - Refuses a URI not in `OpenDocuments` or not a file path (mechanism:
//!   `Result` returning `FileSystemNotFound`/`InvalidArgument`); per-document
//!   save-all failures are logged and reported as `false`.
//!
//! ## Limits
//!
//! - `SaveDocument` marks `IsDirty = false` before the write succeeds.
//! - `SaveDocumentAs` returns `Ok(None)` when the dialog is cancelled.
//!
//! Cohesive mechanism: SaveDocument, SaveDocumentAs and SaveAllDocuments share
//! the document save and notification flow.

/// SaveDocument.
pub mod SaveDocument;

/// SaveDocumentAs.
pub mod SaveDocumentAs;

/// SaveAllDocuments.
pub mod SaveAllDocuments;

use std::{path::PathBuf, sync::Arc};

use Common::{
	Effect::RunTime::EffectRunTime as _,
	Error::Common as Error_Common,
	FileSystem::WriteFileBytes::Fn as WriteFileBytes,
	IPC::SkyEvent,
	UserInterface::{DTO::SaveDialog, ShowSaveDialog::Fn as ShowSaveDialog},
};
use serde_json::json;
use tauri::{Emitter, Manager};
use url::Url;

use crate::{
	ApplicationState::DTO::Document::DocumentStateDTO::DocumentDocumentStateDTO as DocumentStateDTO,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
