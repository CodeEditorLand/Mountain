//! # LibraryMountain::ApplicationState::DTO::Surface::WebviewStateDTO::MarkReady: MarkReady

use Common::Webview::DTO;
use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;
use crate::ApplicationState::DTO::Surface::WebviewStateDTO::Struct;

impl Struct {
	/// Marks the Webview as ready (the extension's content reported
	/// `WebviewReady`).
	pub fn MarkReady(&mut self) { self.Ready = true; }
}
