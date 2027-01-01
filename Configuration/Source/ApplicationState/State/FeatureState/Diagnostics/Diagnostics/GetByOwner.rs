//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::GetByOwner: GetByOwner

#[cfg(not(feature = "ReactorDiagnostics"))]
impl DiagnosticsDiagnostics {

	/// Gets all diagnostics for a specific owner.
	pub fn GetByOwner(
		&self,

		owner:&str,
	) -> BBTreeMap<String, Vec<MarkerDataDTO>> {
		self.DiagnosticsMap
			.read(owner, |_, Resources| {
				Resources
					.iter()
					.map(|(Resource, Markers)| {
						(Resource.clone(), Markers.clone())
					})
					.collect()
			})
			.unwrap_or_default()
	}
}

#[cfg(feature = "ReactorDiagnostics")]
impl DiagnosticsDiagnostics {

	/// Gets all diagnostics for a specific owner.
	pub fn GetByOwner(
		&self,

		owner:&str,
	) -> BBTreeMap<String, Vec<MarkerDataDTO>> {
		self.DiagnosticsMap.Read(|Owners| {
			Owners
				.get(owner)
				.map(|Resources| {
					Resources
						.iter()
						.map(|(Resource, Markers)| {
							(Resource.clone(), (**Markers).clone())
						})
						.collect()
				})
				.unwrap_or_default()
		})
	}
}

use std::sync::Arc;

use bbtree::unsync::BBTreeMap;

use Common::Contract::Diagnostic::DTO::MarkerData::DTOMarkerData as MarkerDataDTO;

use crate::{
	ApplicationState::State::FeatureState::Diagnostics::Diagnostics::DiagnosticsDiagnostics,
	dev_log,
};
