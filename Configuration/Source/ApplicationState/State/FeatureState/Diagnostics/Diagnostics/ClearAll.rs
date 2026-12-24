//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::ClearAll: ClearAll

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use crate::ApplicationState::DTO::Marker::MarkerDataDTO::Struct as MarkerDataDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::Struct;

impl Struct {
	/// Clears all diagnostics.
	pub fn ClearAll(&self) {
		let mut Owners = Vec::new();

		let _ = self.DiagnosticsMap.scan::<String, ()>(.., |Owner, _| {
			Owners.push(Owner.clone());

			std::ops::ControlFlow::Continue(())
		});

		for Owner in Owners {
			self.DiagnosticsMap.remove(&Owner);
		}

		dev_log!("extensions", "[DiagnosticsState] All diagnostics cleared");
	}
}
