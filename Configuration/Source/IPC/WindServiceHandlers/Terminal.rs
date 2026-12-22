//! # LibraryMountain::IPC::WindServiceHandlers::Terminal: schema index for terminal handlers
//!
//! ## Contract
//!
//! - Schema index: declares the `terminal:*` and `localPty:*` handler modules
//!   listed below; holds no definition of its own.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its handler.
//! - `TerminalRouter` owns command dispatch; `PTYMisc` groups the remaining
//!   `localPty` atoms.
//!
//! Schema index: this file declares its children and holds no definition of
//! its own.

pub mod AttachToProcess;

pub mod LocalPTYCreateProcess;

pub mod LocalPTYFreePortKillProcess;

pub mod LocalPTYResize;

pub mod DetachFromProcess;

pub mod LocalPTYGetDefaultShell;

pub mod LocalPTYGetEnvironment;

pub mod LocalPTYGetProfiles;

/// Remaining `localPty` atoms: cwd, clear buffer, signal, shutdown and
/// acknowledge.
pub mod PTYMisc;

pub mod ReviveTerminalProcesses;

pub mod SerializeTerminalState;

pub mod TerminalCreate;

pub mod TerminalDispose;

pub mod TerminalHide;

pub mod TerminalSendText;

pub mod TerminalShow;

pub mod TerminalRouter;
