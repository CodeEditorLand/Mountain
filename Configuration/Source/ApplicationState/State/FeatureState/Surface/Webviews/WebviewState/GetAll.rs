//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::GetAll: GetAll

impl WebviewsWebviewState {

	/// Gets all active webviews.
	#[cfg(not(feature = "ReactorSurfaceState"))]
	pub fn GetAll(&self) -> BBTreeMap<String, WebviewStateDTO> {
		self.ActiveWebviews.range_cloned::<String, _>(..).collect()
	}

	/// Gets all active webviews from the latest immutable snapshot.
	#[cfg(feature = "ReactorSurfaceState")]
	pub fn GetAll(&self) -> BBTreeMap<String, WebviewStateDTO> {
		self.Webviews.Read(|Tables| {
			Tables
				.ActiveWebviews
				.iter()
				.map(|(Identifier, Webview)| {
					(Identifier.clone(), (**Webview).clone())
				})
				.collect()
		})
	}
}

use std::sync::Arc;

use bbtree::unsync::BBTreeMap;

use serde_json::Value;

use crate::{
	ApplicationState::{
		DTO::Surface::WebviewStateDTO::SurfaceWebviewStateDTO as WebviewStateDTO,
		State::FeatureState::Surface::Webviews::WebviewState::WebviewsWebviewState,
	},
	dev_log,
};
