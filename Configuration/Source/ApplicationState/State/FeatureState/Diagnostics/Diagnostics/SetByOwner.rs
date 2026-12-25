//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::SetByOwner: SetByOwner

impl Struct {
	/// Sets all diagnostics for a specific owner.
	pub fn SetByOwner(
		&self,

		owner:String,

		diagnostics:HashMap<String, Vec<MarkerDataDTO>>,
	) {
		let _ = self.DiagnosticsMap.insert(owner, diagnostics);

		dev_log!(
			"extensions",
			"[DiagnosticsState] Diagnostics updated for owner"
		);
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
