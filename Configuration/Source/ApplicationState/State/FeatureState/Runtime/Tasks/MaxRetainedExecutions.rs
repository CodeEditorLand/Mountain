//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::MaxRetainedExecutions: MaxRetainedExecutions

/// Maximum number of ended executions retained for `Get` after `Finish`.
pub(crate) const Const:usize = 256;

use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering as AtomicOrdering;
use bbtree::BBTreeMap;
use serde_json::Value;
use crate::dev_log;
