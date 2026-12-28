impl Struct {

	/// Every 60 seconds, drop entries whose `timestamp + ttl` has passed and
	/// refresh `cache_size`.
	pub(in crate::IPC::AdvancedFeatures::Model::Features) async fn CleanupCache(
		&self,
	) {
		let mut interval = interval(Duration::from_secs(60));

		loop {
			interval.tick().await;

			let current_time = M!(Since(SystemTime::now()));

			let mut cache = M!(Locked(self.message_cache));

			cache.cached_messages.retain(|_, cached_message| {
				current_time < cached_message.timestamp + cached_message.ttl
			});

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
