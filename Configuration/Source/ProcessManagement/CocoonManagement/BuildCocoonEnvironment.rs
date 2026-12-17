//! # Mountain::ProcessManagement::CocoonManagement::BuildCocoonEnvironment
//!
//! ## What this is
//!
//! Builds the Cocoon subprocess environment map: VS Code pipe/verbose logging,
//! `VSCODE_PARENT_PID`, `CocoonSessionId`, gRPC ports, optional WebSocket
//! port/secret (only when `TierWebSocket` ≠ `Disabled`), `PATH`/`HOME`,
//! `Product*`/`Tier*`/`Network*` prefixes, the `LandEnvironmentAllowList` and
//! `NODE_ENV`/`TAURI_ENV_DEBUG`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: unset variables are simply omitted.

use std::collections::HashMap;

pub(crate) fn Fn() -> HashMap<String, String> {
	const LandEnvironmentAllowList:&[&str] = &[
		"Authorize",
		"Beam",
		"Report",
		"Brand",
		"Replay",
		"Ask",
		"Throttle",
		"Buffer",
		"Batch",
		"Cap",
		"Capture",
		"Pipe",
		"Emit",
		"Pick",
		"Require",
		"Lodge",
		"Extend",
		"Probe",
		"Ship",
		"Wire",
		"Install",
		"Mute",
		"Skip",
		"Spawn",
		"Render",
		"Walk",
		"Trace",
		"Record",
		"Profile",
		"Diagnose",
		"Resolve",
		"Open",
		"Warn",
		"Catch",
		"Source",
		"Track",
		"Defer",
		"Boot",
		"Pack",
		"DebugServer",
		"DebugServerPortMountain",
		"DebugServerPortCocoon",
	];

	let mut Environment = HashMap::new();

	Environment.insert("VSCODE_PIPE_LOGGING".into(), "true".into());

	Environment.insert("VSCODE_VERBOSE_LOGGING".into(), "true".into());

	Environment
		.insert("VSCODE_PARENT_PID".into(), std::process::id().to_string());

	// Same value as `telemetryInfo.sessionID` in the init payloads so
	// Cocoon's `vscode.env.sessionID` fallback chain resolves to Mountain's
	// session identity even before the extension-host handshake lands.
	Environment.insert(
		"CocoonSessionId".into(),
		crate::ProcessManagement::InitializationData::SessionID().to_string(),
	);

	Environment.insert(
		"MOUNTAIN_GRPC_PORT".into(),
		super::MountainGRPCPort.to_string(),
	);

	Environment
		.insert("COCOON_GRPC_PORT".into(), super::CocoonGRPCPort.to_string());

	// B7-S6: WebSocket transport config. Only pass port+secret to Cocoon
	// when TierWebSocket is not Disabled - otherwise Cocoon starts the WS
	// server unconditionally and Sky tries to connect, causing CSP errors.
	// Runtime env wins for dev overrides; the compile-time value baked
	// from `.env.Land` by build.rs is the fallback (same pattern as
	// TierCommandEventBroadcast in mod.rs) - reading only the process env
	// silently disabled WS for every launch that did not re-export
	// TierWebSocket in the shell.
	let TierWS = std::env::var("TierWebSocket")
		.unwrap_or_else(|_| env!("TierWebSocket", "Disabled").to_string());

	if TierWS != "Disabled" {
		super::InitializeWsConfig();

		let WSPort = super::WSPort();

		if WSPort > 0 {
			Environment.insert("COCOON_WS_PORT".into(), WSPort.to_string());

			Environment.insert("COCOON_WS_SECRET".into(), super::WSSecretHex());
		}
	}

	for Key in ["PATH", "HOME"] {
		match std::env::var(Key) {
			Ok(V) => {
				Environment.insert(Key.into(), V);
			},

			Err(_) => {},
		}
	}

	for (Key, Value) in std::env::vars() {
		if Key.starts_with("Product")
			|| Key.starts_with("Tier")
			|| Key.starts_with("Network")
			|| LandEnvironmentAllowList.contains(&Key.as_str())
		{
			Environment.insert(Key, Value);
		}
	}

	for Key in ["NODE_ENV", "TAURI_ENV_DEBUG"] {
		match std::env::var(Key) {
			Ok(V) => {
				Environment.insert(Key.into(), V);
			},

			Err(_) => {},
		}
	}

	Environment
}
