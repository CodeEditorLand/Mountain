impl Struct {

	/// Stored client context, once the first frame arrived.
	pub fn Context(&self) -> Option<&VQL::Model::Value::Enum> {
		self.Context.as_ref()
	}
}

use super::*;
