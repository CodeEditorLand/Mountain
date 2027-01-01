//! # LibraryMountain::ApplicationState::State::FeatureState::State::InsertExternalURIOpener: InsertExternalURIOpener

impl FeatureStateStateRow {
	/// Mirrors one external URI opener registration into the legacy
	/// scheme-keyed `ExternalURIOpeners` index (last registration per scheme
	/// wins).
	///
	/// Both storage modes expose the same `async fn` signature so callers need
	/// no `cfg`: the default mode inserts into the shared map synchronously,
	/// while `ReactorMainThread` sends a typed `Insert` command to the owning
	/// actor and awaits the published snapshot.
	pub async fn InsertExternalURIOpener(
		&self,

		Scheme: String,

		Registration:ExternalURIOpenerRegistration::StateExternalURIOpenerRegistration,
	) {
		#[cfg(not(feature = "ReactorMainThread"))]
		{
			let _ = self.ExternalURIOpeners.insert(Scheme, Registration);
		}

		#[cfg(feature = "ReactorMainThread")]
		{
			self.ExternalURIOpeners.Insert(Scheme, Registration).await;
		}
	}
}

use crate::ApplicationState::State::FeatureState::State::{
	ExternalURIOpenerRegistration,
	FeatureStateStateRow,
};
