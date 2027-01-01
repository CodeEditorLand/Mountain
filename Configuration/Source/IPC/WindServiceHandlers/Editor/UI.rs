//! # LibraryMountain::IPC::WindServiceHandlers::Editor::UI: schema index for UI IPC handlers
//!
//! ## Contract
//!
//! - Schema index: declares the UI-layer handler categories (decorations,
//!   keybindings, lifecycle, notifications, progress, quick input, themes,
//!   working copy and workspaces); holds no definition of its own.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its handler.
//!
//! ## Categories
//!
//! - `Interface` groups editor UI handler categories: `Decorations`,
//!   `Keybinding`, `Lifecycle`, `Notification`, `Progress` and `QuickInput`.
//! - `Workspace` groups workspace UI handler categories: `Themes`,
//!   `WorkingCopy` and `Workspaces`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`UI::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

#[path = "UI/Interface.rs"]
pub mod Interface;

#[path = "UI/Workspace.rs"]
pub mod Workspace;

pub use Interface::*;

pub use Workspace::*;
