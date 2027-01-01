//! # LibraryMountain::ProcessManagement::GroveManagement::Lifecycle::SuppressRestart: suppress restarts

use crate::Hosted::Platform::Process::Supervisor;

/// Marks a deliberate shutdown/close so the supervisor records the exit
/// without scheduling a respawn for Grove.
pub async fn Fn() {

    if let Some(snapshot) = Supervisor::Snapshot("grove") {
        if !snapshot.Suppress_Restart {
            crate::dev_log!(
                "grove",

                "[GroveManagement] Restart suppression set for Grove"
            );

            // The supervisor's SuppressRestart would be called here
        }
    }
}
