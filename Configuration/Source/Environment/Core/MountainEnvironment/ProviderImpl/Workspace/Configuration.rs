//! # LibraryMountain::Environment::Core::MountainEnvironment::ProviderImpl::Workspace::Configuration: configuration and workspace trait implementations
//!
//! Router for the configuration, extension-management, workspace,
//! workspace-edit-applier and custom-editor trait implementations; each child
//! owns one trait implementation.

#[path = "ImplProvider_ConfigurationInspectorTrait.rs"]
pub mod ImplProvider_ConfigurationInspectorTrait;

#[path = "ImplProvider_ConfigurationProviderTrait.rs"]
pub mod ImplProvider_ConfigurationProviderTrait;

#[path = "ImplProvider_ExtensionManagementTrait.rs"]
pub mod ImplProvider_ExtensionManagementTrait;

#[path = "ImplProvider_WorkspaceProviderTrait.rs"]
pub mod ImplProvider_WorkspaceProviderTrait;

#[path = "ImplProvider_WorkspaceEditApplierTrait.rs"]
pub mod ImplProvider_WorkspaceEditApplierTrait;

#[path = "ImplProvider_CustomEditorTrait.rs"]
pub mod ImplProvider_CustomEditorTrait;
