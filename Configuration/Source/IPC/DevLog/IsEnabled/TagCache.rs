//! # LibraryMountain::IPC::DevLog::IsEnabled::TagCache: parsed lowercase `Trace` tag list, initialised on first use

/// Parsed lowercase `Trace` tag list, initialised on first use.
pub(in crate::IPC::DevLog::Support::IsEnabled) static Static: OnceLock<
	Vec<String>,
> = OnceLock::new();

use std::sync::OnceLock;

use Common::Probe::Diagnostics;
