//! # LibraryMountain::ApplicationState::DTO::Surface::WebviewStateDTO::SetVisibility: SetVisibility

use Common::Webview::DTO;
use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;
use crate::ApplicationState::DTO::Surface::WebviewStateDTO::Struct;

impl Struct {
	/// Updates the visibility state of the Webview.
	pub fn SetVisibility(&mut self, IsVisible:bool) {
		self.IsVisible = IsVisible;
	}
}
