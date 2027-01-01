//! # LibraryMountain::IPC::WindServiceHandlers::Native::Terminal::LocalPTY::LocalPTYCreateProcess: id-only reply
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: calls
//!   `TerminalCreate` with `waitForStart: true` injected into the options
//!   object and returns its `id` as a bare JSON number.
//! - `NormalizeCreateArguments` folds the workbench positional arguments into
//!   that options object: `cwd`, `cols`, `rows` and the merged `env`
//!   (inherited workbench environment plus `shellLaunchConfig.env`), plus the
//!   workbench launch options (`Arguments[7]`) shell-integration settings:
//!   `shellIntegration.nonce` becomes `shellIntegrationNonce` (the stock
//!   renderer's `ShellIntegrationAddon` compares OSC 633 reports against the
//!   same nonce) and `shellIntegration.enabled` becomes
//!   `shellIntegrationEnabled` so the provider skips script injection when the
//!   user disabled shell integration.
//! - `MUST` set `waitForStart: true` so the provider buffers PTY output until
//!   `localPty:start` replays it, after the workbench has registered the PTY.
//! - Refuses a response without a positive id when `id` is absent or not a
//!   positive integer (mechanism: `Result` via `Err(format!(...))`).
//! - Refuses create failures by propagating the `TerminalCreate` error
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not spawn a terminal itself; it delegates to `TerminalCreate`.
//! - Does not repair or retry a missing id; it surfaces an error instead.

/// Creates a terminal and returns only its positive integer id.
///
/// # Errors
///
/// Returns `Err` when `TerminalCreate` fails or its response has no positive
/// id.
pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	mut Arguments:Vec<Value>,
) -> Result<Value, String> {

	// The workbench inserts the `LocalPTY` into `_ptys` only after this RPC
	// resolves, so PTY output emitted before `localPty:start` would be dropped
	// by its `onProcessData` handler (`_ptys.get(id)?.handleData(...)`). Ask
	// the provider to buffer output until `Local_PTY_Start` replays it.
	NormalizeCreateArguments(&mut Arguments);

	match TerminalCreate(RunTime, Arguments).await {
		Ok(Response) => {
			match M!(Response |> Key("id") |> Numbered) {
				Some(TerminalID) if TerminalID > 0 => {
					Ok(serde_json::json!(TerminalID))
				},

				Some(_) | None => {
					// Defensive: if `CreateTerminal` returned without a usable
					// id (shape drift or
					// `GetNextTerminalIdentifier` regression),
					// surface an error so the workbench binds `LocalPTY(0,
					// ...)` and every subsequent `_proxy.input(0, data)` fails
					// loudly.
					dev_log!(
						"terminal",

						"error: [localPty:createProcess] CreateTerminal \
						 returned no usable id; response={:?}",
						Response
					);

					Err(format!(
						"localPty:createProcess: CreateTerminal returned no \
						 terminal id (response={})",
						Response
					))
				},
			}
		},

		Err(Error) => Err(Error),
	}
}

/// Merges the workbench's positional `localPty:createProcess` arguments into
/// the options object `TerminalStateDTO::Create` reads.
///
/// The workbench sends:
/// `[shellLaunchConfig, cwd, cols, rows, unicodeVersion, env, executableEnv,
/// options, shouldPersist, workspaceId, workspaceName]`. `shellLaunchConfig`
/// carries `executable`/`args` (translated by the provider) and may carry its
/// own `cwd`/`env`; `cwd` and `env` are otherwise separate positional
/// arguments. This handler folds them into the options object so task
/// terminals get their working directory and environment.
fn NormalizeCreateArguments(Arguments:&mut Vec<Value>) {

	let CWDArgument = Arguments
		.get(1)
		.and_then(Value::as_str)
		.filter(|Text| !Text.is_empty())
		.map(str::to_string);

	let EnvironmentArgument =
		Arguments.get(5).and_then(Value::as_object).cloned();

	let ColumnsArgument = Arguments.get(2).and_then(Value::as_u64);

	let RowsArgument = Arguments.get(3).and_then(Value::as_u64);

	let WorkbenchOptions =
		Arguments.get(7).and_then(Value::as_object).cloned();

	let Some(Value::Object(Options)) = Arguments.get_mut(0) else {
		return;
	};

	let HasCWD = Options
		.get("cwd")
		.and_then(Value::as_str)
		.map(|Text| !Text.is_empty())
		.unwrap_or(false);

	if !HasCWD {
		if let Some(CWD) = CWDArgument {
			Options.insert("cwd".to_string(), Value::String(CWD));
		}
	}

	if !Options.contains_key("cols") {
		if let Some(Columns) = ColumnsArgument {
			Options.insert("cols".to_string(), Value::from(Columns));
		}
	}

	if !Options.contains_key("rows") {
		if let Some(Rows) = RowsArgument {
			Options.insert("rows".to_string(), Value::from(Rows));
		}
	}

	let mut MergedEnvironment = serde_json::Map::new();

	if let Some(Base) = EnvironmentArgument {
		for (Key, Raw) in Base {
			InsertEnvironmentEntry(&mut MergedEnvironment, Key, Raw);
		}
	}

	if let Some(Value::Object(Local)) = Options.get("env").cloned() {
		for (Key, Raw) in Local {
			InsertEnvironmentEntry(&mut MergedEnvironment, Key, Raw);
		}
	}

	if !MergedEnvironment.is_empty() {
		Options.insert("env".to_string(), Value::Object(MergedEnvironment));
	}

	if let Some(ShellIntegration) = WorkbenchOptions
		.as_ref()
		.and_then(|Workbench| Workbench.get("shellIntegration"))
		.and_then(Value::as_object)

	{
		if let Some(Nonce) = ShellIntegration
			.get("nonce")
			.and_then(Value::as_str)
			.filter(|Text| !Text.is_empty())

		{
			Options.insert(
				"shellIntegrationNonce".to_string(),

				Value::String(Nonce.to_string()),
			);
		}

		if let Some(Enabled) =
			ShellIntegration.get("enabled").and_then(Value::as_bool)

		{
			Options.insert(
				"shellIntegrationEnabled".to_string(),

				Value::Bool(Enabled),
			);
		}
	}

	Options.insert("waitForStart".to_string(), Value::Bool(true));
}

/// Normalizes one environment value and stores it under `Key`. On Windows
/// environment names are case-insensitive, so an existing entry that differs
/// only by ASCII case (`Path` vs `PATH`) is removed first; otherwise both
/// spellings would survive into `Options.env` and reach the PTY spawn as two
/// conflicting values for one variable.
fn InsertEnvironmentEntry(
	Environment:&mut serde_json::Map<String, Value>,

	Key:String,

	Raw:Value,
) {

	if Hosted::Platform::Is_Windows::Const {
		Environment.retain(|Existing, _| !Existing.eq_ignore_ascii_case(&Key));
	}

	Environment.insert(
		Key,

		match Raw {
			Value::String(Text) => Value::String(Text),

			Value::Null => Value::Null,

			Other => Value::String(Other.to_string()),
		},
	);
}

use std::sync::Arc;

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::Native::Terminal::Session::TerminalCreate::Fn as TerminalCreate,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
};

#[cfg(test)]
mod NormalizeCreateArgumentsTests {
	use serde_json::{Value, json};

	use super::NormalizeCreateArguments;

	fn PathKeyCount(Environment:&serde_json::Map<String, Value>) -> usize {
		Environment
			.keys()
			.filter(|Key| Key.eq_ignore_ascii_case("path"))
			.count()
	}

	#[test]
	fn NormalizeCreateArgumentsCollapsesCaseVariantEnvironmentKeysOnWindows() {
		let mut Arguments = vec![
			json!({ "shellPath": "powershell.exe" }),

			json!(""),

			json!(80),

			json!(24),

			json!(1),

			json!({
				"PATH": "C:\\Windows\\System32;C:\\Windows;C:\\Windows\\System32\\Wbem",
				"Path": "C:\\WINDOWS\\System32\\WindowsPowerShell\\v1.0;C:\\Windows\\System32",
				"TERM_PROGRAM": "vscode"
			}),
		];

		NormalizeCreateArguments(&mut Arguments);

		let Environment = Arguments[0]
			.get("env")
			.and_then(Value::as_object)
			.expect("normalized env");

		if Hosted::Platform::Is_Windows::Const {
			assert_eq!(PathKeyCount(Environment), 1);

			assert_eq!(Environment.len(), 2);

			assert_eq!(
				Environment.get("TERM_PROGRAM").and_then(Value::as_str),

				Some("vscode")
			);
		} else {
			assert_eq!(PathKeyCount(Environment), 2);

			assert_eq!(Environment.len(), 3);
		}
	}

	#[test]
	fn NormalizeCreateArgumentsAppliesLaunchEnvironmentCaseInsensitivelyOnWindows()

	 {
		let mut Arguments = vec![
			json!({
				"shellPath": "powershell.exe",
				"env": { "PATH": "C:\\override" }
			}),

			json!(""),

			json!(80),

			json!(24),

			json!(1),

			json!({ "Path": "C:\\inherited" }),
		];

		NormalizeCreateArguments(&mut Arguments);

		let Environment = Arguments[0]
			.get("env")
			.and_then(Value::as_object)
			.expect("normalized env");

		if Hosted::Platform::Is_Windows::Const {
			assert_eq!(PathKeyCount(Environment), 1);

			assert_eq!(
				Environment.get("PATH").and_then(Value::as_str),

				Some("C:\\override")
			);

			assert_eq!(Environment.get("Path"), None);
		} else {
			assert_eq!(PathKeyCount(Environment), 2);
		}
	}

	#[test]
	fn NormalizeCreateArgumentsPropagatesWorkbenchShellIntegrationOptions() {
		let mut Arguments = vec![
			json!({ "shellPath": "powershell.exe" }),

			json!(""),

			json!(80),

			json!(24),

			json!(1),

			json!({}),

			json!({}),

			json!({
				"shellIntegration": {
					"enabled": false,
					"nonce": "nonce-from-workbench"
				}
			}),
		];

		NormalizeCreateArguments(&mut Arguments);

		let Options = Arguments[0]
			.as_object()
			.expect("normalized options");

		assert_eq!(
			Options.get("shellIntegrationNonce").and_then(Value::as_str),

			Some("nonce-from-workbench")
		);

		assert_eq!(
			Options
				.get("shellIntegrationEnabled")
				.and_then(Value::as_bool),

			Some(false)
		);

		assert_eq!(
			Options.get("waitForStart").and_then(Value::as_bool),

			Some(true)
		);
	}

	#[test]
	fn NormalizeCreateArgumentsSkipsEmptyWorkbenchNonce() {
		let mut Arguments = vec![
			json!({ "shellPath": "bash" }),

			json!(""),

			json!(80),

			json!(24),

			json!(1),

			json!({}),

			json!({}),

			json!({ "shellIntegration": { "nonce": "" } }),
		];

		NormalizeCreateArguments(&mut Arguments);

		let Options = Arguments[0]
			.as_object()
			.expect("normalized options");

		assert_eq!(Options.get("shellIntegrationNonce"), None);
	}
}
