//! # LibraryMountain::RPC::Service::Workspace: workspace RPC declarations
//!
//! ## Contract
//!
//! - Schema index: declares `TextDocumentInfo`, `WorkspaceFolder` and
//!   `WorkspaceService`; holds no definition of its own.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the DTOs and the
//!   service handle.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// Text document info DTO: models an open document's URI, version, and language
/// ID.
pub mod TextDocumentInfo;

/// Workspace folder DTO: models a single workspace folder with URI and name.
pub mod WorkspaceFolder;

/// Workspace RPC service handle: holds an optional workspace root.
pub mod WorkspaceService;
