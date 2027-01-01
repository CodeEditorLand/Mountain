impl MessageTypeIPCCommandRow {

	/// True when this command is the `Cancel` variant.
	pub fn IsCancel(&self) -> bool { self.Kind.CorrelationID().is_some() }
}

use super::*;
