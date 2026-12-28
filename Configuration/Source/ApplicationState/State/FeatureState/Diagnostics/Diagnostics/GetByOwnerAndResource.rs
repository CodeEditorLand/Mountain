//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::GetByOwnerAndResource: GetByOwnerAndResource

#[cfg(not(feature = "ReactorDiagnostics"))]
impl Struct {

	/// Gets all diagnostics for a specific owner and resource.
	pub fn GetByOwnerAndResource(
		&self,

		owner:&str,

		resource:&str,
	) -> Vec<MarkerDataDTO> {
		M!(self.DiagnosticsMap.read(owner, |_, Resources| Resources.get(resource).cloned()).flatten() |> Default)
	}
}

#[cfg(feature = "ReactorDiagnostics")]
impl Struct {

	/// Gets all diagnostics for a specific owner and resource.
	pub fn GetByOwnerAndResource(
		&self,

		owner:&str,

		resource:&str,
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

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use crate::{
	ApplicationState::{
		State::FeatureState::Diagnostics::Diagnostics::Struct,
	},
	dev_log,
};

use Common::Contract::Diagnostic::DTO::MarkerData::Struct as MarkerDataDTO;
