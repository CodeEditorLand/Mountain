//! # LibraryMountain::Binary::Service::AirStart::Start: Air daemon sidecar startup
//!
//! ## Contract
//!
//! - `Fn(<ApplicationHandle>, <Environment>) -> Result<(), String>`: resolves
//!   the Air binary, spawns it detached and connects via Vine as air-main.
//! - MUST return Ok(()) on every failure path.
//!
//! ## Limits
//!
//! - Air is non-essential; the workbench runs without it.

/// Spawns and connects to the Air daemon sidecar.
///
/// Spawn is gated on the `AirIntegration` Cargo feature and the `Spawn` env
/// var (`0` or `false` disables it). Returns `Ok(())` regardless of outcome;
/// Air is non-essential and Mountain degrades when it is unavailable.
pub async fn Fn(
	_ApplicationHandle:&AppHandle,

	_Environment:&Arc<MountainEnvironment>,
) -> Result<(), String> {

	// `Spawn=0|false` disables sidecar spawn for tests and the
	// smallest-shippable-surface Mountain-only profile.
	if matches!(
		Hosted::Environment::Read::String("Spawn").as_deref(),

		Some("0") | Some("false")
	) {
		dev_log!("grpc", "[AirStart] Skipping Air spawn (Spawn=false)");

		return Ok(());
	}

	#[cfg(feature = "AirIntegration")]
	{
		super::LaunchAndConnectAir::Fn(
			_ApplicationHandle.clone(),

			_Environment.clone(),
		)
		.await
	}

	#[cfg(not(feature = "AirIntegration"))]
	{
		dev_log!(
			"grpc",

			"[AirStart] AirIntegration feature disabled; skipping spawn \
			 (workbench runs without Air)"
		);

		Ok(())
	}
}

use std::sync::Arc;

use tauri::AppHandle;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};
