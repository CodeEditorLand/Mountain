//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Operations: custom editor operations
//!
//! ## Categories
//!
//! - `Documents` groups the custom-editor document lookup, key and DTO
//!   operations: `CustomDocumentDTOOf`, `CustomEditorDocumentKey`,
//!   `GetCustomEditorDocument`, `GetCustomEditorDocumentByHandle`,
//!   `GetCustomEditorDocuments` and
//!   `DisposeCustomEditorDocumentsForViewType`.
//! - `Calls` groups the state, validation and proxy operations:
//!   `NewDocumentState`, `NormalizeCustomEditorInitData`, `ProxyCustomEditor`,
//!   `ValidateCustomEditorCall` and `EmitSky`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Operations::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod Documents;

pub mod Calls;

pub use Documents::*;

pub use Calls::*;
