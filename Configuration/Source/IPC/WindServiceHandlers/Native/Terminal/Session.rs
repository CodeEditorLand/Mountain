//! # LibraryMountain::IPC::WindServiceHandlers::Native::Terminal::Session: Session handlers
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns one handler.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Remaining `localPty` atoms: cwd, clear buffer, signal, shutdown and
/// acknowledge.
pub mod PTYMisc;

pub mod ExpandTerminalLayout;

pub mod ReviveTerminalProcesses;

pub mod SerializeTerminalState;

pub mod StripRepaintBlocks;

pub mod TerminalProcessDetails;

pub mod TerminalReplayEvent;

pub mod TerminalCreate;

pub mod TerminalDispose;

pub mod TerminalHide;

pub mod TerminalSendText;

pub mod TerminalShow;

#[cfg(test)]
pub mod Test;
