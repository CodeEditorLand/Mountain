//! # LibraryMountain::Diagnostics::Gate::TraceTagEnabled: dev_log Trace rules

/// Whether `Tag` is selected by the existing `dev_log!` `Trace` rules.
#[cfg(any(feature = "Debug", feature = "ResearchPreview"))]
pub fn Fn(Tag: &str) -> bool {
	IsEnabled::Fn(Tag) || super::TraceAllows::Fn(Tag, false)
}

#[cfg(any(feature = "Debug", feature = "ResearchPreview"))]
use crate::IPC::DevLog::IsEnabled;
