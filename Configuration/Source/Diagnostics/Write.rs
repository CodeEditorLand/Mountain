//! # LibraryMountain::Diagnostics::Write: stderr and session-file writers
//!
//! ## Contract
//!
//! - `DebugWrite::Fn(Tag, Message)`: writes one `debug_log!` line in the
//!   `dev_log!` format to stderr and the session file sink.
//! - `ResearchPreviewWrite::Fn(Tag, Message)`: writes one `ResearchPreview!`
//!   line to stderr and the session file sink.
//!
//! ## Limits
//!
//! - Compiled only with the matching feature (`Debug` / `ResearchPreview`).
//! - Nothing at this level: declaration file; the children own each writer.

pub mod DebugWrite;

pub mod ResearchPreviewWrite;
