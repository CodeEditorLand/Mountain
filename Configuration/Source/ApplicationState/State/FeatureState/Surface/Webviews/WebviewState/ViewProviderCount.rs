//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::ViewProviderCount: ViewProviderCount

impl Struct {

	/// Returns how many view providers are registered.
	#[cfg(not(feature = "ReactorSurfaceState"))]
	pub fn ViewProviderCount(&self) -> usize {
		self.ViewProviders.range_cloned::<String, _>(..).count()
	}

	/// Returns how many view providers are registered in the latest immutable
	/// snapshot.
	#[cfg(feature = "ReactorSurfaceState")]
	pub fn ViewProviderCount(&self) -> usize {
		self.Webviews.Read(|Tables| Tables.ViewProviders.len())
	}
}

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use serde_json::Value;

use crate::{
	ApplicationState::{
		DTO::Surface::WebviewStateDTO::Struct as WebviewStateDTO,
		State::FeatureState::Surface::Webviews::WebviewState::Struct,
	},
	dev_log,
};
