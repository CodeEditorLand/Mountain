//! # LibraryMountain::ApplicationState::State::ExtensionState::ProviderRegistration::Reactor::Snapshot: immutable provider snapshot
//!
//! ## Contract
//!
//! - `ReactorSnapshotTypeType`: ordered map from provider handle (`u64`) to a shared immutable
//!   `ProviderRegistrationDTO`.
//! - Keys stay in ascending handle order, matching the default `BBTreeMap`
//!   iteration order used by `GetProviders` and provider scans.
//! - Values are `Arc`-shared so a new snapshot shares every unchanged provider
//!   with previous snapshots.

/// Immutable provider registration snapshot keyed by handle.
pub type ReactorSnapshotTypeType =
	BBTreeMap<u64, std::sync::Arc<ProviderRegistrationDTO>>;

use crate::ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO;

use bbtree::unsync::BBTreeMap;
