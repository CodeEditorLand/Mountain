//! # LibraryMountain::ApplicationState::State::FeatureState::State::ClearExternalURIOpeners: ClearExternalURIOpeners

impl FeatureStateStateRow {
	/// Removes every legacy external URI opener mirror row.
	///
	/// Called when a new Cocoon channel opens so a stale opener cannot survive
	/// a reconnect after the unified `URIOpeners` registry is emptied. Both
	/// storage modes expose the same `async fn` signature; the default mode
	/// scans and removes synchronously, while `ReactorMainThread` sends one
	/// typed `Clear` command to the owning actor.
	pub async fn ClearExternalURIOpeners(&self) {
		#[cfg(not(feature = "ReactorMainThread"))]
		{
			let mut Schemes: Vec<String> = Vec::new();

			let _ =
				self.ExternalURIOpeners.scan::<String, ()>(.., |Scheme, _| {
					Schemes.push(Scheme.to_string());

					std::ops::ControlFlow::Continue(())
				});

			for Scheme in Schemes {
				self.ExternalURIOpeners.remove(&Scheme);
			}
		}

		#[cfg(feature = "ReactorMainThread")]
		{
			let _ = self.ExternalURIOpeners.Clear().await;
		}
	}
}

use crate::ApplicationState::State::FeatureState::State::FeatureStateStateRow;
