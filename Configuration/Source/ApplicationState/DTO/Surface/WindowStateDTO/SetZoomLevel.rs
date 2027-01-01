//! # LibraryMountain::ApplicationState::DTO::Surface::WindowStateDTO::SetZoomLevel: SetZoomLevel

impl SurfaceWindowStateDTORowType {

	/// Sets the zoom level with validation.
	///
	/// # Errors
	///
	/// Returns an error when `ZoomLevel` is outside -20.0 to 20.0.
	pub fn SetZoomLevel(&mut self, ZoomLevel:f64) -> Result<(), String> {
		if ZoomLevel < MinZoomLevel || ZoomLevel > MaxZoomLevel {
			return Err(format!(
				"Zoom level must be between {} and {}, got {}",

				MinZoomLevel, MaxZoomLevel, ZoomLevel
			));
		}

		self.ZoomLevel = ZoomLevel;

		Ok(())
	}
}

use serde::{Deserialize, Serialize};

use crate::ApplicationState::DTO::Surface::WindowStateDTO::{
	SurfaceWindowStateDTORowType,
	Support::{
		MaxZoomLevel::Const as MaxZoomLevel,
		MinZoomLevel::Const as MinZoomLevel,
	},
};
