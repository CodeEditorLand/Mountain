//! # LibraryMountain::Binary::IPC::Workspace: workspace and renderer Tauri commands
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
//!
//! ## Contract
//!
//! - Declares the workspace command modules: `WorkSpaceFolderCommand`,
//!   `RenderDevLogCommand` and `VineSubscribeCommand`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its command.

/// Open, list or close all workspace folders.
pub mod WorkSpaceFolderCommand;

/// Forward a renderer dev-log entry to Mountain's dev-log sink.
pub mod RenderDevLogCommand;

/// Subscribe to Vine notification broadcasts and query the subscriber count.
pub mod VineSubscribeCommand;
