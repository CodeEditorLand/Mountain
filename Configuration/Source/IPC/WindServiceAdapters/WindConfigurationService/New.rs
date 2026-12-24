use super::*;

impl Struct {

	/// Creates a service over `provider`.
	pub fn new(provider:Arc<dyn Configuration::Provider::Trait>) -> Self {
		Self { provider }
	}
}
