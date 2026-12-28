//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::GetAll: GetAll

#[cfg(not(feature = "ReactorDiagnostics"))]
impl Struct {

	/// Gets all diagnostics for all owners and resources.
	pub fn GetAll(
		&self,
	) -> HashMap<String, HashMap<String, Vec<MarkerDataDTO>>> {
		self.DiagnosticsMap
			.range_cloned::<String, _>(..)
			.map(|(Owner, Resources)| (Owner, Resources.into_iter().collect()))
			.collect()
	}
}

#[cfg(feature = "ReactorDiagnostics")]
impl Struct {

	/// Gets all diagnostics for all owners and resources.
	pub fn GetAll(
		&self,
	) -> HashMap<String, HashMap<String, Vec<MarkerDataDTO>>> {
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

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use crate::{
	ApplicationState::{
		State::FeatureState::Diagnostics::Diagnostics::Struct,
	},
	dev_log,
};

use Common::Contract::Diagnostic::DTO::MarkerData::Struct as MarkerDataDTO;
