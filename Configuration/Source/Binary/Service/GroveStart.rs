//! # LibraryMountain::Binary::Service::GroveStart: Grove sidecar startup
//!
//! ## Contract
//!
//! - `Fn(<ApplicationHandle>, <Environment>) -> Result<(), String>`:
//!   initialises and starts the Grove sidecar via `InitializeGrove`.
//! - `MUST` return `Ok(())` when `InitializeGrove` fails: the error is logged
//!   as a warning and the workbench continues in degraded mode (mechanism:
//!   `match` arm returns `Ok(())`).
//!
//! ## Limits
//!
//! - Does not retry a failed start; `ProcessManagement::GroveManagement` owns
//!   the launch sequence.
//! - Never returns `Err`; the `Result` return type is kept for callers.

/// Starts the Grove extension-host sidecar.
///
/// Returns `Ok(())` on both success and failure; a failure is logged as a
/// warning and the workbench continues in degraded mode.
pub async fn Fn(
    ApplicationHandle:&tauri::AppHandle,

    Environment:&std::sync::Arc<MountainEnvironment>,
) -> Result<(), String> {

    match InitializeGrove(ApplicationHandle, Environment).await {
        Ok(()) => {
            crate::dev_log!(
                "grove",

                "[Grove] [Start] Grove sidecar started successfully."
            );

            Ok(())
        },

        Err(e) => {
            crate::dev_log!(
                "grove",

                "warn: [Grove] [Start] Grove unavailable (degraded mode): {}",

                e
            );

            Ok(()) // Graceful degradation - workbench works without Grove
        },
    }
}

use crate::{
    Environment::MountainEnvironment::MountainEnvironment,
    ProcessManagement::GroveManagement::Lifecycle::InitializeGrove::Fn as InitializeGrove,
    dev_log,
};
