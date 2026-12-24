//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Window::Chrome::Controls: window control handlers
//!
//! Router for the window control handlers; each child owns one handler.

#[Rail::when("Capability/Window")]
#[path = "CloseWindow.rs"]
pub mod CloseWindow;

#[Rail::when("Capability/Window")]
#[path = "FocusWindow.rs"]
pub mod FocusWindow;

#[Rail::when("Capability/Window")]
#[path = "GetWindows.rs"]
pub mod GetWindows;

#[Rail::when("Capability/Window")]
#[path = "OnDidChangeMaximizeState.rs"]
pub mod OnDidChangeMaximizeState;

#[Rail::when("Capability/Window")]
#[path = "SetDocumentEdited.rs"]
pub mod SetDocumentEdited;

#[Rail::when("Capability/Window")]
#[path = "SetRepresentedFilename.rs"]
pub mod SetRepresentedFilename;

#[Rail::when("Capability/Window")]
#[path = "SetTitle.rs"]
pub mod SetTitle;
