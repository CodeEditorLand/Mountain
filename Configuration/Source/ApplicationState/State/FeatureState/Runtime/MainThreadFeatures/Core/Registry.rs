//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry: Registry
//!
//! ## Reactor mode (`ReactorMainThread`)
//!
//! - `CoreRegistryRowType` is the reactor handle
//!   `Core::Reactor::Handle::Handle`: sync readers (`Get`, `Contains`, `Keys`,
//!   `Values`, `Len`, `IsEmpty`) borrow the latest immutable snapshot; the
//!   original-named writers (`Insert`, `Remove`, `Take`, `Update`,
//!   `UpdateEntry`, `Merge`, `Append`, `AppendField`, `SetField`, `Increment`,
//!   `Clear`) are `async fn` typed commands awaited through the owning actor.
//!   `*Detached` variants are the synchronous fire-and-forget bridge for sync
//!   boundaries.
//! - `Legacy` is the unchanged mutex-backed registry. All six MainThread
//!   families use the reactor handle under `ReactorMainThread`; `Legacy`
//!   remains available through `Core::SharedRegistry` as an explicit opt-in
//!   alias for callers that deliberately stay synchronous.
//!
//! ## Default mode (`not(feature = "ReactorMainThread")`)
//!
//! - `CoreRegistryRowType` is `Legacy`, the original
//!   `parking_lot::Mutex<BBTreeMap<String, Value>>` registry, with every method
//!   below unchanged.

#[cfg(not(feature = "ReactorMainThread"))]
pub type CoreRegistryRowType = Legacy;

/// `ReactorMainThread` mode: `Core::Registry::CoreRegistryRowType` is the
/// reactor handle.
#[cfg(feature = "ReactorMainThread")]
pub type CoreRegistryRowType =
	crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Reactor::Handle::Handle;

/// In-memory key/value registry for one MainThread feature family.
///
/// This is the default implementation (mutex + `BBTreeMap`); under
/// `ReactorMainThread` it remains available as `Core::SharedRegistry` for
/// callers that deliberately stay synchronous.
#[derive(Default)]
pub struct Legacy {
	/// Entries keyed by a string identifier; values are opaque JSON.
	Entries: Mutex<BBTreeMap<String, Value>>,
}

pub mod New;

pub mod Insert;

pub mod Get;

pub mod Remove;

pub mod Take;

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

use std::sync::atomic::{AtomicU64, Ordering as AtomicOrdering};

use parking_lot::Mutex;
use serde_json::{Value, json};
use bbtree::unsync::BBTreeMap;
