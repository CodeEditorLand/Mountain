//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Window::Chrome::WindowExtras::Visibility: window visibility, badge and position handlers
//!
//! Router for the window visibility, badge and position handlers; each child
//! owns one handler.

#[path = "Hide_Window.rs"]
pub mod Hide_Window;

#[path = "Show_Window.rs"]
pub mod Show_Window;

#[path = "Set_Application_Badge.rs"]
pub mod Set_Application_Badge;

#[path = "Badge_Overlay.rs"]
pub mod Badge_Overlay;

#[path = "Get_Active_Window_Position.rs"]
pub mod Get_Active_Window_Position;
