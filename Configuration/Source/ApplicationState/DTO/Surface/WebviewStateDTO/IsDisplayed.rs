//! # LibraryMountain::ApplicationState::DTO::Surface::WebviewStateDTO::IsDisplayed: IsDisplayed

impl SurfaceWebviewStateDTO {

	/// Checks if the Webview is currently displayed (visible or focused).
	pub fn IsDisplayed(&self) -> bool { self.IsVisible || self.IsActive }
}

use Common::Webview::DTO;

use serde::{Deserialize, Serialize};

use serde_json::Value;

use crate::ApplicationState::DTO::Surface::WebviewStateDTO::SurfaceWebviewStateDTO;
