//! # CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Document: notebook document hydration, saving and status-bar helpers
//!
//! ## Contract
//!
//! - `HydrateNotebookFromEnvironment::Fn(&MountainEnvironment, &str, &Value,
//!   &str) -> Option<Value>`: resolves the managed run time, hydrates a `file:`
//!   notebook through the matching serializer and pulls its cell status-bar
//!   items.
//! - `SaveNotebook::Fn(&Arc<ApplicationRunTime>, &Value) -> Result<bool,
//!   String>`: serializes the stored document through
//!   `ExtHostNotebook$notebookToData`, sends the bytes to `sky://workspace/save`,
//!   marks the document saved and mirrors the dirty/saved transition to the ext
//!   host only after Sky acknowledges.
//! - `HydrateNotebook::Fn`, `ReadNotebookBytes::Fn`, `ProvideCellStatusBar::Fn`
//!   and `NotebookModelAddData::Fn`: internal hydration, file reading,
//!   status-bar pull and model add-data builders.
//!
//! ## Limits
//!
//! - Only `file:` URIs are hydrated; other schemes stay empty.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Environment hydration entry point.
#[path = "Document/HydrateNotebookFromEnvironment.rs"]
pub mod HydrateNotebookFromEnvironment;

/// Notebook save effect.
#[path = "Document/SaveNotebook.rs"]
pub mod SaveNotebook;

/// Notebook hydrator.
#[path = "Document/HydrateNotebook.rs"]
pub mod HydrateNotebook;

/// File notebook reader.
#[path = "Document/ReadNotebookBytes.rs"]
pub mod ReadNotebookBytes;

/// Cell status-bar pull.
#[path = "Document/ProvideCellStatusBar.rs"]
pub mod ProvideCellStatusBar;

/// Notebook model add-data builder.
#[path = "Document/NotebookModelAddData.rs"]
pub mod NotebookModelAddData;
