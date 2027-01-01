//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::RegisterDebugAdapterHandle: RegisterDebugAdapterHandle

#[cfg(not(feature = "ReactorDebug"))]
impl DebugDebugStateRow {

	/// Records the ext-host debug adapter handle allocated for `SessionID`.
	pub fn RegisterDebugAdapterHandle(
		&self,

		SessionID:&str,

		Handle:u32,
	) -> Result<(), String> {
		let _ = self.DebugAdapterHandles.insert(SessionID.to_string(), Handle);

		Ok(())
	}
}

#[cfg(feature = "ReactorDebug")]
impl DebugDebugStateRow {

	/// Records the ext-host debug adapter handle allocated for `SessionID`.
	pub async fn RegisterDebugAdapterHandle(
		&self,

		SessionID:&str,

		Handle:u32,
	) -> Result<(), String> {
		self.Sessions.RegisterAdapterHandle(SessionID, Handle).await;

		Ok(())
	}
}

use std::sync::{
		Arc,
		atomic::{AtomicU64, Ordering},
	};

use parking_lot::Mutex;

use crate::{
	ApplicationState::State::FeatureState::Runtime::Debug::DebugState::DebugDebugStateRow,
	dev_log,
};
