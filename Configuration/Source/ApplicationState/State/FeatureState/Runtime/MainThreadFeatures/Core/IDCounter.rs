//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::IDCounter: IDCounter

/// Relaxed monotonic counter for minting identifiers.
#[derive(Default)]
pub struct Struct {
	/// Current counter value.
	Value:AtomicU64,
}

pub mod New;

pub mod Next;

pub mod Peek;

use std::{
	collections::BTreeMap,
	sync::atomic::{AtomicU64, Ordering as AtomicOrdering},
};

use parking_lot::Mutex;
use serde_json::{Value, json};
