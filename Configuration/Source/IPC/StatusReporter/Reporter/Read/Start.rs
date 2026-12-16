//! # Reporter::Read::Start: the process start instant
//!
//! ## What this is
//!
//! The `SystemTime` every uptime in this family is measured from.
//!
//! ## What it refuses
//!
//! - A second clock: `Reporter::Struct` holds the one start instant.

use std::time::SystemTime;

use crate::IPC::StatusReporter::Reporter::Struct;

pub(crate) fn Fn(Reporter:&Struct) -> SystemTime { Reporter.start_time }
