//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::RemoveRuntime: RemoveRuntime

impl Struct {

	/// Removes the runtime entry for `ID` and returns it.
	#[cfg(not(feature = "ReactorSurfaceState"))]
	pub fn RemoveRuntime(&self, ID:&str) -> Option<WebviewRuntime> {
		self.Runtime.remove(ID)
	}

	/// Removes the runtime entry for `ID` through the owning reactor and
	/// returns it.
	///
	/// Under `ReactorSurfaceState` this is an `async fn`; the default mode
	/// signature is the synchronous map removal.
	#[cfg(feature = "ReactorSurfaceState")]
	pub async fn RemoveRuntime(&self, ID:&str) -> Option<WebviewRuntime> {
		self.Webviews.RemoveRuntime(ID).await
	}
}

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use serde_json::Value;

use crate::{
	ApplicationState::{
		DTO::Surface::WebviewStateDTO::Struct as WebviewStateDTO,
		State::FeatureState::Surface::Webviews::{
			WebviewRuntime::Struct as WebviewRuntime,
			WebviewState::Struct,
		},
	},
	dev_log,
};
