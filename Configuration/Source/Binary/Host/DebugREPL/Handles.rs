//! # LibraryMountain::Binary::Host::DebugREPL::Handles: live Tauri handle for the control plane
//!
//! ## Contract
//!
//! - `Attach::Fn(<AppHandle>)`: stores the first `AppHandle` in a `OnceLock`
//!   (later calls are ignored); called from `AppLifecycle::Window::Fn` once the
//!   window decision is made, so every control form can reach the live
//!   application.
//! - `Get::Fn() -> Option<AppHandle>`: clone of the captured handle.
//! - `State::Fn() -> Result<Arc<ApplicationState>, Failure>`: the managed
//!   `Arc<ApplicationState>` from the handle, or `not_ready`.
//! - `Runtime::Fn() -> Result<Arc<ApplicationRunTime>, Failure>`: the managed
//!   `Arc<ApplicationRunTime>`, or `not_ready` while setup is still running.
//!
//! ## Limits
//!
//! - In-process only; the handle is never cleared.
//! - The REPL starts in the setup preamble before the handle exists; callers
//!   observe `err {"kind":"not_ready",...}` until `Attach` runs.

/// Store the live `AppHandle` once.
#[path = "Handles/Attach.rs"]
pub mod Attach;

/// Read back the stored `AppHandle`.
#[path = "Handles/Get.rs"]
pub mod Get;

/// Managed `ApplicationState` accessor.
#[path = "Handles/State.rs"]
pub mod State;

/// Managed `ApplicationRunTime` accessor.
#[path = "Handles/Runtime.rs"]
pub mod Runtime;
