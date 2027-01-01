//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::SettingsSearch::Cancellation: AI settings-search cancellation state
//!
//! ## Contract
//!
//! - `SettingsSearchState::CancellationSettingsSearchState`: cancelled search
//!   ids plus one watch sender per search currently fanning out.
//! - `CancelledSettingsSearches::Static`: the process-wide `OnceLock` holding
//!   the state.
//! - `SettingsSearchStates::Fn() -> &'static
//!   Mutex<SettingsSearchState::CancellationSettingsSearchState>`: returns the
//!   process-wide state.
//! - `CancelSettingsSearch::Fn(&str)`: records a cancellation and wakes the
//!   in-flight fan-out.
//! - `IsSettingsSearchCancelled::Fn(&str) -> bool`: whether the search was
//!   cancelled.
//! - `SettingsSearchSignal::Fn(&str) -> watch::Receiver<bool>`: fresh cancel
//!   receiver for one search.
//! - `ForgetSettingsSearchCancellation::Fn(&str)`: drops the marker and signal
//!   once the fan-out finished.
//!
//! ## Limits
//!
//! - The state is process-wide and is not persisted.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Cancellation state struct.
#[path = "Cancellation/SettingsSearchState.rs"]
pub mod SettingsSearchState;

/// Process-wide cancellation state lock.
#[path = "Cancellation/CancelledSettingsSearches.rs"]
pub mod CancelledSettingsSearches;

/// Cancellation state accessor.
#[path = "Cancellation/SettingsSearchStates.rs"]
pub mod SettingsSearchStates;

/// Cancellation marker and wake.
#[path = "Cancellation/CancelSettingsSearch.rs"]
pub mod CancelSettingsSearch;

/// Cancellation predicate.
#[path = "Cancellation/IsSettingsSearchCancelled.rs"]
pub mod IsSettingsSearchCancelled;

/// Cancellation watch receiver.
#[path = "Cancellation/SettingsSearchSignal.rs"]
pub mod SettingsSearchSignal;

/// Cancellation marker cleanup.
#[path = "Cancellation/ForgetSettingsSearchCancellation.rs"]
pub mod ForgetSettingsSearchCancellation;
