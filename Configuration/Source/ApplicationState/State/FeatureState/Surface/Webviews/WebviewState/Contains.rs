//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Contains: Contains

impl Struct {

	/// Checks if a webview exists.
	#[cfg(not(feature = "ReactorSurfaceState"))]
	pub fn Contains(&self, id:&str) -> bool {
		self.ActiveWebviews.contains_key(id)
	}

	/// Checks if a webview exists in the latest immutable snapshot.
	#[cfg(feature = "ReactorSurfaceState")]
	pub fn Contains(&self, id:&str) -> bool {
		self.Webviews.Read(|Tables| Tables.ActiveWebviews.contains_key(id))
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
