//! # LibraryMountain::ApplicationState::DTO::Surface::WebviewStateDTO::UpdateHTML: UpdateHTML

use Common::Webview::DTO;
use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;
use crate::ApplicationState::DTO::Surface::WebviewStateDTO::Struct;

impl Struct {
	/// Stores the panel's last HTML content (re-served on reveal).
	pub fn UpdateHTML(&mut self, HTML:String) { self.HTML = HTML; }
}
