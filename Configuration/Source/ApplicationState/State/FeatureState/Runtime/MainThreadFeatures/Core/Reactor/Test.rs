//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Reactor::Test: unit tests
//!
//! Default-build tests exercise the unchanged mutex registry and atomic
//! counter; `ReactorMainThread` tests exercise the typed reactors, snapshots,
//! counters, clone sharing and the detached write bridge.

#[cfg(feature = "ReactorMainThread")]
mod CloneSharing;

#[cfg(feature = "ReactorMainThread")]
mod ConcurrentUpdatesSurvive;

#[cfg(feature = "ReactorMainThread")]
mod Counters;

#[cfg(feature = "ReactorMainThread")]
mod CrudParity;

#[cfg(feature = "ReactorMainThread")]
mod DefaultOutsideRuntime;

#[cfg(feature = "ReactorMainThread")]
mod DetachedWrites;

#[cfg(feature = "ReactorMainThread")]
mod SnapshotReadsReflectWrites;

#[cfg(feature = "ReactorMainThread")]
mod TakeOperation;

#[cfg(not(feature = "ReactorMainThread"))]
mod DefaultModeCrudParity;
