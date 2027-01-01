//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::Power::PowerNotify::PendingSuspend: pending suspend flag

#[cfg(target_os = "windows")]
pub(super) static Static: AtomicBool = AtomicBool::new(false);

#[cfg(target_os = "windows")]
use std::sync::atomic::AtomicBool;
