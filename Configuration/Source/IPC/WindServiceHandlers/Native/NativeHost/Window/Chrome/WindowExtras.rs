//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Window::Chrome::WindowExtras: window-level nativeHost handlers
//!
//! ## Contract
//!
//! - `Hide_Window(&AppHandle) -> Result<Value, String>`: hides the `main`
//!   window and returns `null`.
//! - `Show_Window(&AppHandle) -> Result<Value, String>`: shows and focuses the
//!   `main` window and returns `null`.
//! - `Set_Application_Badge(&AppHandle, &[Value]) -> Result<Value, String>`:
//!   sets the dock badge count or label from slot 0 and returns `null`. On
//!   Windows the count is drawn into a 32x32 RGBA taskbar overlay icon
//!   (`Badge_Overlay::Count`, `99+` above two digits) and applied through
//!   `WebviewWindow::set_overlay_icon`; a non-numeric label shows a red disc
//!   with a white dot (`Badge_Overlay::Dot`); `<= 0`, empty or absent clears
//!   the overlay.
//! - `Get_Active_Window_Position(&AppHandle) -> Result<Value, String>`: returns
//!   the `main` window outer rectangle as `{ x, y, width, height }`.
//! - `Set_Zoom(&AppHandle, &Arc<ApplicationRunTime>, &[Value]) -> Result<Value,
//!   String>`: applies a VS Code zoom level (`window.zoomLevel`, where 0 is
//!   100% and each step scales by 1.2) to the `main` webview via
//!   `WebviewWindow::set_zoom(1.2^level)`, records it in the workspace
//!   `WindowStateDTO` (preserving the recorded `IsFocused`/`IsActive` flags)
//!   and returns the applied level.
//! - `Get_Zoom(&AppHandle, &Arc<ApplicationRunTime>) -> Result<Value, String>`:
//!   returns the zoom level recorded in the workspace `WindowStateDTO`.
//! - `Get_Free_Disk_Space(&[Value]) -> Result<Value, String>`: returns the
//!   available bytes of the longest matching mount point for slot 0.
//! - `Open_Window(AppHandle<Wry>) -> Result<Value, String>`: delegates to
//!   `OpenAuxiliaryWindow::Fn::Fn`.
//! - `Is_GPU_Compositing_Enabled() -> Result<Value, String>` and
//!   `Get_Native_Window_Handle() -> Result<Value, String>`: constant probes
//!   returning `true` and `null`.
//! - `Request_Screen_Capture_Access() -> Result<Value, String>`: on macOS asks
//!   CoreGraphics (`CGRequestScreenCaptureAccess`, showing the TCC prompt when
//!   undetermined) and answers whether access is granted; on Windows/Linux
//!   there is no per-app capture gate and it answers `true`.
//! - Refuses `Hide_Window`, `Show_Window`, `Set_Application_Badge` and
//!   `Get_Active_Window_Position` when no `main` window exists: `null` is
//!   returned and no window call is made (mechanism: `match` on
//!   `get_webview_window("main")`).
//! - Refuses `Get_Active_Window_Position` when the platform cannot report the
//!   outer position or size: `null` (mechanism: `match` on `Result`).
//! - Refuses `Set_Zoom` when the level is missing, non-numeric, non-finite,
//!   outside `WindowStateDTO`'s `-20.0..=20.0` range, or when no `main` window
//!   exists; `Get_Zoom` answers the recorded level in those cases.
//! - `Get_Zoom` reports the last `window:setZoom`/recorded level; Tauri 2.13's
//!   `WebviewWindow` exposes `set_zoom` but no zoom-factor getter, so a native
//!   zoom change made outside this command (e.g. `zoom_hotkeys_enabled`) is not
//!   reflected until the next `window:setZoom`.
//! - Refuses `Get_Free_Disk_Space` when `sysinfo` cannot list disks:
//!   `Err("disks: ...")` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Window show/hide/focus and badge errors are ignored (`let _ =`);
//!   `Hide_Window`, `Show_Window`, `Set_Application_Badge` and
//!   `Get_Active_Window_Position` always return `Ok`.
//! - `Set_Application_Badge` ignores `options` and reads only slot 0. On
//!   Windows a non-numeric label renders as a dot (the tiny overlay font only
//!   covers digits and `+`), and Tauri's `set_badge_count` is a no-op there.
//! - `Get_Free_Disk_Space` matches mount points by string prefix, returns `0`
//!   when none matches, and treats an empty path as matching every disk.
//! - `Open_Window` creates no window itself; `OpenAuxiliaryWindow::Fn::Fn` owns
//!   the window and its errors.
//! - `Is_GPU_Compositing_Enabled` and `Get_Native_Window_Handle` query no
//!   platform state; `Request_Screen_Capture_Access` is a platform query only
//!   on macOS.
//!
//! ## Categories
//!
//! - `Visibility` groups the show/hide, badge and position handlers:
//!   `Hide_Window`, `Show_Window`, `Set_Application_Badge` and
//!   `Get_Active_Window_Position`.
//! - `State` groups the disk, open, probe and zoom handlers:
//!   `Get_Free_Disk_Space`, `Open_Window`, `Is_GPU_Compositing_Enabled`,
//!   `Request_Screen_Capture_Access`, `Get_Native_Window_Handle`, `Set_Zoom`
//!   and `Get_Zoom`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`WindowExtras::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

#[path = "WindowExtras/Visibility.rs"]
pub mod Visibility;

#[path = "WindowExtras/State.rs"]
pub mod State;

pub use Visibility::*;

pub use State::*;
