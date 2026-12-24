//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DefaultTrue: DefaultTrue

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::dev_log;

/// Serde default for `BreakpointEntry::enabled`.
pub(crate) fn Fn() -> bool { true }
