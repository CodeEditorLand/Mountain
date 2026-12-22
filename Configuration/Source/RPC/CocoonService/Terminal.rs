//! # LibraryMountain::RPC::CocoonService::Terminal: terminal handlers
//!
//! ## Contract
//!
//! - Declares the eight terminal-domain handler modules:
//!   `AcceptTerminalClosed`, `AcceptTerminalOpened`,
//!   `AcceptTerminalProcessData`, `AcceptTerminalProcessID`, `CloseTerminal`,
//!   `OpenTerminal`, `ResizeTerminal` and `TerminalInput`.
//! - `MUST` expose each handler only through its child module (mechanism: `pub
//!   mod` declarations).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own terminal
//!   lifecycle, I/O, notifications and resize.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// AcceptTerminalClosed handler: forwards a terminal-closed notification to
/// Sky.
pub mod AcceptTerminalClosed;

/// AcceptTerminalOpened handler: forwards a terminal-opened notification to
/// Sky.
pub mod AcceptTerminalOpened;

/// AcceptTerminalProcessData handler: forwards process output from a terminal.
pub mod AcceptTerminalProcessData;

/// AcceptTerminalProcessID handler: forwards the terminal's resolved PID to
/// Sky.
pub mod AcceptTerminalProcessID;

/// CloseTerminal handler: closes an open terminal.
pub mod CloseTerminal;

/// OpenTerminal handler: opens a new terminal emulator.
pub mod OpenTerminal;

/// ResizeTerminal handler: resizes an open terminal.
pub mod ResizeTerminal;

/// TerminalInput handler: sends input data to an open terminal.
pub mod TerminalInput;
