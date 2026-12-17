//! # Mountain::RPC::CocoonService::Workspace: workspace handlers
//!
//! ## What this is
//!
//! Workspace-domain handlers for `CocoonService`: `ApplyEdit`, `OpenDocument`,
//! `SaveAll`, `UpdateConfiguration` and `UpdateWorkSpaceFolders` covering
//! document open/save, edit application, configuration changes and
//! workspace-folder updates.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own
//!   document operations.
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
