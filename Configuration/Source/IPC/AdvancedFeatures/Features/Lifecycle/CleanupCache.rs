//! # LibraryMountain::IPC::AdvancedFeatures::Features::Lifecycle::CleanupCache: every 60 seconds, starting after the first interval, drop entries whose `timestamp + ttl` has passed and refresh `cache_size`

impl AdvancedFeaturesFeatures {
	/// Every 60 seconds, starting after the first interval, drop entries whose
	/// `timestamp + ttl` has passed and refresh `cache_size`.
	pub(in crate::IPC::AdvancedFeatures::Model::Features) async fn CleanupCache(
		&self,
	) {
		let mut interval = tokio::time::interval(Duration::from_secs(60));

		// Consume the immediate first tick so the first pass runs after one
		// full interval.
		interval.tick().await;

		loop {
			interval.tick().await;

			let current_time = Hosted::Time::Now_Seconds::Fn();

			let mut cache = M!(Locked(self.message_cache));

			cache.cached_messages = std::mem::take(&mut cache.cached_messages)
				.into_iter()
				.filter(|(_, cached_message)| {
					current_time < cached_message.timestamp + cached_message.ttl
				})
				.collect();

			cache.cache_size = cache.cached_messages.len();

			dev_log!(
				"lifecycle",
				"Cache cleaned, {} entries remaining",
				cache.cache_size
			);
		}
	}
}

use super::*;
