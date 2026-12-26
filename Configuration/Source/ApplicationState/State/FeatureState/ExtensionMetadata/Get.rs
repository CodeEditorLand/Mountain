//! # LibraryMountain::ApplicationState::State::FeatureState::ExtensionMetadata::Get: Get

/// Returns the stored metadata object for `ID`, if any.
///
/// Default mode only: synchronous lookup under the process-global mutex.
#[cfg(not(feature = "ReactorExtensionMetadata"))]
pub fn Fn(ID:&str) -> Option<Value> {

	Store().lock().read(ID, |_, Stored| Stored.clone())
}

/// Returns the stored metadata object for `ID`, if any.
///
/// # Reactor mode
///
/// Under `ReactorExtensionMetadata` this stays synchronous: it borrows the
/// latest immutable snapshot from the process-global handle without a mutex or
/// an actor round-trip.
#[cfg(feature = "ReactorExtensionMetadata")]
pub fn Fn(ID:&str) -> Option<Value> { Store().Get(ID) }

use std::sync::OnceLock;

use bbtree::BBTreeMap;

use parking_lot::Mutex;

use serde_json::{Map, Value, json};

use crate::ApplicationState::State::FeatureState::ExtensionMetadata::Store::Fn as Store;
