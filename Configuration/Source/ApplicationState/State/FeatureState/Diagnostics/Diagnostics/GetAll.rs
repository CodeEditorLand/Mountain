//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::GetAll: GetAll

impl Struct {
	/// Gets all diagnostics for all owners and resources.
	pub fn GetAll(
		&self,
	) -> HashMap<String, HashMap<String, Vec<MarkerDataDTO>>> {
		self.DiagnosticsMap.range_cloned::<String, _>(..).collect()
	}
}

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use crate::ApplicationState::DTO::Marker::MarkerDataDTO::Struct as MarkerDataDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::Struct;
