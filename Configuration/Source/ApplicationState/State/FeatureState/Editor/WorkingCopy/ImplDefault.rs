//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::WorkingCopy::ImplDefault: ImplDefault

use std::collections::HashSet;
use std::sync::Arc;
use parking_lot::Mutex;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Editor::WorkingCopy::Struct;

impl Default for Struct {
	fn default() -> Self {
		dev_log!(
			"workingcopy",
			"[WorkingCopyState] Initializing default working-copy state..."
		);

		Self { DirtyURIs:Arc::new(Mutex::new(HashSet::new())) }
	}
}
