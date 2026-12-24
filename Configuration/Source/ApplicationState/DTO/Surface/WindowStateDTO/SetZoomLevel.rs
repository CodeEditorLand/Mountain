//! # LibraryMountain::ApplicationState::DTO::Surface::WindowStateDTO::SetZoomLevel: SetZoomLevel

impl Struct {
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

use serde::Deserialize;
use serde::Serialize;
use crate::ApplicationState::DTO::Surface::WindowStateDTO::Struct;
use crate::ApplicationState::DTO::Surface::WindowStateDTO::Support::MinZoomLevel::Const as MinZoomLevel;
use crate::ApplicationState::DTO::Surface::WindowStateDTO::Support::MaxZoomLevel::Const as MaxZoomLevel;
