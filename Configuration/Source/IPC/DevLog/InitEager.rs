//! # Mountain::IPC::DevLog::InitEager: eager dev-log sink init
//!
//! ## What this is
//!
//! Forces the file sink to initialise before the first `dev_log!` so a panic
//! on the boot path still produces a header line and opt-in path; harmless to
//! call repeatedly.
//!
//! ## What it refuses
//!
//! - Nothing at this level: initialization errors are ignored.

use crate::IPC::DevLog::WriteToFile;

pub fn Fn() { let _ = WriteToFile::InitFileSink(); }
