//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::RegisterDebugAdapterHandle: RegisterDebugAdapterHandle

impl Struct {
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

use std::{
	collections::HashMap,
	sync::{
		Arc,
		atomic::{AtomicU64, Ordering},
	},
};

use bbtree::BBTreeMap;
use parking_lot::Mutex;

use crate::{
	ApplicationState::State::FeatureState::Runtime::Debug::DebugState::Struct,
	dev_log,
};
