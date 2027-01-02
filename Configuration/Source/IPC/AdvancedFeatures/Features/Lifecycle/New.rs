//! # LibraryMountain::IPC::AdvancedFeatures::Features::Lifecycle::New: create the state with empty counters, an empty cache and an empty session map

impl AdvancedFeaturesFeatures {
	/// Create the state with empty counters, an empty cache and an empty
	/// session map.
	pub fn new(runtime: Arc<ApplicationRunTime>) -> Self {
		dev_log!("lifecycle", "Initializing advanced IPC features");

		Self {
			collaboration_sessions: Arc::new(BBTreeMap::new()),

			message_cache: Arc::new(Mutex::new(MessageCache {
				cache_hits: 0,
				cache_misses: 0,
				cache_size: 0,
				cached_messages: BBTreeMap::new(),
			})),

			performance_stats: Arc::new(Mutex::new(PerformanceStats {
				average_processing_time_ms: 0.0,
				connection_uptime: 0,
				error_count: 0,
				last_update: Hosted::Time::Now_Seconds::Fn(),
				peak_message_rate: 0,
				total_messages_received: 0,
				total_messages_sent: 0,
			})),

			runtime,
		}
	}
}

use bbtree::unsync::BBTreeMap;

use super::*;
