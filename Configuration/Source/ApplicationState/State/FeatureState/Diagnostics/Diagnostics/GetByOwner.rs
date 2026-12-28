//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::GetByOwner: GetByOwner

#[cfg(not(feature = "ReactorDiagnostics"))]
impl Struct {

	/// Gets all diagnostics for a specific owner.
	pub fn GetByOwner(
		&self,

		owner:&str,
	) -> HashMap<String, Vec<MarkerDataDTO>> {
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
impl Struct {

	/// Gets all diagnostics for a specific owner.
	pub fn GetByOwner(
		&self,

		owner:&str,
	) -> HashMap<String, Vec<MarkerDataDTO>> {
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

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use crate::{
	ApplicationState::{
		State::FeatureState::Diagnostics::Diagnostics::Struct,
	},
	dev_log,
};

use Common::Contract::Diagnostic::DTO::MarkerData::Struct as MarkerDataDTO;
