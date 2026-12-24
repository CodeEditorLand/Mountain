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

pub mod FindFiles;

pub mod FindInFiles;

pub mod SearchRouter;
