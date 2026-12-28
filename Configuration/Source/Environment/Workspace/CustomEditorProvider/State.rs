//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::State: custom editor state
//!
//! ## Categories
//!
//! - `Registry` groups the document/provider option registries and their
//!   lookups: `CustomEditorDocuments`, `CustomEditorProviderOptions`,
//!   `CustomEditorRegistry`, `DocumentRegistry`, `GetRegistry` and `NowMillis`.
//! - `Access` groups the sidecar, option and document access helpers:
//!   `LookupSidecarForHandle`, `LookupSidecarForViewType`,
//!   `ProviderOptionsRegistry`, `WithDocuments` and `WithProviderOptions`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`State::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod Registry;

pub mod Access;

pub use Registry::*;

pub use Access::*;
