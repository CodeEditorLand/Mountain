//! # LibraryMountain::ApplicationState::DTO::Surface::WebviewStateDTO::UpdateHTML: UpdateHTML

impl SurfaceWebviewStateDTO {

	/// Stores the panel's last HTML content (re-served on reveal).
	pub fn UpdateHTML(&mut self, HTML:String) { self.HTML = HTML; }
}

use Common::Webview::DTO;

use serde::{Deserialize, Serialize};

use serde_json::Value;

use crate::ApplicationState::DTO::Surface::WebviewStateDTO::SurfaceWebviewStateDTO;
