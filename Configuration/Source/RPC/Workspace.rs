//! # Mountain::RPC::Workspace: workspace RPC service
//!
//! ## What this is
//!
//! Workspace RPC service: `WorkspaceService::Struct` is the impl handle, with
//! `WorkspaceFolder::Struct` and `TextDocumentInfo::Struct` as the wire DTOs.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own
//!   routing.
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// Text document info DTO: models an open document's URI, version, and language
/// ID.
pub mod TextDocumentInfo;

/// Workspace folder DTO: models a single workspace folder with URI and name.
pub mod WorkspaceFolder;

/// Workspace RPC service: routes file-and-workspace requests from the extension
/// host.
pub mod WorkspaceService;
