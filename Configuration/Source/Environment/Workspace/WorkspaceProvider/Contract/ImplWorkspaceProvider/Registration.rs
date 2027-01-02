//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Contract::ImplWorkspaceProvider::Registration: watcher and provider registration methods
//!
//! Router for the watcher and provider-registration methods:
//!
//! - `CreateFileSystemWatcher` owns the file-system watcher registration.
//! - `Providers` groups the file-system, text-document content, task,
//!   notebook serializer, remote-authority resolver and resource-label
//!   formatter registrations.
//! - `SearchProviders` groups the file, text and AI text-search provider
//!   registrations.
//! - `ServiceProviders` groups the tunnel, canonical-URI, edit-session
//!   identity, port-attributes, timeline and workspace-timeline
//!   registrations.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod CreateFileSystemWatcher;

pub mod Providers;

pub mod SearchProviders;

pub mod ServiceProviders;
