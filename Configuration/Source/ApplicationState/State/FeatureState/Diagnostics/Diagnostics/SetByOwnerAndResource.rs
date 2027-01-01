//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::SetByOwnerAndResource: SetByOwnerAndResource

#[cfg(not(feature = "ReactorDiagnostics"))]
impl DiagnosticsDiagnostics {

	/// Sets diagnostics for a specific owner and resource.
	pub fn SetByOwnerAndResource(
		&self,

		owner:String,

		resource:String,

		markers:Vec<MarkerDataDTO>,
	) {
		let _ = self.DiagnosticsMap.update_or_insert(
			owner,

			bbtree::unsync::BBTreeMap::new(),

			|_, Resources, _| {
				Resources.insert(resource, markers);
			},
		);

		dev_log!(
			"extensions",

			"[DiagnosticsState] Diagnostics updated for owner and resource"
		);
	}
}

#[cfg(feature = "ReactorDiagnostics")]
impl DiagnosticsDiagnostics {

	/// Sets diagnostics for a specific owner and resource.
	///
	/// # Reactor mode
	///
	/// Under `ReactorDiagnostics` this is an `async fn`: it awaits the typed
	/// `SetByOwnerAndResource` command's reply after the new snapshot is
	/// published.
	pub async fn SetByOwnerAndResource(
		&self,

		owner:String,

		resource:String,

		markers:Vec<MarkerDataDTO>,
	) {
		self.DiagnosticsMap
			.SetByOwnerAndResource(owner, resource, markers)
			.await;

		dev_log!(
			"extensions",

			"[DiagnosticsState] Diagnostics updated for owner and resource"
		);
	}
}

use std::sync::Arc;

use Common::Contract::Diagnostic::DTO::MarkerData::DTOMarkerData as MarkerDataDTO;

use crate::{
	ApplicationState::State::FeatureState::Diagnostics::Diagnostics::DiagnosticsDiagnostics,
	dev_log,
};
