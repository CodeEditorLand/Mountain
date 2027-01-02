//! # LibraryMountain::ApplicationState::DTO::Surface::WindowStateDTO::New: creates a new window state DTO, refusing a zoom level outside -20.0 to 20.0

impl SurfaceWindowStateDTORowType {
	/// Creates a new `Struct` with validation.
	///
	/// # Errors
	///
	/// Returns an error when `ZoomLevel` is outside -20.0 to 20.0.
	pub fn New(
		IsFocused: bool,

		IsActive: bool,

		IsFullScreen: bool,

		ZoomLevel: f64,
	) -> Result<Self, String> {
		// Validate zoom level range
		if ZoomLevel < MinZoomLevel || ZoomLevel > MaxZoomLevel {
			return Err(format!(
				"Zoom level must be between {} and {}, got {}",
				MinZoomLevel, MaxZoomLevel, ZoomLevel
			));
		}

		Ok(Self { IsFocused, IsActive, IsFullScreen, ZoomLevel })
	}
}

use serde::{Deserialize, Serialize};

use crate::ApplicationState::DTO::Surface::WindowStateDTO::{
	Support::{
		MaxZoomLevel::Const as MaxZoomLevel,
		MinZoomLevel::Const as MinZoomLevel,
	},
	SurfaceWindowStateDTORowType,
};
