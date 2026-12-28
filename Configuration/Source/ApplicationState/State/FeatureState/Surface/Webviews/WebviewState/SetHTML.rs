//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::SetHTML: SetHTML

impl Struct {

	/// Stores the webview `id`'s last HTML content; answers whether the id
	/// was present.
	#[cfg(not(feature = "ReactorSurfaceState"))]
	pub fn SetHTML(&self, id:&str, HTML:String) -> bool {
		self.ActiveWebviews
			.update(id, |_, Webview| {
				Webview.UpdateHTML(HTML.clone());
			})
			.is_some()
	}

	/// Stores the webview `id`'s last HTML content through the owning reactor;
	/// answers whether the id was present.
	///
	/// Under `ReactorSurfaceState` this is an `async fn`; the default mode
	/// signature is the synchronous map update.
	#[cfg(feature = "ReactorSurfaceState")]
	pub async fn SetHTML(&self, id:&str, HTML:String) -> bool {
		self.Webviews.SetHTML(id, HTML).await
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
