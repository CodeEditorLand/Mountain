//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::ClearByOwnerAndResource: ClearByOwnerAndResource

impl Struct {
	/// Clears diagnostics for a specific owner and resource.
	pub fn ClearByOwnerAndResource(&self, owner:&str, resource:&str) {
		if self
			.DiagnosticsMap
			.update(owner, |_, Resources| Resources.remove(resource).is_some())
			== Some(true)
		{
			dev_log!(
				"extensions",
				"[DiagnosticsState] Diagnostics cleared for owner and resource"
			);
		}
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
