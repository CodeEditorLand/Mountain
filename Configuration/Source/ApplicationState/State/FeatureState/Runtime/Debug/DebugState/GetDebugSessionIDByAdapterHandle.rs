//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::GetDebugSessionIDByAdapterHandle: GetDebugSessionIDByAdapterHandle

#[cfg(not(feature = "ReactorDebug"))]
impl Struct {

	/// Resolves the session id that owns an ext-host debug adapter handle.
	pub fn GetDebugSessionIDByAdapterHandle(
		&self,

		Handle:u32,
	) -> Option<String> {
		let mut Found = None;

		let _ = self.DebugAdapterHandles.scan::<String, ()>(
			..,

			|SessionID, StoredHandle| {
				if *StoredHandle == Handle {
					Found = Some(SessionID.clone());
				}

				std::ops::ControlFlow::Continue(())
			},
		);

		Found
	}
}

#[cfg(feature = "ReactorDebug")]
impl Struct {

	/// Resolves the session id that owns an ext-host debug adapter handle.
	pub fn GetDebugSessionIDByAdapterHandle(
		&self,

		Handle:u32,
	) -> Option<String> {
		self.Sessions.Read(|Snapshot| {
			let mut Found = None;

			for (SessionID, StoredHandle) in &Snapshot.DebugAdapterHandles {
				if *StoredHandle == Handle {
					Found = Some(SessionID.clone());
				}
			}

			Found
		})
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
