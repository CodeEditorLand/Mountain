//! # LibraryMountain::ApplicationState::DTO::Surface::WindowStateDTO: main-window state
//!
//! ## Contract
//!
//! - `New(<IsFocused>, <IsActive>, <IsFullScreen>, <ZoomLevel>) ->
//!   Result<WindowStateDTO, String>`: constructs window state with a validated
//!   zoom level.
//! - `SetZoomLevel`, `ZoomIn`, `ZoomOut`, `ResetZoom`: change zoom, refusing
//!   values outside -20.0..20.0.
//! - `GetZoomPercent() -> f64`: returns `100.0 + ZoomLevel * 10.0`.
//! - `MUST` serialise camelCase fields (`isFocused`, `isActive`,
//!   `isFullScreen`, `zoomLevel`); a missing `IsFocused` or `IsActive` defaults
//!   to `true` (the main window starts focused and active;
//!   `Binary/Main/AppLifecycle/Close.rs` overwrites them from the live window
//!   and every Tauri `Focused` event), a missing `IsFullScreen` to `false` and
//!   a missing `ZoomLevel` to 0.0.
//! - Refuses a zoom level below -20.0 or above 20.0 (mechanism: `Result` with
//!   `String`).
//!
//! ## Limits
//!
//! - `ZoomIn` and `ZoomOut` are plain addition/subtraction; a negative `Step`
//!   reverses the direction.
//! - `IsFocused` and `IsActive` are plain flags: this DTO does not derive one
//!   from the other, observe window events or emit notifications.
//!   `State/WorkspaceState` owns the live focus transition and
//!   `Binary/Main/AppLifecycle/Close.rs` sends the ext-host notifications.
//!
//! Implementation detail: `DefaultFocused`, `DefaultActive` and
//! `DefaultZoomLevel` supply the serde defaults, and `Default` seeds the
//! focused/active startup flags.

/// Holds information about the state of the main application window, such as
/// whether it is focused, active or fullscreen, and its current zoom level.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SurfaceWindowStateDTORowType {
	/// Whether the window currently has input focus
	#[serde(default = "Support::DefaultFocused::Fn")]
	pub IsFocused: bool,

	/// Whether the application window is active (not in the background)
	#[serde(default = "Support::DefaultActive::Fn")]
	pub IsActive: bool,

	/// Whether the window is in fullscreen mode
	#[serde(default)]
	pub IsFullScreen: bool,

	/// Zoom level for content scaling (validated range -20.0 to 20.0)
	#[serde(default = "Support::DefaultZoomLevel::Fn")]
	pub ZoomLevel: f64,
}

mod Support;

pub mod ImplDefault;

pub mod New;

pub mod SetZoomLevel;

pub mod ZoomIn;

pub mod ZoomOut;

pub mod ResetZoom;

pub mod GetZoomPercent;

use serde::{Deserialize, Serialize};
