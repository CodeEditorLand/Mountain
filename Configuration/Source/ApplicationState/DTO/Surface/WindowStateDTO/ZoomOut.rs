//! # LibraryMountain::ApplicationState::DTO::Surface::WindowStateDTO::ZoomOut: ZoomOut

impl SurfaceWindowStateDTORowType {
	/// Decreases the zoom level by a step.
	///
	/// # Errors
	///
	/// Returns an error when the resulting zoom level is outside -20.0 to 20.0.
	pub fn ZoomOut(&mut self, Step: f64) -> Result<(), String> {
		let NewZoom = self.ZoomLevel - Step;

		self.SetZoomLevel(NewZoom)
	}
}

use serde::{Deserialize, Serialize};

use crate::ApplicationState::DTO::Surface::WindowStateDTO::SurfaceWindowStateDTORowType;
