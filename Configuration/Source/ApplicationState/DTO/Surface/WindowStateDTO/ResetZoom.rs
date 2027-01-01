//! # LibraryMountain::ApplicationState::DTO::Surface::WindowStateDTO::ResetZoom: ResetZoom

impl SurfaceWindowStateDTORowType {

	/// Resets the zoom level to default.
	pub fn ResetZoom(&mut self) { self.ZoomLevel = DefaultZoom; }
}

use serde::{Deserialize, Serialize};

use crate::ApplicationState::DTO::Surface::WindowStateDTO::{
	SurfaceWindowStateDTORowType,
	Support::DefaultZoom::Const as DefaultZoom,
};
