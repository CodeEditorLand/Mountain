//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::IdCounter: IdCounter

/// Relaxed monotonic counter for minting identifiers.
#[derive(Default)]
pub struct Struct {
	/// Current counter value.
	Value:AtomicU64,
}

pub mod New;
pub mod Next;
pub mod Peek;

use std::collections::BTreeMap;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering as AtomicOrdering;
use parking_lot::Mutex;
use serde_json::Value;
use serde_json::json;
