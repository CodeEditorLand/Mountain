//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DefaultTrue: DefaultTrue

/// Serde default for `BreakpointEntry::enabled`.
pub(crate) fn Fn() -> bool { true }

use std::{
	collections::HashMap,
	sync::{
		Arc,
		atomic::{AtomicU64, Ordering},
	},
};

use bbtree::BBTreeMap;

use parking_lot::Mutex;

use crate::dev_log;
