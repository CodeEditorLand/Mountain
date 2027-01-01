//! # LibraryMountain::ApplicationState::DTO::Surface::WindowStateDTO::GetZoomPercent: GetZoomPercent

impl SurfaceWindowStateDTORowType {

	/// Gets the current zoom level as a percentage.
	/// A zoom level of 0 corresponds to 100%.
	pub fn GetZoomPercent(&self) -> f64 { 100.0 + (self.ZoomLevel * 10.0) }
}

use serde::{Deserialize, Serialize};

use crate::ApplicationState::DTO::Surface::WindowStateDTO::SurfaceWindowStateDTORowType;
