//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::GetByOwner: GetByOwner

impl Struct {
	/// Gets all diagnostics for a specific owner.
	pub fn GetByOwner(
		&self,

		owner:&str,
	) -> HashMap<String, Vec<MarkerDataDTO>> {
		M!(self
			.DiagnosticsMap
			.read(owner, |_, Resources| Resources.clone())
			|> Default)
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
