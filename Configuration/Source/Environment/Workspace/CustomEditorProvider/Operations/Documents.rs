//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Operations::Documents: custom editor document lookup
//!
//! Router for the custom-editor document lookup, key and DTO operations; each
//! child owns one operation.

#[path = "CustomDocumentDTOOf.rs"]
pub mod CustomDocumentDTOOf;

#[path = "CustomEditorDocumentKey.rs"]
pub mod CustomEditorDocumentKey;

#[path = "GetCustomEditorDocument.rs"]
pub mod GetCustomEditorDocument;

#[path = "GetCustomEditorDocumentByHandle.rs"]
pub mod GetCustomEditorDocumentByHandle;

#[path = "GetCustomEditorDocuments.rs"]
pub mod GetCustomEditorDocuments;

#[path = "DisposeCustomEditorDocumentsForViewType.rs"]
pub mod DisposeCustomEditorDocumentsForViewType;
