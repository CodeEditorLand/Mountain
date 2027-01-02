//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Contract::ImplWorkspaceProvider::Registration::Providers: provider registration methods
//!
//! Router for the file-system, text-document content, task, notebook
//! serializer, remote-authority resolver and resource-label formatter
//! registrations; each child owns one trait method implementation.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod RegisterFileSystemProvider;

pub mod RegisterTextDocumentContentProvider;

pub mod RegisterTaskProvider;

pub mod RegisterNotebookSerializer;

pub mod RegisterRemoteAuthorityResolver;

pub mod RegisterResourceLabelFormatter;
