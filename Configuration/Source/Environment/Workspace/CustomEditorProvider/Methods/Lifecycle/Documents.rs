//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Methods::Lifecycle::Documents: custom editor document lifecycle
//!
//! Router for the custom-editor document lifecycle methods; each child owns one
//! method.

#[path = "CreateCustomEditorDocument.rs"]
pub mod CreateCustomEditorDocument;

#[path = "CustomEditorRunTime.rs"]
pub mod CustomEditorRunTime;

#[path = "DisposeCustomEditorDocument.rs"]
pub mod DisposeCustomEditorDocument;

#[path = "DisposeCustomEditorEdits.rs"]
pub mod DisposeCustomEditorEdits;

#[path = "MirrorCustomEditorDocument.rs"]
pub mod MirrorCustomEditorDocument;
