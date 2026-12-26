//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::MarkReady: MarkReady

impl Struct {

	/// Marks the webview `id` ready; answers whether the id was present.
	#[cfg(not(feature = "ReactorSurfaceState"))]
	pub fn MarkReady(&self, id:&str) -> bool {
		self.ActiveWebviews
			.update(id, |_, Webview| {
				Webview.MarkReady();
			})
			.is_some()
	}

	/// Marks the webview `id` ready through the owning reactor; answers
	/// whether the id was present.
	///
	/// Under `ReactorSurfaceState` this is an `async fn`; the default mode
	/// signature is the synchronous map update.
	#[cfg(feature = "ReactorSurfaceState")]
	pub async fn MarkReady(&self, id:&str) -> bool {
		self.Webviews.MarkReady(id).await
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
