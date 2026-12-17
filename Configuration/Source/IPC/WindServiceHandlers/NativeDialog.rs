//! # Mountain::IPC::WindServiceHandlers::NativeDialog: dialog handlers
//!
//! ## What this is
//!
//! Declaration file for the native open/save dialog handler atoms; it
//! declares `DialogFilter`, `ParseDialogFilters` and `ShowOpenDialog` and
//! holds no definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own dialog
//!   behaviour.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod DialogFilter;

pub mod ParseDialogFilters;

pub mod ShowOpenDialog;
