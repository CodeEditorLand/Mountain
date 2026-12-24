//! # LibraryMountain::IPC::WindServiceHandlers::Native::Terminal: schema index for terminal handlers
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

pub mod TerminalRouter;

pub mod LocalPTY;

pub mod Session;
