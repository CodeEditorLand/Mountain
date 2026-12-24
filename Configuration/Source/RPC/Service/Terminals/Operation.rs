//! # LibraryMountain::RPC::Service::Terminals::Operation: terminal operations
//!
//! ## Contract
//!
//! - Declares the seven terminal operation modules: `CreateTerminal`,
//!   `SendTextToTerminal`, `DisposeTerminal`, `ShowTerminal`, `HideTerminal`,
//!   `GetTerminalProcessID` and `ResizeTerminal`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each operation.

/// Creates a terminal through the attached provider.
pub mod CreateTerminal;

/// Sends text to a terminal through the attached provider.
pub mod SendTextToTerminal;

/// Disposes a terminal through the attached provider.
pub mod DisposeTerminal;

/// Shows a terminal through the attached provider.
pub mod ShowTerminal;

/// Hides a terminal through the attached provider.
pub mod HideTerminal;

/// Reads a terminal's process id through the attached provider.
pub mod GetTerminalProcessID;

/// Resizes a terminal through the attached provider.
pub mod ResizeTerminal;
