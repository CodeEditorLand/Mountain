//! # LibraryMountain::ProcessManagement::CocoonManagement::Contract::Restart: bundle probe and restart budget
//!
//! Router for the bundled-entry probe and restart budget constants; each child
//! owns one constant.

/// Relative path to the bundled Cocoon entry module.
#[path = "CocoonBundleProbe.rs"]
pub mod CocoonBundleProbe;

/// Restart-attempt ceiling for the crash-loop budget.
#[path = "MaxRestartAttempts.rs"]
pub mod MaxRestartAttempts;

/// Quiet window that resets the restart budget.
#[path = "RestartWindowSeconds.rs"]
pub mod RestartWindowSeconds;
