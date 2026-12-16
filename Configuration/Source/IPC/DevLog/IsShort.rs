//! # IPC::DevLog::IsShort: the short-trace switch
//!
//! ## What this is
//!
//! Whether `Trace=short` is set, which enables path aliasing and
//! consecutive-duplicate compression in `dev_log!`.
//!
//! ## What it refuses
//!
//! - A re-read per call: the tag list is parsed once and cached, so a logging
//!   call does not pay for an environment read.
//!
//! Implementation detail: `Const` is the cached answer, read by `Fn` alone.

use std::sync::OnceLock;

use crate::IPC::DevLog::IsEnabled;

static Const:OnceLock<bool> = OnceLock::new();

pub fn Fn() -> bool {
	*Const.get_or_init(|| IsEnabled::EnabledTags().iter().any(|T| T == "short"))
}
