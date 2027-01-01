//! # LibraryMountain::FileSystem::Struct: native read-only tree-view provider
//!
//! ## Contract
//!
//! - `MountainFileSystem` (native read-only tree-view provider) implements
//!   `Environment::RuntimeEnvironment` and `TreeView::Provider::Trait`.
//! - `New::Fn` builds the provider around the Tauri app handle;
//!   `CreateTreeItemDTO::Fn` builds one VS Code-shaped tree item.
//!
//! ## Limits
//!
//! - The struct file holds the declaration only; the methods and trait impls
//!   live in the child files.

#[derive(Clone)]
/// Native read-only tree-view provider for the workspace file explorer.
pub struct MountainFileSystem {

	/// Tauri app handle used to reach the application runtime.
	AppicationHandle:AppHandle,
}

pub mod CreateTreeItemDTO;

pub mod ImplEnvironment;

pub mod ImplTreeViewProvider;

pub mod New;

use tauri::AppHandle;
