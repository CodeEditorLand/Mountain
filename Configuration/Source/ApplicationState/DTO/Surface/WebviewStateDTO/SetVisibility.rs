//! # LibraryMountain::ApplicationState::DTO::Surface::WebviewStateDTO::SetVisibility: SetVisibility

impl SurfaceWebviewStateDTO {

	/// Updates the visibility state of the Webview.
	pub fn SetVisibility(&mut self, IsVisible:bool) {
		self.IsVisible = IsVisible;
	}
}

use Common::Webview::DTO;

use serde::{Deserialize, Serialize};

use serde_json::Value;

use crate::ApplicationState::DTO::Surface::WebviewStateDTO::SurfaceWebviewStateDTO;
