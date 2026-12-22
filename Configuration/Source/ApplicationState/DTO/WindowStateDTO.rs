//! # LibraryMountain::ApplicationState::DTO::WindowStateDTO: main-window state
//!
//! ## Contract
//!
//! - `New(<IsFocused>, <IsFullScreen>, <ZoomLevel>) -> Result<WindowStateDTO,
//!   String>`: constructs window state with a validated zoom level.
//! - `SetZoomLevel`, `ZoomIn`, `ZoomOut`, `ResetZoom`: change zoom, refusing
//!   values outside -20.0..20.0.
//! - `GetZoomPercent() -> f64`: returns `100.0 + ZoomLevel * 10.0`.
//! - `MUST` serialise camelCase fields and default a missing `ZoomLevel` to
//!   0.0.
//! - Refuses a zoom level below -20.0 or above 20.0 (mechanism: `Result` with
//!   `String`).
//!
//! ## Limits
//!
//! - `ZoomIn` and `ZoomOut` are plain addition/subtraction; a negative `Step`
//!   reverses the direction.
//!
//! Implementation detail: `DefaultZoomLevel` supplies the serde default for
//! `ZoomLevel`.

use serde::{Deserialize, Serialize};

/// Minimum allowed zoom level
const MinZoomLevel:f64 = -20.0;

/// Maximum allowed zoom level
const MaxZoomLevel:f64 = 20.0;

/// Default zoom level
const DefaultZoom:f64 = 0.0;

/// Holds information about the state of the main application window, such as
/// whether it is focused or fullscreen, and its current zoom level.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct WindowStateDTO {

	/// Whether the window currently has input focus
	#[serde(default)]
	pub IsFocused:bool,

	/// Whether the window is in fullscreen mode
	#[serde(default)]
	pub IsFullScreen:bool,

	/// Zoom level for content scaling (validated range -20.0 to 20.0)
	#[serde(default = "DefaultZoomLevel")]
	pub ZoomLevel:f64,
}

impl WindowStateDTO {

	/// Creates a new `WindowStateDTO` with validation.
	///
	/// # Errors
	///
	/// Returns an error when `ZoomLevel` is outside -20.0 to 20.0.
	pub fn New(
		IsFocused:bool,

		IsFullScreen:bool,

		ZoomLevel:f64,
	) -> Result<Self, String> {
		// Validate zoom level range
		if ZoomLevel < MinZoomLevel || ZoomLevel > MaxZoomLevel {
			return Err(format!(
				"Zoom level must be between {} and {}, got {}",

				MinZoomLevel, MaxZoomLevel, ZoomLevel
			));
		}

		Ok(Self { IsFocused, IsFullScreen, ZoomLevel })
	}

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

	/// Increases the zoom level by a step.
	///
	/// # Errors
	///
	/// Returns an error when the resulting zoom level is outside -20.0 to 20.0.
	pub fn ZoomIn(&mut self, Step:f64) -> Result<(), String> {
		let NewZoom = self.ZoomLevel + Step;

		self.SetZoomLevel(NewZoom)
	}

	/// Decreases the zoom level by a step.
	///
	/// # Errors
	///
	/// Returns an error when the resulting zoom level is outside -20.0 to 20.0.
	pub fn ZoomOut(&mut self, Step:f64) -> Result<(), String> {
		let NewZoom = self.ZoomLevel - Step;

		self.SetZoomLevel(NewZoom)
	}

	/// Resets the zoom level to default.
	pub fn ResetZoom(&mut self) { self.ZoomLevel = DefaultZoom; }

	/// Gets the current zoom level as a percentage.
	/// A zoom level of 0 corresponds to 100%.
	pub fn GetZoomPercent(&self) -> f64 { 100.0 + (self.ZoomLevel * 10.0) }
}

/// Default zoom level used when `ZoomLevel` is absent from serialized input.
fn DefaultZoomLevel() -> f64 { DefaultZoom }
