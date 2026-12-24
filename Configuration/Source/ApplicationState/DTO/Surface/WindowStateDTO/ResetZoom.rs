//! # LibraryMountain::ApplicationState::DTO::Surface::WindowStateDTO::ResetZoom: ResetZoom

use serde::Deserialize;
use serde::Serialize;
use crate::ApplicationState::DTO::Surface::WindowStateDTO::Struct;
use crate::ApplicationState::DTO::Surface::WindowStateDTO::Support::DefaultZoom::Const as DefaultZoom;

impl Struct {
	/// Resets the zoom level to default.
	pub fn ResetZoom(&mut self) { self.ZoomLevel = DefaultZoom; }
}
