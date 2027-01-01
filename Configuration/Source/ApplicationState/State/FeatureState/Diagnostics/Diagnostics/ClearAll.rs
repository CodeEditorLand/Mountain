//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::ClearAll: ClearAll

#[cfg(not(feature = "ReactorDiagnostics"))]
impl DiagnosticsDiagnostics {

	/// Clears all diagnostics.
	pub fn ClearAll(&self) {
		let mut Owners = Vec::new();

		let _ = self.DiagnosticsMap.scan::<String, ()>(.., |Owner, _| {
			Owners.push(Owner.clone());

			std::ops::ControlFlow::Continue(())
		});

		for Owner in Owners {
			self.DiagnosticsMap.remove(&Owner);
		}

		let _ = self.Registrations.Release_Family(
			Common::Generated::ProviderRegistration::Family::Diagnostics,
		);

		dev_log!("extensions", "[DiagnosticsState] All diagnostics cleared");
	}
}

#[cfg(feature = "ReactorDiagnostics")]
impl DiagnosticsDiagnostics {

	/// Clears all diagnostics.
	///
	/// # Reactor mode
	///
	/// Under `ReactorDiagnostics` this is an `async fn`: it awaits the typed
	/// `ClearAll` command's reply after the empty snapshot is published.
	pub async fn ClearAll(&self) {
		self.DiagnosticsMap.ClearAll().await;

		let _ = self.Registrations.Release_Family(
			Common::Generated::ProviderRegistration::Family::Diagnostics,
		);

		dev_log!("extensions", "[DiagnosticsState] All diagnostics cleared");
	}
}

use std::sync::Arc;

use Common::Contract::Diagnostic::DTO::MarkerData::DTOMarkerData as MarkerDataDTO;

use crate::{
	ApplicationState::State::FeatureState::Diagnostics::Diagnostics::DiagnosticsDiagnostics,
	dev_log,
};
