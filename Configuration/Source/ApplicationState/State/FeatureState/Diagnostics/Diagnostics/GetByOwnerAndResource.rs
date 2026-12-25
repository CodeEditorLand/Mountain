//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::GetByOwnerAndResource: GetByOwnerAndResource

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

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use crate::{
	ApplicationState::{
		DTO::Marker::MarkerDataDTO::Struct as MarkerDataDTO,
		State::FeatureState::Diagnostics::Diagnostics::Struct,
	},
	dev_log,
};
