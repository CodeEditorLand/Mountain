//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::SetByOwner: SetByOwner

#[cfg(not(feature = "ReactorDiagnostics"))]
impl DiagnosticsDiagnostics {

	/// Sets all diagnostics for a specific owner.
	pub fn SetByOwner(
		&self,

		owner:String,

		diagnostics:BBTreeMap<String, Vec<MarkerDataDTO>>,
	) {
		let _ = self.Registrations.Replace_Diagnostic(&owner, &owner);

		let _ = self
			.DiagnosticsMap
			.insert(owner, diagnostics.into_iter().collect());

		dev_log!(
			"extensions",

			"[DiagnosticsState] Diagnostics updated for owner"
		);
	}
}

#[cfg(feature = "ReactorDiagnostics")]
impl DiagnosticsDiagnostics {

	/// Sets all diagnostics for a specific owner.
	///
	/// # Reactor mode
	///
	/// Under `ReactorDiagnostics` this is an `async fn`: it awaits the typed
	/// `SetByOwner` command's reply after the new snapshot is published.
	pub async fn SetByOwner(
		&self,

		owner:String,

		diagnostics:BBTreeMap<String, Vec<MarkerDataDTO>>,
	) {
		let _ = self.Registrations.Replace_Diagnostic(&owner, &owner);

		self.DiagnosticsMap.SetByOwner(owner, diagnostics).await;

		dev_log!(
			"extensions",

			"[DiagnosticsState] Diagnostics updated for owner"
		);
	}
}

use std::sync::Arc;

use bbtree::unsync::BBTreeMap;

use Common::Contract::Diagnostic::DTO::MarkerData::DTOMarkerData as MarkerDataDTO;

use crate::{
	ApplicationState::State::FeatureState::Diagnostics::Diagnostics::DiagnosticsDiagnostics,
	dev_log,
};
