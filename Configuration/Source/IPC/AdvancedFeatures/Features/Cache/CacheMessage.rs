//! # LibraryMountain::IPC::AdvancedFeatures::Features::Cache::CacheMessage: insert or replace the cache entry under `message_id`, stamp it with now and refresh `cache_size`

impl AdvancedFeaturesFeatures {
	/// Insert or replace the cache entry under `message_id`, stamp it with now
	/// and refresh `cache_size`.
	///
	/// # Errors
	///
	/// Returns `Err("Failed to access message cache")` when the cache mutex is
	/// poisoned.
	pub async fn CacheMessage(
		&self,

		message_id: String,

		data: serde_json::Value,

		ttl: u64,
	) -> Result<(), String> {
		let mut cache = M!(self.message_cache.lock()
			|> Context("Failed to access message cache"))?;

		cache.cached_messages.insert(
			message_id.clone(),
			CachedMessage {
				data,
				timestamp: Hosted::Time::Now_Seconds::Fn(),
				ttl,
			},
		);

		cache.cache_size = cache.cached_messages.len();

		dev_log!("lifecycle", "Message cached: {}, TTL: {}s", message_id, ttl);

		Ok(())
	}
}

use super::*;
