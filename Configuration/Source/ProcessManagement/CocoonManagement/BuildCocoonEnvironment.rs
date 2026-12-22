//! # Mountain::ProcessManagement::CocoonManagement::BuildCocoonEnvironment: Cocoon subprocess environment map
//!
//! ## Contract
//!
//! - `Fn() -> HashMap<String, String>`: builds the Cocoon child environment:
//!   pipe/verbose logging, `VSCODE_PARENT_PID`, `CocoonSessionId`, gRPC ports,
//!   a deterministic `LAND_EXTHOST_SOCKET` (named pipe on Windows, temp-dir
//!   socket on Unix) with `LAND_EXTHOST_TRANSPORT=Pipe`, optional
//!   `COCOON_WS_PORT`/`COCOON_WS_SECRET` when `TierWebSocket` is not
//!   `Disabled`, `PATH`/`HOME`, `Product*`/`Tier*`/`Network*` and allowlisted
//!   variables, plus `NODE_ENV`/`TAURI_ENV_DEBUG`.
//! - `MUST NOT` pass `COCOON_WS_PORT`/`COCOON_WS_SECRET` when `TierWebSocket`
//!   is `Disabled` or the picked port is `0`.
//! - The forwarded `Trace`/`Record` key spellings come from
//!   `Common::Probe::Diagnostics`; the allowlist never re-types them.
//!
//! ## Limits
//!
//! - Unset environment variables are omitted rather than replaced with empty
//!   values.
//! - Does not guarantee `COCOON_WS_PORT` is non-zero when port picking fails.
//! - Unix `LAND_EXTHOST_SOCKET` length is bounded by `temp_dir()` plus the
//!   session key; a deeply nested temp dir can exceed the OS socket-path cap.

use std::collections::HashMap;

use Common::Probe::Diagnostics;

/// Builds and returns the environment map passed to the Cocoon child process.
pub(crate) fn Fn() -> HashMap<String, String> {
	// Exact-name environment variables forwarded to Cocoon besides prefix
	// matches.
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
		Diagnostics::Variable_Trace,
		Diagnostics::Variable_Record,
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

	// Deterministic extension-host IPC endpoint shared with Cocoon. The
	// session stamp follows the log-dir convention and the short session
	// prefix keeps concurrent sessions apart, so `Protocol/Socket.ts` listens
	// on this exact path instead of generating a random UUID. Mountain passes
	// no inherited fd or stdio framing, so pin the transport to `Pipe`
	// (`Listen`), the mapping the Sidecar route's `TauriIPC` already uses.
	let SessionStamp = crate::IPC::DevLog::SessionTimestamp::Fn();

	let SessionPrefix:String =
		crate::ProcessManagement::InitializationData::SessionID()
			.chars()
			.take(8)
			.collect();

	let SocketName = format!("land-exthost-{}-{}", SessionStamp, SessionPrefix);

	let SocketPath = if cfg!(windows) {
		format!("\\\\.\\pipe\\{}", SocketName)
	} else {
		std::env::temp_dir()
			.join(format!("{}.sock", SocketName))
			.to_string_lossy()
			.into_owned()
	};

	Environment.insert("LAND_EXTHOST_SOCKET".into(), SocketPath);

	Environment.insert("LAND_EXTHOST_TRANSPORT".into(), "Pipe".into());

	Environment.insert(
		"MOUNTAIN_GRPC_PORT".into(),
		super::MountainGRPCPort.to_string(),
	);

	Environment
		.insert("COCOON_GRPC_PORT".into(), super::CocoonGRPCPort.to_string());

	// Per-session Vine gRPC shared secret, inherited from Mountain's
	// SessionToken so sidecar clients can authenticate to the Vine server.
	Environment.insert(
		Vine::Security::AuthTokenEnv.into(),
		Vine::Security::SessionToken().to_string(),
	);

	// WebSocket transport config. Only pass port and secret to Cocoon when
	// TierWebSocket is not Disabled; otherwise Cocoon starts the WS server
	// and Sky tries to connect, causing CSP errors. Runtime env wins for dev
	// overrides; the compile-time value baked from `.env.Land` is the
	// fallback.

	if std::env::var("TierWebSocket")
		.unwrap_or_else(|_| env!("TierWebSocket", "Disabled").to_string())
		!= "Disabled"
	{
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
