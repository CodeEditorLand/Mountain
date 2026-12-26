//! # LibraryMountain::Environment::Core::MountainEnvironment::ProviderImpl::Workspace: workspace provider trait implementations
//!
//! ## Categories
//!
//! - `Configuration` groups the configuration, extension-management, workspace,
//!   workspace-edit-applier and custom-editor trait implementations:
//!   `ImplProvider_ConfigurationInspectorTrait`,
//!   `ImplProvider_ConfigurationProviderTrait`,
//!   `ImplProvider_ExtensionManagementTrait`,
//!   `ImplProvider_WorkspaceProviderTrait`,
//!   `ImplProvider_WorkspaceEditApplierTrait` and
//!   `ImplProvider_CustomEditorTrait`.
//! - `Document` groups the document, filesystem, reader, writer, watcher and
//!   search trait implementations: `ImplProvider_DocumentProviderTrait`,
//!   `ImplProvider_FileSystemProviderTrait`, `ImplProvider_ReaderTrait`,
//!   `ImplProvider_WriterTrait`, `ImplProvider_WatcherTrait` and
//!   `ImplProvider_SearchTrait`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Workspace::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod Configuration;

pub mod Document;

pub use Configuration::*;

pub use Document::*;
