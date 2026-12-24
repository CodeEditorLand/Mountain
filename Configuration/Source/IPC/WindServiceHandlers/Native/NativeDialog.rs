//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeDialog: native dialog handler index
//!
//! ## Contract
//!
//! - `MUST` declare the dialog handler children `DialogFilter`,
//!   `ParseDialogFilters` and `ShowOpenDialog`.
//! - `ShowOpenDialog` backs both `nativeHost:showOpenDialog` (through the
//!   NativeHost delegate) and `nativeDialog:showOpenDialog`;
//!   `ParseDialogFilters` backs `nativeDialog:parseDialogFilters`.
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
