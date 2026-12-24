//! # LibraryMountain::IPC::WindServiceHandlers::Editor: workbench editor channel index
//!
//! ## Contract
//!
//! - `MUST` keep the workbench-facing handlers `Configuration`, `Model`,
//!   `Output`, `Storage`, `UI` and `Webview` under the `Workbench` category and
//!   `Search`, `TreeView` and `Workspaces` under the `Workspace` category.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! ## Categories
//!
//! - `Workbench` groups the workbench editor handlers: `Configuration`, `Model`,
//!   `Output`, `Storage`, `UI` and `Webview`.
//! - `Workspace` groups the workspace view handlers: `Search`, `TreeView` and
//!   `Workspaces`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Editor::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod Workbench;

pub mod Workspace;

pub use Workbench::*;

pub use Workspace::*;
