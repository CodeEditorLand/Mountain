//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::ImplDefault: ImplDefault

impl Default for Struct {
	fn default() -> Self {
		dev_log!(
			"extensions",
			"[DiagnosticsState] Initializing default diagnostics state..."
		);

		Self { DiagnosticsMap:Arc::new(BBTreeMap::new()) }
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
