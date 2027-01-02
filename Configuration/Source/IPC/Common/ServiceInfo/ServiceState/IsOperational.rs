//! # LibraryMountain::IPC::Common::ServiceInfo::ServiceState::IsOperational: whether the state still accepts work (`Running`, `Degraded`, `Starting`)

impl ServiceInfoServiceStateEnum {
	/// Whether the state still accepts work (`Running`, `Degraded`,
	/// `Starting`).
	pub fn IsOperational(&self) -> bool {
		matches!(
			self,
			ServiceInfoServiceStateEnum::Running
				| ServiceInfoServiceStateEnum::Degraded
				| ServiceInfoServiceStateEnum::Starting
		)
	}
}

use super::*;
