//! # LibraryMountain::ApplicationState::State::FeatureState::State::ExternalURIOpenersReactor::Snapshot: immutable opener mirror snapshot
//!
//! ## Contract
//!
//! - Holds the legacy external URI opener registrations keyed by URI scheme in
//!   ascending scheme order, matching `BBTreeMap` iteration order.
//! - Cloning the snapshot clones the ordered map of `Clone`-able registration
//!   entries; a published snapshot is never mutated afterwards.

/// Immutable legacy external URI opener mirror snapshot.
#[derive(Clone)]
pub struct Snapshot {

	/// Legacy opener registrations keyed by URI scheme.
	pub ExternalURIOpeners:BBTreeMap<String, ExternalURIOpenerRegistration>,
}


use crate::ApplicationState::State::FeatureState::State::ExternalURIOpenerRegistration::StateExternalURIOpenerRegistration as ExternalURIOpenerRegistration;

use bbtree::unsync::BBTreeMap;
