//! # LibraryMountain::ApplicationState::DTO::Surface::WebviewStateDTO::SetFocus: SetFocus

use Common::Webview::DTO;
use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;
use crate::ApplicationState::DTO::Surface::WebviewStateDTO::Struct;

impl Struct {
	/// Updates the focus state of the Webview.
	pub fn SetFocus(&mut self, IsActive:bool) { self.IsActive = IsActive; }
}
