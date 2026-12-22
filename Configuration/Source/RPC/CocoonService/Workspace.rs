//! # LibraryMountain::RPC::CocoonService::Workspace: workspace handlers
//!
//! ## Contract
//!
//! - Declares the workspace handlers of `CocoonService`: `ApplyEdit`,
//!   `OpenDocument`, `SaveAll`, `UpdateConfiguration` and
//!   `UpdateWorkSpaceFolders`.
//! - `MUST NOT` hold any executable definition in this file.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one workspace
//!   handler.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// ApplyEdit handler: applies a text edit to an open document.
pub mod ApplyEdit;

/// OpenDocument handler: opens a document in the workspace.
pub mod OpenDocument;

/// SaveAll handler: saves all open documents.
pub mod SaveAll;

/// UpdateConfiguration handler: applies configuration changes from the
/// extension host.
pub mod UpdateConfiguration;

/// UpdateWorkSpaceFolders handler: notifies the environment of workspace folder
/// changes.
pub mod UpdateWorkSpaceFolders;
