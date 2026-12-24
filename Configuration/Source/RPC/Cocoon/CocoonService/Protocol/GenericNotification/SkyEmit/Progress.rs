//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::SkyEmit::Progress: progress sky emits
//!
//! ## Contract
//!
//! - Declares the five progress sky-emit handler modules: `ProgressComplete`,
//!   `ProgressEnd`, `ProgressReport`, `ProgressStart` and `ProgressUpdate`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each emit.

/// Emits `sky://progress/complete` with the report id.
pub mod ProgressComplete;

/// Emits `sky://notification/progress-end` with the report id.
pub mod ProgressEnd;

/// Emits `sky://notification/progress-update` with id, increment and message.
pub mod ProgressReport;

/// Emits `sky://progress/start` with id, title, location and cancellable.
pub mod ProgressStart;

/// Emits `sky://progress/update` with id, message and increment.
pub mod ProgressUpdate;
