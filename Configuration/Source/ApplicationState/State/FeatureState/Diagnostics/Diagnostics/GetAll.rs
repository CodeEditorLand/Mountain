//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::GetAll: GetAll

#[cfg(not(feature = "ReactorDiagnostics"))]
impl DiagnosticsDiagnostics {

	/// Gets all diagnostics for all owners and resources.
	pub fn GetAll(
		&self,
	) -> BBTreeMap<String, BBTreeMap<String, Vec<MarkerDataDTO>>> {
		self.DiagnosticsMap
			.range_cloned::<String, _>(..)
			.map(|(Owner, Resources)| (Owner, Resources.into_iter().collect()))
			.collect()
	}
}

#[cfg(feature = "ReactorDiagnostics")]
impl DiagnosticsDiagnostics {

	/// Gets all diagnostics for all owners and resources.
	pub fn GetAll(
		&self,
	) -> BBTreeMap<String, BBTreeMap<String, Vec<MarkerDataDTO>>> {
		self.DiagnosticsMap.Read(|Owners| {
			Owners
				.iter()
				.map(|(Owner, Resources)| {
					(
						Owner.clone(),

						Resources
							.iter()
							.map(|(Resource, Markers)| {
								(Resource.clone(), (**Markers).clone())
							})
							.collect(),
					)
				})
				.collect()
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
