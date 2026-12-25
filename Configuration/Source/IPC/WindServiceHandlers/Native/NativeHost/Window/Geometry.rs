//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Window::Geometry: window geometry handlers
//!
//! ## Contract
//!
//! - `MUST` declare the window geometry handlers: `IsFullscreen`,
//!   `IsMaximized`, `MaximizeWindow`, `MinimizeWindow`, `PositionWindow`,
//!   `SetMinimumSize`, `ToggleFullScreen` and `UnmaximizeWindow`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[Rail::when("Capability/Window")]
pub mod IsFullscreen;

#[Rail::when("Capability/Window")]
pub mod IsMaximized;

#[Rail::when("Capability/Window")]
pub mod MaximizeWindow;

#[Rail::when("Capability/Window")]
pub mod MinimizeWindow;

#[Rail::when("Capability/Window")]
pub mod PositionWindow;

#[Rail::when("Capability/Window")]
pub mod SetMinimumSize;

#[Rail::when("Capability/Window")]
pub mod ToggleFullScreen;

#[Rail::when("Capability/Window")]
pub mod UnmaximizeWindow;
