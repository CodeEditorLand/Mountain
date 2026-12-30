//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Methods::Lifecycle::Persistence: custom editor persistence
//!
//! Router for the mirror-removal, resolution and save methods; each child owns
//! one method.

#[path = "BackupCustomEditorDocument.rs"]
pub mod BackupCustomEditorDocument;

#[path = "RemoveCustomEditorDocumentMirror.rs"]
pub mod RemoveCustomEditorDocumentMirror;

#[path = "ResolveCustomEditorDetailed.rs"]
pub mod ResolveCustomEditorDetailed;

#[path = "SaveCustomEditorDocument.rs"]
pub mod SaveCustomEditorDocument;

#[path = "SaveCustomEditorDocumentAs.rs"]
pub mod SaveCustomEditorDocumentAs;
