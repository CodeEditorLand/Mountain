//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Contract::ImplWorkspaceProvider::Subscriptions: workspace event subscriptions
//!
//! Router for the `OnWill*`/`OnDid*` event subscription methods; each
//! child owns one trait method implementation.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod OnWillSaveTextDocument;

pub mod OnWillCreateFiles;

pub mod OnDidCreateFiles;

pub mod OnWillDeleteFiles;

pub mod OnDidDeleteFiles;

pub mod OnWillRenameFiles;

pub mod OnDidRenameFiles;

pub mod OnDidChangeWorkspaceFolders;

pub mod OnDidGrantWorkspaceTrust;

pub mod OnDidChangeTunnels;
