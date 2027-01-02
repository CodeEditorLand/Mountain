//! # LibraryMountain::ProcessManagement::CocoonManagement::Lifecycle::HardKillCocoonImpl: force-terminate Cocoon
//!
//! ## Contract
//!
//! - `Fn()`: runs the two ordered lifecycle phases `StopProcessSupervisor` then
//!   `ReleaseSessionScope`, matching
//!   `RunTime::Lifecycle::Phase::{Stop_Process_Supervisor,
//!   Release_Session_Scope}`. The supervisor stop cancels the active run,
//!   releases the PID-scoped `"cocoon"` lease (closing the Windows
//!   kill-on-close Job Object / terminating the Unix process group), falls back
//!   to `Native::Terminate_Tree::Fn`, waits up to 2 s for `Wait_Stopped` and
//!   clears the mirrored `CocoonPID`. The session release then clears the
//!   extension-host
//!   registries (file-system providers, reserved subscriptions, shared-storage
//!   watches, sync keys and ext-host terminal ownership).
//! - `StopProcessSupervisor` and `ReleaseSessionScope` are the single phase
//!   actions; this composite is the compatibility entry for non-lifecycle
//!   callers (shutdown, debug close and debug reload fallback).
//! - Refuses no supervisor entry as a no-op (mechanism: `match`); a pending
//!   backoff is cancelled by the stop request without a child kill.
//!
//! ## Limits
//!
//! - Does not guarantee the OS has reaped the direct child if the 2 s wait
//!   expires; the supervisor actor still reaps it when the runner returns.
//! - Does not clear the restart budget or suppression flags; lifecycle callers
//!   own `Allow_Restart` / `Suppress_Restart` / `ScheduleReloadRestart` and the
//!   budget stays in the supervisor's persistent per-name state.

/// Force-terminates the supervised Cocoon child and clears host registries.
pub(crate) async fn Fn() {
	super::StopProcessSupervisor::Fn().await;

	super::ReleaseSessionScope::Fn();
}
