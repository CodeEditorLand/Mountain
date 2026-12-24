//! # LibraryMountain::IPC::WindServiceHandlers::Native::Terminal::LocalPTY: LocalPTY handlers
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

pub mod AttachToProcess;

pub mod LocalPTYCreateProcess;

pub mod LocalPTYFreePortKillProcess;

pub mod LocalPTYResize;

pub mod DetachFromProcess;

pub mod LocalPTYGetDefaultShell;

pub mod LocalPTYGetEnvironment;

pub mod LocalPTYGetProfiles;
