//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Contract::ImplWorkspaceProvider::Search: workspace search methods
//!
//! Router for the workspace walk, text search and search-provider
//! methods; each child owns one trait method implementation.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod FindFilesInWorkSpace;

pub mod FindTextInFiles;

pub mod FindFiles2;

pub mod InvokeFileSearchProvider;

pub mod InvokeTextSearchProvider;
