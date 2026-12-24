//! # LibraryMountain::IPC::WindServiceHandlers::Editor::UI::Interface: editor UI handler categories
//!
//! Router for the editor UI handler categories; each child owns one handler
//! category.

#[path = "Decorations.rs"]
pub mod Decorations;

#[path = "Keybinding.rs"]
pub mod Keybinding;

#[path = "Lifecycle.rs"]
pub mod Lifecycle;

#[path = "Notification.rs"]
pub mod Notification;

#[path = "Progress.rs"]
pub mod Progress;

#[path = "QuickInput.rs"]
pub mod QuickInput;
