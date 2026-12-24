//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry: Registry

/// In-memory key/value registry for one MainThread feature family.
#[derive(Default)]
pub struct Struct {
	/// Entries keyed by a string identifier; values are opaque JSON.
	Entries:Mutex<BTreeMap<String, Value>>,
}

pub mod New;
pub mod Insert;
pub mod Get;
pub mod Remove;
pub mod Contains;
pub mod Keys;
pub mod Values;
pub mod Len;
pub mod IsEmpty;
pub mod Update;
pub mod UpdateEntry;
pub mod Merge;
pub mod Append;
pub mod AppendField;
pub mod SetField;
pub mod Increment;
pub mod Clear;

use std::collections::BTreeMap;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering as AtomicOrdering;
use parking_lot::Mutex;
use serde_json::Value;
use serde_json::json;
