//! # Mountain::IPC::WindServiceHandlers::Terminal: terminal handlers
//!
//! ## What this is
//!
//! Terminal handlers in two families: `Terminal*` operating on PTYs registered
//! via `Terminal::Provider::Trait` (every method takes a provider-assigned
//! `terminal_id`) and `LocalPTY*` read-only platform queries (profiles, default
//! shell, environment, free-port kill, create, resize). It declares
//! `AttachToProcess`, `DetachFromProcess`, `LocalPTYCreateProcess`,
//! `LocalPTYFreePortKillProcess`, `LocalPTYResize`, `LocalPTYGetDefaultShell`,
//! `LocalPTYGetEnvironment`, `LocalPTYGetProfiles`, `ReviveTerminalProcesses`,
//! `SerializeTerminalState`, `TerminalCreate`, `TerminalDispose`,
//! `TerminalHide`, `TerminalSendText`, `TerminalShow` and `TerminalRouter`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own each
//!   handler.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod AttachToProcess;

pub mod LocalPTYCreateProcess;

pub mod LocalPTYFreePortKillProcess;

pub mod LocalPTYResize;

pub mod DetachFromProcess;

pub mod LocalPTYGetDefaultShell;

pub mod LocalPTYGetEnvironment;

pub mod LocalPTYGetProfiles;

/// Remaining `localPty` atoms: cwd, clear buffer, signal, shutdown.
pub mod PtyMisc;

pub mod ReviveTerminalProcesses;

pub mod SerializeTerminalState;

pub mod TerminalCreate;

pub mod TerminalDispose;

pub mod TerminalHide;

pub mod TerminalSendText;

pub mod TerminalShow;

pub mod TerminalRouter;
