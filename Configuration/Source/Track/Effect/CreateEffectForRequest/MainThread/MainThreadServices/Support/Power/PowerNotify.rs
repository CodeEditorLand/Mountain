//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::Power::PowerNotify: suspend/resume notification
//!
//! ## Contract
//!
//! - `Register::Fn()`: registers the process-wide suspend/resume callback once
//!   (Windows `PowerRegisterSuspendResumeNotification`; no-op elsewhere).
//! - `Take::Fn() -> (bool, bool)`: consumes the pending suspend/resume flags
//!   (`(false, false)` elsewhere).
//! - Windows-only children: `PendingSuspend::Static` and
//!   `PendingResume::Static` atomic flags, `Callback::Fn` system callback and
//!   `SubscribeParameters::PowerNotifySubscribeParameters` registration
//!   payload.
//!
//! ## Limits
//!
//! - The callback runs on a system thread and only flips atomic flags; the
//!   power monitor consumes them on its next tick. Other platforms infer
//!   suspend/resume from the wall-clock versus monotonic-clock gap.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Pending suspend flag (Windows).
#[cfg(target_os = "windows")]
#[path = "PowerNotify/PendingSuspend.rs"]
pub mod PendingSuspend;

/// Pending resume flag (Windows).
#[cfg(target_os = "windows")]
#[path = "PowerNotify/PendingResume.rs"]
pub mod PendingResume;

/// Suspend/resume system callback (Windows).
#[cfg(target_os = "windows")]
#[path = "PowerNotify/Callback.rs"]
pub mod Callback;

/// Suspend/resume notification registration payload (Windows).
#[cfg(target_os = "windows")]
#[path = "PowerNotify/SubscribeParameters.rs"]
pub mod SubscribeParameters;

/// Registers the process-wide suspend/resume callback once.
#[path = "PowerNotify/Register.rs"]
pub mod Register;

/// Consumes the pending suspend/resume flags.
#[path = "PowerNotify/Take.rs"]
pub mod Take;
