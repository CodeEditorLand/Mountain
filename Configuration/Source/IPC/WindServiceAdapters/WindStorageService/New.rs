impl WindServiceAdaptersWindStorageService {
	/// Creates a storage service over `provider`.
	pub fn new(
		provider: Arc<dyn Storage::Provider::StorageProviderTrait>,
	) -> Self {
		Self { provider }
	}
}

use super::*;
