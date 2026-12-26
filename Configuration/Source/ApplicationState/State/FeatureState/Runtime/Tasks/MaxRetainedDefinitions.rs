//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::MaxRetainedDefinitions: MaxRetainedDefinitions

/// Maximum number of fetched/resolved task definitions retained.
pub(crate) const Const:usize = 256;

use std::sync::{
	Arc,
	atomic::{AtomicU64, Ordering as AtomicOrdering},
};

use bbtree::BBTreeMap;

use serde_json::Value;

use crate::dev_log;
