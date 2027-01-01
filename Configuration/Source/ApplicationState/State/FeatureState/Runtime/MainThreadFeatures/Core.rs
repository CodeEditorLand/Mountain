//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core: core MainThread registries
//!
//! ## Contract
//!
//! - Declares IDCounter, Registry, State and the reusable `Reactor` mechanism.
//! - All six MainThread families use `Registry::CoreRegistryRowType` /
//!   `IDCounter::CoreIDCounterRow`: the unchanged mutex/atomic implementation
//!   in the default build, and the reactor handles under `ReactorMainThread`.
//! - `SharedRegistry` / `SharedIDCounter`: explicit opt-in aliases for the
//!   unchanged mutex/atomic `Legacy` implementations. In the default build they
//!   alias `Registry::CoreRegistryRowType` / `IDCounter::CoreIDCounterRow`;
//!   under `ReactorMainThread` they always name `Legacy`, for callers that
//!   deliberately stay synchronous.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each registry.

pub mod IDCounter;

pub mod Registry;

pub mod Reactor;

pub mod State;

/// Explicit opt-in alias for the synchronous mutex registry.
#[cfg(not(feature = "ReactorMainThread"))]
pub type SharedRegistry = Registry::CoreRegistryRowType;

/// `ReactorMainThread` mode: `SharedRegistry` always names the mutex registry.
#[cfg(feature = "ReactorMainThread")]
pub type SharedRegistry = Registry::Legacy;

/// Explicit opt-in alias for the synchronous atomic counter.
#[cfg(not(feature = "ReactorMainThread"))]
pub type SharedIDCounter = IDCounter::CoreIDCounterRow;

/// `ReactorMainThread` mode: `SharedIDCounter` always names the atomic counter.
#[cfg(feature = "ReactorMainThread")]
pub type SharedIDCounter = IDCounter::Legacy;
