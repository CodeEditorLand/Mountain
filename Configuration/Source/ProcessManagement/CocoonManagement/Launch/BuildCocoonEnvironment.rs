//! # LibraryMountain::ProcessManagement::CocoonManagement::Launch::BuildCocoonEnvironment: Cocoon subprocess environment map
//!
//! ## Contract
//!
//! - `Fn() -> HashMap<String, String>`: builds the Cocoon child environment:
//!   pipe/verbose logging, `VSCODE_PARENT_PID`, `CocoonSessionId`, gRPC ports,
//!   a deterministic `LAND_EXTHOST_SOCKET` (named pipe on Windows, temp-dir
//!   socket on Unix) with `LAND_EXTHOST_TRANSPORT=Pipe`, optional
//!   `COCOON_WS_PORT`/`COCOON_WS_SECRET` when `TierWebSocket` is not
//!   `Disabled`, `PATH`/`HOME`, `Product*`/`Tier*`/`Network*` and allowlisted
//!   variables (including the locale chain `VSCODE_NLS_CONFIG`/`VSLANG`/
//!   `LC_ALL`/`LANG` so Cocoon's init-data fallback resolves the same language
//!   as Mountain), plus `NODE_ENV`/`TAURI_ENV_DEBUG`.
//! - `MUST` forward the Windows system variables (`SystemRoot`, `USERPROFILE`,
//!   `APPDATA`, `LOCALAPPDATA`, `TEMP`/`TMP`, `COMSPEC`, `PATHEXT`, Program
//!   Files roots) that `env_clear()` removes, and map `USERPROFILE` to `HOME`
//!   when `HOME` is unset.
//! - `MUST NOT` pass `COCOON_WS_PORT`/`COCOON_WS_SECRET` when `TierWebSocket`
//!   is `Disabled` or the picked port is `0`.
//! - The forwarded `Trace`/`Record` key spellings come from
//!   `Common::Probe::Diagnostics::Trace`; the allowlist never re-types them.
//!
//! ## Limits
//!
//! - Unset environment variables are omitted rather than replaced with empty
//!   values.
//! - Does not guarantee `COCOON_WS_PORT` is non-zero when port picking fails.
//! - Unix `LAND_EXTHOST_SOCKET` length is bounded by `temp_dir()` plus the
//!   session key; a deeply nested temp dir can exceed the OS socket-path cap.

use std::collections::HashMap;

use Common::Probe::Diagnostics::Trace::{Variable_Record, Variable_Trace};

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
		Variable_Trace::Const,
		Variable_Record::Const,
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
		"VSCODE_NLS_CONFIG",
		"VSLANG",
		"LC_ALL",
		"LANG",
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
		crate::ProcessManagement::InitializationData::Identity::SessionID::Fn()
			.to_string(),
	);

	// Deterministic extension-host IPC endpoint shared with Cocoon. The
	// session stamp follows the log-dir convention and the short session
	// prefix keeps concurrent sessions apart, so `Protocol/Socket.ts` listens
	// on this exact path instead of generating a random UUID. Mountain passes
	// no inherited fd or stdio framing, so pin the transport to `Pipe`
	// (`Listen`), the mapping the Sidecar route's `TauriIPC` already uses.
	let SessionStamp = crate::IPC::DevLog::SessionTimestamp::Fn();

	let SessionPrefix:String =
		crate::ProcessManagement::InitializationData::Identity::SessionID::Fn()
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
		super::super::Contract::MountainGRPCPort::Const.to_string(),
	);

	Environment
		.insert(
			"COCOON_GRPC_PORT".into(),
			super::super::Contract::CocoonGRPCPort::Const.to_string(),
		);

	// Per-session Vine gRPC shared secret, inherited from Mountain's
	// SessionToken so sidecar clients can authenticate to the Vine server.
	Environment.insert(
		Vine::Security::Env::AuthTokenEnv::Const.into(),
		Vine::Security::Token::SessionToken::Fn().to_string(),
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
		super::super::WebSocket::InitializeWsConfig::Fn();

		let WSPort = super::super::WebSocket::WSPort::Fn();

		if WSPort > 0 {
			Environment.insert("COCOON_WS_PORT".into(), WSPort.to_string());

			Environment.insert(
				"COCOON_WS_SECRET".into(),
				super::super::WebSocket::WSSecretHex::Fn(),
			);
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

	// The child is spawned with `env_clear()`, so Windows system variables the
	// loader and Node rely on must be forwarded explicitly: `SystemRoot` for
	// the Win32 loader/TLS, `USERPROFILE`/`APPDATA`/`LOCALAPPDATA` for Node's
	// home and app-data resolution, `TEMP`/`TMP` for `os.tmpdir()`,
	// `COMSPEC`/`PATHEXT` for shell and executable lookup, and the Program
	// Files roots for tool discovery. POSIX children keep the same minimal map
	// as before.
	#[cfg(windows)]
	for Key in [
		"SystemRoot",
		"WINDIR",
		"USERPROFILE",
		"APPDATA",
		"LOCALAPPDATA",
		"TEMP",
		"TMP",
		"COMSPEC",
		"PATHEXT",
		"PROGRAMFILES",
		"PROGRAMFILES(X86)",
		"PROGRAMDATA",
		"HOMEDRIVE",
		"HOMEPATH",
	] {
		if let Ok(Value) = std::env::var(Key) {
			Environment.entry(Key.to_string()).or_insert(Value);
		}
	}

	// Node's `os.homedir()` reads `USERPROFILE` on Windows and `HOME`
	// elsewhere; expose `HOME` when the platform names it differently so code
	// that reads `HOME` resolves the same directory as Mountain.
	#[cfg(windows)]
	if !Environment.contains_key("HOME") {
		if let Ok(Profile) = std::env::var("USERPROFILE") {
			Environment.insert("HOME".into(), Profile);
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
