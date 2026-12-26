//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Get: Get

impl Struct {

	/// Gets a webview by its ID.
	#[cfg(not(feature = "ReactorSurfaceState"))]
	pub fn Get(&self, id:&str) -> Option<WebviewStateDTO> {
		self.ActiveWebviews.read(id, |_, Webview| Webview.clone())
	}

	/// Gets a webview by its ID from the latest immutable snapshot.
	#[cfg(feature = "ReactorSurfaceState")]
	pub fn Get(&self, id:&str) -> Option<WebviewStateDTO> {
		self.Webviews.Read(|Tables| {
			Tables.ActiveWebviews.get(id).map(|Webview| (**Webview).clone())
		})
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
