//! # LibraryMountain::ProcessManagement::GroveManagement::Launch::SpawnRestartHandler: spawns the Grove restart handler and returns its scheduler sender

use std::sync::Arc;

use tokio::sync::mpsc;
use tauri::AppHandle;

use crate::Environment::MountainEnvironment::MountainEnvironment;

/// Spawns the restart handler for Grove.
///
/// Returns a sender that the event sink uses to schedule restarts.
pub async fn Fn(
	ApplicationHandle: &AppHandle,

	Environment: &Arc<MountainEnvironment>,
) -> mpsc::Sender<u64> {
	let (Tx, mut Rx) = mpsc::channel::<u64>(8);

	let ApplicationHandle = ApplicationHandle.clone();

	let Environment = Arc::clone(Environment);

	crate::Hosted::Execution::Spawn::Owned(
        crate::Hosted::Execution::Lane::ExecutionLane::Background,

        async move {
            while let Some(BackoffSecs) = Rx.recv().await {
                crate::dev_log!(
                    "grove",

                    "[GroveManagement] Restart handler: waiting {}s before restart",

                    BackoffSecs
                );

                tokio::time::sleep(tokio::time::Duration::from_secs(BackoffSecs)).await;

                crate::dev_log!("grove", "[GroveManagement] Restart handler: restarting Grove");

                // Re-initialize Grove through the lifecycle
                if let Err(Error) = crate::ProcessManagement::GroveManagement::Lifecycle::InitializeGrove::Fn(
                    &ApplicationHandle,

                    &Environment,
                )
                .await
                {
                    crate::dev_log!(
                        "grove",

                        "error: [GroveManagement] Restart failed: {}",

                        Error
                    );
                }
            }
        },
    ).expect("Hosted::Execution spawn requires a Tokio runtime");

	Tx
}
