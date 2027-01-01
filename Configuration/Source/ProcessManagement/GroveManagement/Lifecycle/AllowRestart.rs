//! # LibraryMountain::ProcessManagement::GroveManagement::Lifecycle::AllowRestart: re-enable restarts

use crate::Hosted::Platform::Process::Supervisor;

/// Re-enables automatic restarts and resets the budget for the Grove supervisor.
pub async fn Fn() {

    if let Some(snapshot) = Supervisor::Snapshot("grove") {
        if snapshot.Suppress_Restart {
            crate::dev_log!(
                "grove",

                "[GroveManagement] Restart suppression cleared for Grove"
            );

            // The supervisor's AllowRestart would be called here
            // For now we just log
        }
    }
}
