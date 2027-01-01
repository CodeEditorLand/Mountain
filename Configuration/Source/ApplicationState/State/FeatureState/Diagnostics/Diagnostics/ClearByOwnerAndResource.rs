//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::ClearByOwnerAndResource: ClearByOwnerAndResource

#[cfg(not(feature = "ReactorDiagnostics"))]
impl DiagnosticsDiagnostics {

	/// Clears diagnostics for a specific owner and resource.
	pub fn ClearByOwnerAndResource(&self, owner:&str, resource:&str) {
		if self
			.DiagnosticsMap
			.update(owner, |_, Resources| Resources.remove(resource).is_some())

			== Some(true)

		{
			dev_log!(
				"extensions",

				"[DiagnosticsState] Diagnostics cleared for owner and resource"
			);
		}
	}
}

#[cfg(feature = "ReactorDiagnostics")]
impl DiagnosticsDiagnostics {

	/// Clears diagnostics for a specific owner and resource.
	///
	/// # Reactor mode
	///
	/// Under `ReactorDiagnostics` this is an `async fn`: it awaits the typed
	/// `ClearByOwnerAndResource` command's reply after the new snapshot is
	/// published.
	pub async fn ClearByOwnerAndResource(&self, owner:&str, resource:&str) {
		if self.DiagnosticsMap.ClearByOwnerAndResource(owner, resource).await {
			dev_log!(
				"extensions",

				"[DiagnosticsState] Diagnostics cleared for owner and resource"
			);
		}
	}
}

use std::sync::Arc;

use Common::Contract::Diagnostic::DTO::MarkerData::DTOMarkerData as MarkerDataDTO;

use crate::{
	ApplicationState::State::FeatureState::Diagnostics::Diagnostics::DiagnosticsDiagnostics,
	dev_log,
};
