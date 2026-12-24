//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Window::Chrome::Extras: auxiliary, always-on-top and extra window handlers
//!
//! Router for the auxiliary, always-on-top and extra window handlers; each
//! child owns one handler or handler group.

/// Opens a new workbench window at the main window's URL.
#[path = "OpenAuxiliaryWindow.rs"]
pub mod OpenAuxiliaryWindow;

#[Rail::when("Capability/Window")]
#[path = "SetWindowAlwaysOnTop.rs"]
pub mod SetWindowAlwaysOnTop;

#[Rail::when("Capability/Window")]
#[path = "ToggleWindowAlwaysOnTop.rs"]
pub mod ToggleWindowAlwaysOnTop;

/// Window-level nativeHost atoms: hide/show, badge, position, disk space, open.
#[path = "WindowExtras.rs"]
pub mod WindowExtras;
