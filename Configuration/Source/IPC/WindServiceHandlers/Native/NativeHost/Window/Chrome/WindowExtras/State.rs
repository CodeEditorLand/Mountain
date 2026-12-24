//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Window::Chrome::WindowExtras::State: disk, open, probe and zoom handlers
//!
//! Router for the disk, open, probe and zoom handlers; each child owns one
//! handler.

#[path = "Get_Free_Disk_Space.rs"]
pub mod Get_Free_Disk_Space;

#[path = "Open_Window.rs"]
pub mod Open_Window;

#[path = "Is_GPU_Compositing_Enabled.rs"]
pub mod Is_GPU_Compositing_Enabled;

#[path = "Request_Screen_Capture_Access.rs"]
pub mod Request_Screen_Capture_Access;

#[path = "Get_Native_Window_Handle.rs"]
pub mod Get_Native_Window_Handle;

#[path = "Set_Zoom.rs"]
pub mod Set_Zoom;

#[path = "Get_Zoom.rs"]
pub mod Get_Zoom;
