//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::SetByOwnerAndResource: SetByOwnerAndResource

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use crate::ApplicationState::DTO::Marker::MarkerDataDTO::Struct as MarkerDataDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::Struct;

impl Struct {
	/// Sets diagnostics for a specific owner and resource.
	pub fn SetByOwnerAndResource(
		&self,

		owner:String,

		resource:String,

		markers:Vec<MarkerDataDTO>,
	) {
		let _ = self.DiagnosticsMap.update_or_insert(
			owner,
			HashMap::new(),
			|_, Resources, _| {
				Resources.insert(resource, markers);
			},
		);

		dev_log!(
			"extensions",
			"[DiagnosticsState] Diagnostics updated for owner and resource"
		);
	}
}
