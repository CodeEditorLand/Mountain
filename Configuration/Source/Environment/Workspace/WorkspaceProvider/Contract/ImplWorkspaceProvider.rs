//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Contract::ImplWorkspaceProvider: workspace provider trait implementation categories
//!
//! ## Categories
//!
//! - `Documents` groups the open-file, document-mirror, diff, encoding and
//!   edit-sequence methods: `OpenFile`, `GetTextDocuments`, `GetTextDiff`,
//!   `Decode`, `Encode` and `ApplyEditSequence`.
//! - `Folders` groups the workspace-folder info, name, configuration, root
//!   path, folder lookup, relative path, folder update and remote exec server
//!   methods.
//! - `Registration` groups the watcher and provider-registration methods; its
//!   `Providers`, `SearchProviders` and `ServiceProviders` categories split the
//!   `Register*Provider` leaves by registry owner.
//! - `Search` groups the workspace walk and search-provider methods.
//! - `Subscriptions` groups the `OnWill*`/`OnDid*` event subscription methods.
//! - `Tunnels` groups `OpenTunnel` and `GetTunnels`.
//! - `Trust` groups `IsWorkSpaceTrusted`, `RequestWorkSpaceTrust` and
//!   `IsResourceTrusted`.
//! - `WorkspaceProviderTrait` owns the
//!   `Workspace::Provider::WorkspaceProviderTrait` implementation for
//!   `MountainEnvironment`; each method delegates to one nameless `Fn` leaf in
//!   the category that owns the method.
//!
//! The category modules are declared here and the trait implementation lives in
//! `WorkspaceProviderTrait`; the path `ImplWorkspaceProvider` remains the entry
//! point of the decomposed module.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod Documents;

pub mod Folders;

pub mod Registration;

pub mod Search;

pub mod Subscriptions;

pub mod Tunnels;

pub mod Trust;

pub mod WorkspaceProviderTrait;
