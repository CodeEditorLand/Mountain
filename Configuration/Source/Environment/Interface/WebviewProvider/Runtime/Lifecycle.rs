//! # LibraryMountain::Environment::Interface::WebviewProvider::Runtime::Lifecycle: runtime lifecycle and content-script events
//!
//! Router for the runtime creation, visibility monitor and content-script
//! events; each child owns one operation.

/// NowMilliseconds.
#[path = "NowMilliseconds.rs"]
pub mod NowMilliseconds;

/// PauseScript.
#[path = "PauseScript.rs"]
pub mod PauseScript;

/// ResumeScript.
#[path = "ResumeScript.rs"]
pub mod ResumeScript;

/// EnsureRuntime.
#[path = "EnsureRuntime.rs"]
pub mod EnsureRuntime;

/// StartVisibilityMonitor.
#[path = "StartVisibilityMonitor.rs"]
pub mod StartVisibilityMonitor;

/// AbortVisibilityMonitor.
#[path = "AbortVisibilityMonitor.rs"]
pub mod AbortVisibilityMonitor;
