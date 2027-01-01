//! # LibraryMountain::ProcessManagement::GroveManagement::Lifecycle::InitializeGrove: start the Grove sidecar
//!
//! ## Contract
//!
//! - `Fn(<ApplicationHandle>, <Environment>) -> Result<(),
//!   Error_Common::Enum>`: skips spawning on `Spawn=0|false` or a gated-off
//!   build, otherwise launches the sidecar through
//!   `Launch::LaunchAndManageGroveSideCar::Fn`.
//!
//! ## Limits
//!
//! - Does not guarantee the child is healthy after launch; the supervisor actor
//!   owns crash detection.

/// Initializes the Grove sidecar manager unless spawning is disabled.
///
/// Skips with `Ok(())` when `Spawn` is `0` or `false`, and when the
/// `ExtensionHostGrove` feature is off; otherwise delegates to
/// `LaunchAndManageGroveSideCar::Fn`. Grove hosts native/Rust/WASM extensions.
///
/// # Errors
///
/// Propagates `FileSystemNotFound` when the Grove binary is missing and
/// `IPCError` when spawning or handshaking fails.
pub async fn Fn(
    ApplicationHandle: &tauri::AppHandle,

    Environment: &std::sync::Arc<crate::Environment::MountainEnvironment::MountainEnvironment>,
) -> Result<(), crate::Environment::Common::Error::Common::ErrorCommon> {

    crate::dev_log!(
        "grove",

        "[GroveManagement] Initializing Grove sidecar manager..."
    );

    // Skipping spawn (Spawn=false profiles) leaves extension-related IPC
    // returning the empty-state envelope; the workbench loads with no
    // extension activation.
    if matches!(
        crate::Hosted::Environment::Read::String("Spawn").as_deref(),

        Some("0") | Some("false")
    ) {
        crate::dev_log!("grove", "[GroveManagement] Skipping spawn (Spawn=false)");

        return Ok(());
    }

    #[cfg(feature = "ExtensionHostGrove")]
    {
        // An explicit launch (startup or starter kill/relaunch) re-enables
        // automatic restarts; a shutdown/close suppression from a previous
        // session must not leak into the new host.
        super::AllowRestart::Fn().await;

        super::super::Launch::LaunchAndManageGroveSideCar::Fn(
            ApplicationHandle.clone(),

            Environment.clone(),
        )
        .await
    }

    #[cfg(not(feature = "ExtensionHostGrove"))]
    {
        crate::dev_log!(
            "grove",

            "[GroveManagement] Grove spawn gated off (feature=ExtensionHostGrove disabled)."
        );

        Ok(())
    }
}

use std::sync::Arc;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};
