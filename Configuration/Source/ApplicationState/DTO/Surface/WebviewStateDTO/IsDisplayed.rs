//! # LibraryMountain::ApplicationState::DTO::Surface::WebviewStateDTO::IsDisplayed: IsDisplayed

impl Struct {
	/// Checks if the Webview is currently displayed (visible or focused).
	pub fn IsDisplayed(&self) -> bool { self.IsVisible || self.IsActive }
}

use Common::Webview::DTO;
use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;
use crate::ApplicationState::DTO::Surface::WebviewStateDTO::Struct;
