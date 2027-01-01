//! # LibraryMountain::ApplicationState::State::FeatureState::State::RemoveExternalURIOpenersByOpenerID: RemoveExternalURIOpenersByOpenerID

impl FeatureStateStateRow {
	/// Removes every legacy opener mirror row registered by `OpenerID`.
	///
	/// Both storage modes expose the same `async fn` signature so callers need
	/// no `cfg`: the default mode scans the shared map for matching rows and
	/// removes them synchronously, while `ReactorMainThread` sends one typed
	/// `RemoveByOpenerID` command to the owning actor so the prune is atomic
	/// with respect to concurrent registrations.
	pub async fn RemoveExternalURIOpenersByOpenerID(&self, OpenerID: &str) {
		#[cfg(not(feature = "ReactorMainThread"))]
		{
			use crate::ApplicationState::State::FeatureState::State::ExternalURIOpenerRegistration::StateExternalURIOpenerRegistration as ExternalURIOpenerRegistration;

			let mut StaleSchemes: Vec<String> = Vec::new();

			let _ = self.ExternalURIOpeners.scan::<String, ()>(
				..,
				|Scheme, Registration: &ExternalURIOpenerRegistration| {
					if Registration.OpenerID == OpenerID {
						StaleSchemes.push(Scheme.to_string());
					}

					std::ops::ControlFlow::Continue(())
				},
			);

			for Scheme in StaleSchemes {
				self.ExternalURIOpeners.remove(&Scheme);
			}
		}

		#[cfg(feature = "ReactorMainThread")]
		{
			let _ = self
				.ExternalURIOpeners
				.RemoveByOpenerID(OpenerID.to_string())
				.await;
		}
	}
}

use crate::ApplicationState::State::FeatureState::State::FeatureStateStateRow;
