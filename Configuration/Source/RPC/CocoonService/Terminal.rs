//! # LibraryMountain::RPC::CocoonService::Terminal: terminal handlers
//!
//! ## Contract
//!
//! - Declares the eight terminal-domain handler modules:
//!   `AcceptTerminalClosed`, `AcceptTerminalOpened`,
//!   `AcceptTerminalProcessData`, `AcceptTerminalProcessID`, `CloseTerminal`,
//!   `OpenTerminal`, `ResizeTerminal` and `TerminalInput`.
//! - Only `ResizeTerminal` has a live caller: the `terminal.resize`
//!   notification reaches it through `GenericNotification::TerminalResize`.
//!   The other seven modules are legacy typed handlers with no RPC in
//!   `Vine.proto` and no live caller.
//! - `MUST` expose each handler only through its child module (mechanism:
//!   `pub mod` declarations).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `ResizeTerminal` owns the live
//!   resize handler, and the other children are retained legacy reference
//!   only.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// Legacy (unreachable) AcceptTerminalClosed handler: forwards a terminal-closed
/// notification to Sky.
pub mod AcceptTerminalClosed;

/// Legacy (unreachable) AcceptTerminalOpened handler: forwards a terminal-opened
/// notification to Sky.
pub mod AcceptTerminalOpened;

/// Legacy (unreachable) AcceptTerminalProcessData handler: forwards process
/// output from a terminal.
pub mod AcceptTerminalProcessData;

/// Legacy (unreachable) AcceptTerminalProcessID handler: forwards the
/// terminal's resolved PID to Sky.
pub mod AcceptTerminalProcessID;

/// Legacy (unreachable) CloseTerminal handler: closes an open terminal.
pub mod CloseTerminal;

/// Legacy (unreachable) OpenTerminal handler: opens a new terminal emulator.
pub mod OpenTerminal;

/// ResizeTerminal handler: resizes an open terminal.
pub mod ResizeTerminal;

/// Legacy (unreachable) TerminalInput handler: sends input data to an open
/// terminal.
pub mod TerminalInput;
