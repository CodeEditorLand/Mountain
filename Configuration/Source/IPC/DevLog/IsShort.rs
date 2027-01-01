//! # LibraryMountain::IPC::DevLog::IsShort: the short-trace switch
//!
//! ## Contract
//!
//! - `Fn() -> bool`: `true` when the parsed `Trace` list contains `short`.
//! - `MUST` cache the answer in `Const` on first call.
//!
//! ## Limits
//!
//! - A re-read per call is not performed: the first call freezes the answer and
//!   later environment changes are ignored.
//! Implementation detail: `Const` is the cached answer, read by `Fn` alone.

/// Whether `Trace` includes the `short` mode.
pub fn Fn() -> bool {

	*Const::Static.get_or_init(|| {
		IsEnabled::EnabledTags::Fn().iter().any(|T| T == "short")
	})
}

#[path = "IsShort/Const.rs"]
pub mod Const;

use std::sync::OnceLock;

use crate::IPC::DevLog::IsEnabled;
