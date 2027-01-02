//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::IDCounter: IDCounter
//!
//! ## Contract
//!
//! - With `ReactorMainThread`: `CoreIDCounterRow` is the counter handle
//!   `Core::Reactor::IDCounterHandle::Handle`. `Peek` reads the latest snapshot
//!   synchronously; `Next` is the typed async command returning the value held
//!   before the increment. Construction stays safe outside a Tokio runtime.
//! - With `ReactorMainThread`: `Legacy` is the unchanged relaxed `AtomicU64`
//!   counter. All six MainThread families use the counter handle under
//!   `ReactorMainThread`; `Legacy` remains available through
//!   `Core::SharedIDCounter` as an explicit opt-in alias for callers that
//!   deliberately stay synchronous.
//! - Without `ReactorMainThread`: `CoreIDCounterRow` is `Legacy`, the original
//!   relaxed atomic counter.

#[cfg(not(feature = "ReactorMainThread"))]
pub type CoreIDCounterRow = Legacy;

/// `ReactorMainThread` mode: `Core::IDCounter::CoreIDCounterRow` is the counter
/// handle.
#[cfg(feature = "ReactorMainThread")]
pub type CoreIDCounterRow =
	crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Reactor::IDCounterHandle::Handle;

/// Relaxed monotonic counter for minting identifiers.
///
/// This is the default implementation (`AtomicU64`); under
/// `ReactorMainThread` it remains available as `Core::SharedIDCounter` for
/// callers that deliberately stay synchronous.
#[derive(Default)]
pub struct Legacy {
	/// Current counter value.
	Value: AtomicU64,
}

pub mod New;

pub mod Next;

pub mod Peek;

use std::sync::atomic::{AtomicU64, Ordering as AtomicOrdering};

use parking_lot::Mutex;
use serde_json::{Value, json};
