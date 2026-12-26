//! # CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Execution: notebook execution update and projection helpers
//!
//! ## Contract
//!
//! - `UpdatesOf::Fn(&Value) -> Vec<Value>`: extracts the update array from a
//!   bare array or a `{ value: [...] }` serializable-buffer envelope.
//! - `ProjectExecution::Fn(&NotebookState, &Value, bool, bool) -> Vec<Value>`
//!   (async): projects execution outputs and execution state into the stored
//!   document cells and returns the `NotebookCellsChangeType` raw events
//!   (`kind` 8/9/12); a missing document is created as a minimal synthetic
//!   document. Under `ReactorMainThread` the writes await the notebook registry
//!   actors so the projection reads observe them.
//!
//! ## Limits
//!
//! - Raw event indices are the synthetic cell's position in the stored
//!   document.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Execution update extractor.
#[path = "Execution/UpdatesOf.rs"]
pub mod UpdatesOf;

/// Execution output projector.
#[path = "Execution/ProjectExecution.rs"]
pub mod ProjectExecution;
