//! # LibraryMountain::Environment::Interface::WebviewProvider::Runtime: panel runtime state
//!
//! ## Contract
//!
//! - `EnsureRuntime(<Environment>, <Handle>)`: creates the default
//!   `WebviewRuntime` entry for a newly created panel with `CreatedAtMs` set.
//! - `StartVisibilityMonitor(<Environment>, <Handle>, <Window>)`: polls the
//!   window's visibility every 500 ms, records visibility transitions and
//!   paused duration in the panel's `WebviewRuntime`, and evaluates
//!   `PauseScript`/`ResumeScript` in the content script on each transition.
//! - `AbortVisibilityMonitor(<Environment>, <Handle>)`: aborts the monitor task
//!   stored in the runtime entry, if any.
//! - `PauseScript()` / `ResumeScript()` / `OfflineScript(<Offline>)`: the
//!   content-script events (`land:webview-pause`, `land:webview-resume`,
//!   `land:webview-offline` with `{ offline }`) the panel dispatches.
//! - `IsValidProtocolScheme(<Scheme>) -> bool`: accepts a lowercase RFC 3986
//!   scheme (`[a-z][a-z0-9+.-]*`, at most 32 bytes) that is not one of the
//!   reserved transport schemes (`http`, `https`, `tauri`, `asset`, `ipc`,
//!   `data`, `blob`, `about`, `file`).
//! - `IsNavigationAllowed(<Webviews>, <Handle>, <Url>) -> bool`: allows
//!   `tauri`, `asset`, `ipc`, `data`, `blob` and `about`; allows `http`/`https`
//!   only for loopback hosts; allows any other scheme registered in the panel's
//!   `CustomProtocols`; denies everything else.
//! - `RuntimeSnapshot(<WebviewRuntime>) -> Value`: serialises the runtime state
//!   for `GetWebviewRuntime` with camelCase keys.
//! - `NowMilliseconds() -> u64`: wall clock in unix milliseconds.
//! - Refuses a non-loopback `http`/`https` navigation and an unregistered
//!   custom scheme by returning `false` (mechanism: `match` on the URL scheme).
//!
//! ## Limits
//!
//! - Visibility polling is a 500 ms poll, not a native window event; a
//!   transition shorter than one interval can be missed.
//! - Pause/resume/offline are content-script events only: the host does not
//!   suspend the web process, throttle timers, or block network requests.
//! - Custom protocols are navigation-policy entries only. Tauri registers URI
//!   scheme handlers on the app `Builder` before windows exist, so a panel
//!   cannot install a new protocol handler at runtime; `GetWebviewRuntime`
//!   reports the registered schemes and the navigation policy enforces them.
//! - No CPU/memory sampling: Tauri 2.13 exposes no per-webview resource
//!   counters, so performance is activity/visibility counters only.
//!
//! ## Categories
//!
//! - `Lifecycle` groups the runtime creation, visibility monitor and
//!   content-script events: `EnsureRuntime`, `StartVisibilityMonitor`,
//!   `AbortVisibilityMonitor`, `NowMilliseconds`, `PauseScript` and
//!   `ResumeScript`.
//! - `Policy` groups the protocol-scheme, navigation and snapshot operations:
//!   `IsValidProtocolScheme`, `IsNavigationAllowed`, `OfflineScript` and
//!   `RuntimeSnapshot`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Runtime::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

#[path = "Runtime/Lifecycle.rs"]
pub mod Lifecycle;

#[path = "Runtime/Policy.rs"]
pub mod Policy;

pub use Lifecycle::*;

pub use Policy::*;
