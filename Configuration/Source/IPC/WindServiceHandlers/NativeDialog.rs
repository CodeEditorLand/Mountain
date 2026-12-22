//! # LibraryMountain::IPC::WindServiceHandlers::NativeDialog: native dialog handler index
//!
//! ## Contract
//!
//! - `MUST` declare the dialog handler children `DialogFilter`,
//!   `ParseDialogFilters` and `ShowOpenDialog`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own dialog
//!   behaviour.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod DialogFilter;

pub mod ParseDialogFilters;

pub mod ShowOpenDialog;
