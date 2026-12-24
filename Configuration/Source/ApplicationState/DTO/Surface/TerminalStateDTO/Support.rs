//! # LibraryMountain::ApplicationState::DTO::Surface::TerminalStateDTO::Support: private helpers
//!
//! ## Contract
//!
//! - Declares the private helper modules used by `TerminalStateDTO`:
//!   `MaxTerminalNameLength`, `MaxShellPathLength`, `MaxShellArguments`,
//!   `MaxArgumentLength` and `MaxEnvironmentVariables`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one helper.

pub(super) mod MaxTerminalNameLength;

pub(super) mod MaxShellPathLength;

pub(super) mod MaxShellArguments;

pub(super) mod MaxArgumentLength;

pub(super) mod MaxEnvironmentVariables;
