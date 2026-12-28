//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::GetAll: GetAll

impl Struct {

	/// Gets all active webviews.
	#[cfg(not(feature = "ReactorSurfaceState"))]
	pub fn GetAll(&self) -> HashMap<String, WebviewStateDTO> {
		self.ActiveWebviews.range_cloned::<String, _>(..).collect()
	}

	/// Gets all active webviews from the latest immutable snapshot.
	#[cfg(feature = "ReactorSurfaceState")]
	pub fn GetAll(&self) -> HashMap<String, WebviewStateDTO> {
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
