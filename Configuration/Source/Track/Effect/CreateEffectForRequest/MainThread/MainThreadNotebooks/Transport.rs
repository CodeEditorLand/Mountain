//! # CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Transport: ext-host notebook notifications and Sky emits
//!
//! ## Contract
//!
//! - `NotifyExtHost::Fn(&str, Value)`: sends one `cocoon-main` notification.
//! - `EmitNotebookEditorProperties::Fn(&Arc<ApplicationRunTime>, &str, &Value,
//!   &str, &Value)`: emits `sky://notebook/editor-properties-changed`.
//! - `EmitNotebookDocumentChanged::Fn(&Arc<ApplicationRunTime>, &str, &Value,
//!   Vec<Value>)`: emits `sky://notebook/document-changed`.
//!
//! ## Limits
//!
//! - Fire-and-forget notifications; emit failures are ignored.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Ext-host notebook notification sender.
#[path = "Transport/NotifyExtHost.rs"]
pub mod NotifyExtHost;

/// Notebook editor properties emit.
#[path = "Transport/EmitNotebookEditorProperties.rs"]
pub mod EmitNotebookEditorProperties;

/// Notebook document change emit.
#[path = "Transport/EmitNotebookDocumentChanged.rs"]
pub mod EmitNotebookDocumentChanged;
