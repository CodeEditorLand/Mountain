impl Struct {

	/// Creates a file service over `reader` and `writer`.
	pub fn new(
		reader:Arc<dyn Reader::Trait>,

		writer:Arc<dyn Writer::Trait>,
	) -> Self {
		Self { reader, writer }
	}
}

use super::*;
