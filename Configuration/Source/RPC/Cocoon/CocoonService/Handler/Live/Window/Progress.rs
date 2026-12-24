//! # LibraryMountain::RPC::Cocoon::CocoonService::Window::Progress: progress handlers
//!
//! ## Contract
//!
//! - Declares the two progress handler modules: `ReportProgress` and
//!   `ShowProgress`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.

/// ReportProgress handler: reports progress on a long-running operation.
pub mod ReportProgress;

/// ShowProgress handler: displays a progress indicator in the UI.
pub mod ShowProgress;
