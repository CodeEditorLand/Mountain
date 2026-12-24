//! # LibraryMountain::Command::Bootstrap::Commands::PickWorkspaceFolder: workspace-folder picker
//!
//! ## Contract
//!
//! - `CommandPickWorkspaceFolder::Fn`: native implementation of VS Code's
//!   `_workbench.pickWorkspaceFolder`.
//! - `PickWorkspaceFolderOptions::Fn` and `WorkspaceFolderParent::Fn`: the
//!   argument-unwrapping and parent-path helpers the picker uses.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the command and
//!   its helpers.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Native `_workbench.pickWorkspaceFolder` quick-pick picker.
pub mod CommandPickWorkspaceFolder;

/// Extracts the quick-pick options object from nested command arguments.
pub mod PickWorkspaceFolderOptions;

/// Returns the parent path of a folder URI for the quick-pick description.
pub mod WorkspaceFolderParent;
