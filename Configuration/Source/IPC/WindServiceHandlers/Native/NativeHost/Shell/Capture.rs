//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Capture: screen capture handler
//!
//! ## Contract
//!
//! - `MUST` declare `ScreenCapture`, the screenshot capture handler via
//!   `screencapture` (screen rect or app window id).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child owns the handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Screenshot capture via `screencapture` (screen rect or app window id).
pub mod ScreenCapture;
