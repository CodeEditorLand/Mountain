//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::State::Access: custom editor state access
//!
//! Router for the sidecar, option and document access helpers; each child owns
//! one operation.

#[path = "LookupSidecarForHandle.rs"]
pub mod LookupSidecarForHandle;

#[path = "LookupSidecarForViewType.rs"]
pub mod LookupSidecarForViewType;

#[path = "ProviderOptionsRegistry.rs"]
pub mod ProviderOptionsRegistry;

#[path = "WithDocuments.rs"]
pub mod WithDocuments;

#[path = "WithProviderOptions.rs"]
pub mod WithProviderOptions;
