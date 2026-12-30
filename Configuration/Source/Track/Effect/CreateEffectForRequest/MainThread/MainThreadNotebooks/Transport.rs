//! # CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Transport: ext-host notebook notifications
//!
//! ## Contract
//!
//! - `NotifyExtHost::Fn(&str, Value)`: sends one `cocoon-main` notification.
//!
//! ## Limits
//!
//! - Fire-and-forget notifications; failures are logged and ignored. The
//!   notebook editor-properties/document-changed Sky channels were owned by
//!   the refused MainThread notebook arms and are removed: stock
//!   `MainThreadNotebookDocuments`/`MainThreadNotebookEditors` own ext-host
//!   document and editor updates.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Ext-host notebook notification sender.
#[path = "Transport/NotifyExtHost.rs"]
pub mod NotifyExtHost;
