//! # LibraryMountain::ProcessManagement::CocoonManagement::Lifecycle::InitializeCocoon: start the sidecar
//!
//! ## Contract
//!
//! - `Fn(<ApplicationHandle>, <Environment>) -> Result<(),
//!   Error_Common::Enum>`: skips spawning on `Spawn=0|false` or a gated-off
//!   build, otherwise launches the sidecar through
//!   `Launch::LaunchAndManageCocoonSideCar::Fn`.
//!
//! ## Limits
//!
//! - Does not guarantee the child is healthy after launch; the supervisor actor
//!   owns crash detection.

/// Initializes the Cocoon sidecar manager unless spawning is disabled.
///
/// Skips with `Ok(())` when `Spawn` is `0` or `false`, and when the
/// `ExtensionHostCocoon` feature is off; otherwise delegates to
/// `LaunchAndManageCocoonSideCar::Fn`. Cocoon hosts the VS Code extension host;
/// Grove hosts native/Rust extensions.
///
/// # Errors
///
/// Propagates `FileSystemNotFound` when the Cocoon bundle is missing and
/// `IPCError` when spawning or handshaking fails.
pub async fn Fn(
	ApplicationHandle:&AppHandle,

	Environment:&Arc<MountainEnvironment>,
) -> Result<(), Error_Common::ErrorCommon> {

	dev_log!(
		"cocoon",

		"[CocoonManagement] Initializing Cocoon sidecar manager..."
	);

	// Skipping spawn (`Spawn=false` profiles) leaves extension-related IPC
	// returning the empty-state envelope; the workbench loads with no
	// extension activation.
	if matches!(
		Hosted::Environment::Read::String("Spawn").as_deref(),

		Some("0") | Some("false")
	) {
		dev_log!("cocoon", "[CocoonManagement] Skipping spawn (Spawn=false)");

		return Ok(());
	}

	#[cfg(feature = "ExtensionHostCocoon")]
	{
		// An explicit launch (startup or starter kill/relaunch) re-enables
		// automatic restarts; a shutdown/close suppression from a previous
		// session must not leak into the new host.
		super::AllowRestart::Fn().await;

		super::super::super::Launch::LaunchAndManageCocoonSideCar::Fn(
			ApplicationHandle.clone(),

			Environment.clone(),
		)
		.await
	}

	#[cfg(not(feature = "ExtensionHostCocoon"))]
	{
		dev_log!(
			"cocoon",

			"[CocoonManagement] Cocoon spawn gated off \
			 (feature=ExtensionHostCocoon disabled)."
		);

		Ok(())
	}
}

use std::sync::Arc;

use Common::Error::Common as Error_Common;

use tauri::AppHandle;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};
