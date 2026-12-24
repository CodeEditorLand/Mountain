//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Search: search handlers
//!
//! ## Contract
//!
//! - Declares the search handlers `FindFiles`, `FindInFiles` and the
//!   `SearchRouter` dispatcher.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `SearchRouter` owns dispatch.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "Search/FindFiles.rs"]
pub mod FindFiles;

#[path = "Search/FindInFiles.rs"]
pub mod FindInFiles;

#[path = "Search/SearchRouter.rs"]
pub mod SearchRouter;
