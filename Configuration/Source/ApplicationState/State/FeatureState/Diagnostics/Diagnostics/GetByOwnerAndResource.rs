//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::GetByOwnerAndResource: GetByOwnerAndResource

#[cfg(not(feature = "ReactorDiagnostics"))]
impl DiagnosticsDiagnostics {
	/// Gets all diagnostics for a specific owner and resource.
	pub fn GetByOwnerAndResource(
		&self,

		owner: &str,

		resource: &str,
	) -> Vec<MarkerDataDTO> {
		M!(self.DiagnosticsMap.read(owner, |_, Resources| Resources.get(resource).cloned()).flatten() |> Default)
	}
}

#[cfg(feature = "ReactorDiagnostics")]
impl DiagnosticsDiagnostics {
	/// Gets all diagnostics for a specific owner and resource.
	pub fn GetByOwnerAndResource(
		&self,

		owner: &str,

		resource: &str,
	) -> Vec<MarkerDataDTO> {
		self.DiagnosticsMap.Read(|Owners| {
			Owners
				.get(owner)
				.and_then(|Resources| Resources.get(resource))
				.map(|Markers| (**Markers).clone())
				.unwrap_or_default()
		})
	}
}

use std::sync::Arc;

use Common::Contract::Diagnostic::DTO::MarkerData::DTOMarkerData as MarkerDataDTO;

use crate::{
	ApplicationState::State::FeatureState::Diagnostics::Diagnostics::DiagnosticsDiagnostics,
	dev_log,
};
