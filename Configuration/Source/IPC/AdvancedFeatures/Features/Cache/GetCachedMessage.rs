//! # LibraryMountain::IPC::AdvancedFeatures::Features::Cache::GetCachedMessage: return a clone of the payload cached under `message_id` and count a hit or a miss; `ttl` is not checked here

impl AdvancedFeaturesFeatures {
	/// Return a clone of the payload cached under `message_id` and count a hit
	/// or a miss; `ttl` is not checked here.
	pub async fn GetCachedMessage(
		&self,

		message_id: &str,
	) -> Option<serde_json::Value> {
		let mut cache = M!(Locked(self.message_cache));

		let result = cache
			.cached_messages
			.get(message_id)
			.map(|cached_message| cached_message.data.clone());

		if result.is_some() {
			cache.cache_hits += 1;
		} else {
			cache.cache_misses += 1;
		}

		result
	}
}

use super::*;
