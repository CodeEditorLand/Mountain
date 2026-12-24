use super::*;

impl Struct {

	/// Creates a storage service over `provider`.
	pub fn new(provider:Arc<dyn Storage::Provider::Trait>) -> Self {
		Self { provider }
	}
}
