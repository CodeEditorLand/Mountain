//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::ClearByOwner: ClearByOwner

#[cfg(not(feature = "ReactorDiagnostics"))]
impl DiagnosticsDiagnostics {

	/// Clears all diagnostics for a specific owner.
	pub fn ClearByOwner(&self, owner:&str) {
		self.DiagnosticsMap.remove(owner);

		let _ = self.Registrations.Release_Diagnostic(owner);

		dev_log!(
			"extensions",

			"[DiagnosticsState] Diagnostics cleared for owner: {}",

			owner
		);
	}
}

#[cfg(feature = "ReactorDiagnostics")]
impl DiagnosticsDiagnostics {

	/// Clears all diagnostics for a specific owner.
	///
	/// # Reactor mode
	///
	/// Under `ReactorDiagnostics` this is an `async fn`: it awaits the typed
	/// `ClearByOwner` command's reply after the new snapshot is published.
	pub async fn ClearByOwner(&self, owner:&str) {
		let _ = self.DiagnosticsMap.ClearByOwner(owner).await;

		let _ = self.Registrations.Release_Diagnostic(owner);

		dev_log!(
			"extensions",

			"[DiagnosticsState] Diagnostics cleared for owner: {}",

			owner
		);
	}
}

use std::sync::Arc;

use Common::Contract::Diagnostic::DTO::MarkerData::DTOMarkerData as MarkerDataDTO;

use crate::{
	ApplicationState::State::FeatureState::Diagnostics::Diagnostics::DiagnosticsDiagnostics,
	dev_log,
};
