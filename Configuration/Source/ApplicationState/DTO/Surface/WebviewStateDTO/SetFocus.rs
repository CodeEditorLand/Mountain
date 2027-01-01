//! # LibraryMountain::ApplicationState::DTO::Surface::WebviewStateDTO::SetFocus: SetFocus

impl SurfaceWebviewStateDTO {

	/// Updates the focus state of the Webview.
	pub fn SetFocus(&mut self, IsActive:bool) { self.IsActive = IsActive; }
}

use Common::Webview::DTO;

use serde::{Deserialize, Serialize};

use serde_json::Value;

use crate::ApplicationState::DTO::Surface::WebviewStateDTO::SurfaceWebviewStateDTO;
