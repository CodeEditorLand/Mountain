//! # LibraryMountain::ProcessManagement::GroveManagement::Health::MonitorGroveHealthTask::Fn: health monitor loop
//!
//! ## Contract
//!
//! - `Fn()`: loops every `Contract::HealthCheckIntervalSeconds::Const`, reads
//!   `Hosted::Platform::Process::Supervisor::Snapshot("grove")` and logs the
//!   healthy PID while the phase is `Ready`; exits when the child is gone
//!   (`Stopped`, `Failed`, `Idle` or `Backing_Off`) because a respawn starts a
//!   fresh monitor.
//!
//! ## Limits
//!
//! - Does not restart the process itself and does not detect exits: the
//!   supervisor actor observes the exit and its event sink records it.

/// Monitors the Grove child until it exits or the handle is absent, logging
/// healthy ticks while it is ready.
pub(crate) async fn Fn() {

    loop {
        tokio::time::sleep(std::time::Duration::from_secs(
            crate::ProcessManagement::GroveManagement::Contract::HealthCheckIntervalSeconds,
        ))
        .await;

        let Some(Snapshot) =
            crate::Hosted::Platform::Process::Supervisor::Snapshot("grove")

        else {
            return;
        };

        match Snapshot.Phase {
            crate::Hosted::Platform::Process::Supervisor::Phase::Ready => {
                crate::dev_log!(
                    "grove",

                    "[GroveHealth] Grove process is healthy [PID: {}]",

                    Snapshot.PID.unwrap_or(0)
                );
            },

            crate::Hosted::Platform::Process::Supervisor::Phase::Starting => {},

            _ => return,
        }
    }
}
