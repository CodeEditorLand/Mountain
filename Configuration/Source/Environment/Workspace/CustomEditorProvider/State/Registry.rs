//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::State::Registry: custom editor registries
//!
//! Router for the document/provider option registries and their lookups; each
//! child owns one item or operation.

#[path = "CustomEditorDocuments.rs"]
pub mod CustomEditorDocuments;

#[path = "CustomEditorProviderOptions.rs"]
pub mod CustomEditorProviderOptions;

#[path = "CustomEditorRegistry.rs"]
pub mod CustomEditorRegistry;

#[path = "DocumentRegistry.rs"]
pub mod DocumentRegistry;

#[path = "GetRegistry.rs"]
pub mod GetRegistry;

#[path = "NowMillis.rs"]
pub mod NowMillis;
