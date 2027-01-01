//! # LibraryMountain::ApplicationState::DTO::Surface::WebviewStateDTO::MarkReady: MarkReady

impl SurfaceWebviewStateDTO {

	/// Marks the Webview as ready (the extension's content reported
	/// `WebviewReady`).
	pub fn MarkReady(&mut self) { self.Ready = true; }
}

use Common::Webview::DTO;

use serde::{Deserialize, Serialize};

use serde_json::Value;

use crate::ApplicationState::DTO::Surface::WebviewStateDTO::SurfaceWebviewStateDTO;
