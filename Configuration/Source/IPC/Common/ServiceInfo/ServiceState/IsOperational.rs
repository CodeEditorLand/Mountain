impl Enum {

	/// Whether the state still accepts work (`Running`, `Degraded`,
	/// `Starting`).
	pub fn IsOperational(&self) -> bool {
		matches!(self, Enum::Running | Enum::Degraded | Enum::Starting)
	}
}

use super::*;
