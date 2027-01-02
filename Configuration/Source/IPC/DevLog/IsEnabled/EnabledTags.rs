//! # LibraryMountain::IPC::DevLog::IsEnabled::EnabledTags: borrow the cached, lowercased `Trace` tag list

/// Borrow the cached, lowercased `Trace` tag list.
pub(in crate::IPC::DevLog) fn Fn() -> &'static Vec<String> {
	TagCache.get_or_init(|| {
		match Hosted::Environment::Read::String(
			Diagnostics::Trace::Variable_Trace::Const,
		) {
			Some(Val) => {
				Val.split(',').map(|S| S.trim().to_lowercase()).collect()
			},
			None => vec![],
		}
	})
}

use std::sync::OnceLock;

use Common::Probe::Diagnostics;

use crate::IPC::DevLog::IsEnabled::TagCache::Static as TagCache;
