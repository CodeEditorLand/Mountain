//! # LibraryMountain::ProcessManagement::ServerManagement::Endpoint::Args: server command-line
//!
//! ## Contract
//!
//! - `Fn(Port, DataDir) -> Vec<String>`: vanilla server command-line arguments.
//! - `Is_Enabled(Value) -> bool`: whether one environment value opts into the
//!   upstream workbench smoke-test driver, through `Hosted::Text::Truthy`
//!   (`1`, `true`, `yes`, `on`, `enabled`; trimmed, ASCII case-insensitive).
//! - `With_Smoke_Test_Driver(Port, DataDir, Smoke_Test_Driver) -> Vec<String>`:
//!   the same fixed flag order, with `--enable-smoke-test-driver` appended
//!   when `Smoke_Test_Driver` is true.
//! - `Fn` appends `--enable-smoke-test-driver` when the inherited environment
//!   carries a truthy `Smoke` or `VSCODE_SMOKE_TEST_DRIVER` value. The
//!   upstream server (`serverEnvironmentService.ts`) maps that flag to
//!   `webClientServer.ts`'s `developmentOptions.enableSmokeTestDriver`, which
//!   registers `window.driver` for `playwrightBrowser.ts`; without it a
//!   `Workbench=Server` or `RemoteWeb` package never exposes the driver.
//!
//! ## Limits
//!
//! - Fixed flag order; includes `--without-connection-token` and
//!   `--accept-server-license-terms`.
//! - Reads only the inherited environment; the default (no opt-in) argument
//!   list is unchanged.

/// Whether one environment value opts into the smoke-test driver.
///
/// Delegates to the shared permissive truthiness owner
/// (`Hosted::Text::Truthy`: `1`, `true`, `yes`, `on`, `enabled`).
pub fn Is_Enabled(Value:&str) -> bool { Hosted::Text::Truthy::Fn(Value) }

/// Vanilla server command-line arguments with an explicit driver choice.
pub fn With_Smoke_Test_Driver(
	Port:u16,
	DataDir:&Path,
	Smoke_Test_Driver:bool,
) -> Vec<String> {
	let mut Arguments = vec![
		"--start-server".to_string(),
		"--host".to_string(),
		"127.0.0.1".to_string(),
		"--port".to_string(),
		Port.to_string(),
		"--without-connection-token".to_string(),
		"--accept-server-license-terms".to_string(),
		"--server-data-dir".to_string(),
		DataDir.display().to_string(),
	];

	if Smoke_Test_Driver {
		Arguments.push("--enable-smoke-test-driver".to_string());
	}

	Arguments
}

/// Vanilla server command-line arguments.
pub fn Fn(Port:u16, DataDir:&Path) -> Vec<String> {
	let Smoke_Test_Driver = ["Smoke", "VSCODE_SMOKE_TEST_DRIVER"]
		.iter()
		.any(|Key| {
			std::env::var(Key)
				.map(|Value| Is_Enabled(&Value))
				.unwrap_or(false)
		});

	With_Smoke_Test_Driver(Port, DataDir, Smoke_Test_Driver)
}

use std::path::Path;
