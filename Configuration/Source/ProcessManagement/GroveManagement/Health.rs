//! # LibraryMountain::ProcessManagement::GroveManagement::Health: Grove health monitoring

use std::time::Duration;

use crate::Hosted::Execution::Lane::ExecutionLane;
use crate::Hosted::Execution::Spawn::Owned;
use crate::Hosted::Platform::Process::Supervisor;

/// Background task that monitors Grove health via the supervisor.
pub mod MonitorGroveHealthTask {
    use super::*;

    /// Runs the Grove health monitoring task.
    pub fn Fn() -> impl FnOnce() -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send>> {
        || Box::pin(async {
            let mut Interval = tokio::time::interval(Duration::from_secs(10));

            loop {
                Interval.tick().await;

                if let Some(Snapshot) = Supervisor::Snapshot("grove") {
                    // Log health status periodically
                    crate::dev_log!(
                        "grove",
                        "[GroveHealth] Phase: {:?}, PID: {}, Restarts: {}",
                        Snapshot.Phase,
                        Snapshot.PID,
                        Snapshot.Restart_Attempts
                    );

                    if matches!(
                        Snapshot.Phase,
                        Supervisor::Phase::Crashed | Supervisor::Phase::Stopped
                    ) {
                        // Health issue already recorded by event sink
                        crate::dev_log!(
                            "grove",
                            "[GroveHealth] Grove in terminal phase: {:?}",
                            Snapshot.Phase
                        );
                    }
                } else {
                    crate::dev_log!("grove", "[GroveHealth] No supervisor entry for Grove");
                }
            }
        })
    }
}

/// Initializes the Grove health monitor.
pub fn Init() {
    crate::ProcessManagement::GroveManagement::State::InitGroveHealth();
}
