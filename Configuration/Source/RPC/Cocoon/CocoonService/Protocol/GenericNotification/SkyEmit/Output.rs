//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::SkyEmit::Output: output-channel emits
//!
//! ## Contract
//!
//! - Declares the eight output-channel sky-emit handler modules:
//!   `OutputAppend`, `OutputAppendLine`, `OutputClear`, `OutputCreate`,
//!   `OutputDispose`, `OutputHide`, `OutputReplace` and `OutputShow`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each emit and
//!   any state update.

/// Records and coalesces an output append on `sky://output/append`.
pub mod OutputAppend;

/// Records and emits one complete output line on `sky://output/append`.
pub mod OutputAppendLine;

/// Clears a stored output channel and emits `sky://output/clear`.
pub mod OutputClear;

/// Registers an output channel and emits `sky://output/create`.
pub mod OutputCreate;

/// Removes a stored output channel and emits `sky://output/dispose`.
pub mod OutputDispose;

/// Marks an output channel hidden and emits `sky://output/hide`.
pub mod OutputHide;

/// Replaces an output channel with a `sky://output/clear` plus append pair.
pub mod OutputReplace;

/// Marks an output channel visible and emits `sky://output/show`.
pub mod OutputShow;
