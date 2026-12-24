
use std::sync::OnceLock;


use Common::Probe::Diagnostics;

use crate::IPC::DevLog::IsEnabled::TagCache::Static as TagCache;


/// Borrow the cached, lowercased `Trace` tag list.
pub(in crate::IPC::DevLog) fn Fn() -> &'static Vec<String> {
	TagCache.get_or_init(|| {
		match std::env::var(Diagnostics::Trace::Variable_Trace::Const) {
			Ok(Val) => {
				Val.split(',').map(|S| S.trim().to_lowercase()).collect()
			},
			Err(_) => vec![],
		}
	})
}
