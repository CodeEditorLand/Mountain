//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Methods::Lifecycle: custom editor document lifecycle
//!
//! ## Categories
//!
//! - `Documents` groups the custom-editor document lifecycle methods:
//!   `CreateCustomEditorDocument`, `CustomEditorRunTime`,
//!   `DisposeCustomEditorDocument`, `DisposeCustomEditorEdits` and
//!   `MirrorCustomEditorDocument`.
//! - `Persistence` groups the mirror-removal, resolution and save methods:
//!   `RemoveCustomEditorDocumentMirror`, `ResolveCustomEditorDetailed`,
//!   `SaveCustomEditorDocument` and `SaveCustomEditorDocumentAs`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Lifecycle::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod Documents;

pub mod Persistence;

pub use Documents::*;

pub use Persistence::*;
