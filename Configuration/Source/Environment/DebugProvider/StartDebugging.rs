//! # Mountain::Environment::DebugProvider::StartDebugging: session start
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <FolderURI>, <Configuration>) -> Result<String,
//!   Error_Common::Enum>`: mints a UUID session id, resolves configuration and
//!   adapter descriptor via Cocoon reverse-RPC (`$resolveDebugConfiguration`,
//!   `$createDebugAdapterDescriptor`, 5 s each), spawns or connects by
//!   descriptor type (`executable`, `server`, `pipeServer`, `implementation`),
//!   registers the session in `DebugState`, notifies Cocoon
//!   `$onDidStartDebugSession` and emits `sky://debug/sessionStart`.
//! - Refuses a missing `type` field (mechanism: `Result` returning
//!   `InvalidArgument`); adapter setup and reverse-RPC errors propagate.
//! - `MUST` register unknown descriptor types without a spawn and log a warning
//!   (mechanism: `match` default arm).
//!
//! ## Limits
//!
//! - Ignores `FolderURI`.
//! - Does not fail when session registration or the start notification fails;
//!   both only log a warning.
//! - `implementation` adapters stay inside Cocoon; `SendCommand` routes their
//!   frames by reverse-RPC.

use std::sync::Arc;

use Common::{
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{DTO::Target, Provider::Trait as _},
};
use serde_json::{Value, json};
use tauri::Emitter;
use url::Url;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};

/// Starts a debug session and returns its generated session id.
///
/// # Errors
///
/// Returns `InvalidArgument` when the configuration has no string `type`, and
/// propagates adapter setup and reverse-RPC errors.
pub(crate) async fn Fn(
	Environment:&MountainEnvironment,

	_FolderURI:Option<Url>,

	Configuration:Value,
) -> Result<String, Error_Common::Enum> {
	let SessionID = uuid::Uuid::new_v4().to_string();

	dev_log!(
		"exthost",
		"[DebugProvider] Starting debug session '{}' with config: {:?}",
		SessionID,
		Configuration
	);

	let IPCProvider:Arc<dyn IPC::Provider::Trait> = Environment.Require();

	let DebugType = M!(Configuration |> Key("type") |> Texted)
		.ok_or_else(|| {
			Error_Common::Enum::InvalidArgument {
				ArgumentName:"Configuration".into(),

				Reason:"Missing 'type' field in debug configuration.".into(),
			}
		})?
		.to_string();

	// Look up the registered debug configuration provider to get the
	// sidecar that handles this debug type. Falls back to "cocoon-main"
	// (the only extension host today; Grove multi-host will need routing).
	let TargetSideCar = Environment
		.ApplicationState
		.Feature
		.Debug
		.GetDebugConfigurationProvider(&DebugType)
		.map(|R| R.SideCarIdentifier.clone())
		.unwrap_or_else(|| "cocoon-main".to_string());

	// 1. Resolve configuration (Reverse-RPC to Cocoon)
	dev_log!(
		"exthost",
		"[DebugProvider] Resolving debug configuration for type '{}'",
		DebugType
	);

	dev_log!("exthost", "[DebugProvider] Resolving debug configuration...");

	let ResolveConfigMethod = format!(
		"{}$resolveDebugConfiguration",
		Target::Enum::ExtHostDebug.GetTargetPrefix()
	);

	let ResolvedConfig = IPCProvider
		.SendRequestToSideCar(
			TargetSideCar.clone(),
			ResolveConfigMethod,
			json!([DebugType.clone(), Configuration]),
			5000,
		)
		.await?;

	// 2. Get the Debug Adapter Descriptor (Reverse-RPC to Cocoon)
	dev_log!("exthost", "[DebugProvider] Creating debug adapter descriptor...");

	let CreateDescriptorMethod = format!(
		"{}$createDebugAdapterDescriptor",
		Target::Enum::ExtHostDebug.GetTargetPrefix()
	);

	let Descriptor = IPCProvider
		.SendRequestToSideCar(
			TargetSideCar.clone(),
			CreateDescriptorMethod,
			json!([DebugType, &ResolvedConfig]),
			5000,
		)
		.await?;

	// 3. Spawn the Debug Adapter process based on the descriptor.
	dev_log!(
		"exthost",
		"[DebugProvider] Spawning Debug Adapter based on descriptor: {:?}",
		Descriptor
	);

	// Adapter-descriptor DTO shapes mirror VS Code's
	// `vs/workbench/api/common/extHostDebugService.ts::convert*ToDto`:
	//   executable  → { type: "executable", command, args, options: { env?,
	// cwd? } }   server      → { type: "server", port, host? }
	//   pipeServer  → { type: "pipeServer", path }
	//   implementation → { type: "implementation" }   (handled in-process by
	// Cocoon)
	//
	// Phase coverage: `executable` spawns the adapter binary, `server`
	// connects over TCP, `pipeServer` connects over a Unix domain socket or
	// Windows named pipe, and `implementation` keeps the adapter inside
	// Cocoon - `SendCommand` routes its DAP frames through the
	// `$sendDAPRequest` reverse-RPC.
	let DescriptorType =
		M!(Descriptor |> Key("type") |> Texted |> Or("") |> Genic);

	let AdapterStdinSender:Option<tokio::sync::mpsc::UnboundedSender<Vec<u8>>>;

	let AdapterChildPID:Option<u32>;

	match DescriptorType.as_str() {
		"executable" => {
			let (Sender, PID) = super::SpawnExecutableAdapter::Fn(
				Environment,
				&Descriptor,
				&SessionID,
				&TargetSideCar,
			)
			.await?;

			AdapterStdinSender = Some(Sender);

			AdapterChildPID = PID;
		},

		"server" => {
			let Sender = super::ConnectServerAdapter::Fn(
				Environment,
				&Descriptor,
				&SessionID,
				&TargetSideCar,
			)
			.await?;

			AdapterStdinSender = Some(Sender);

			AdapterChildPID = None;
		},

		"pipeServer" => {
			let Sender = super::ConnectPipeServerAdapter::Fn(
				Environment,
				&Descriptor,
				&SessionID,
				&TargetSideCar,
			)
			.await?;

			AdapterStdinSender = Some(Sender);

			AdapterChildPID = None;
		},

		"implementation" => {
			dev_log!(
				"exthost",
				"[DebugProvider] Inline implementation adapter for session \
				 '{}' - DAP frames travel via Cocoon reverse-RPC.",
				SessionID
			);

			AdapterStdinSender = None;

			AdapterChildPID = None;
		},

		_ => {
			dev_log!(
				"exthost",
				"warn: [DebugProvider] Unknown adapter descriptor type '{}' \
				 for session '{}' - registering session without spawn.",
				DescriptorType,
				SessionID
			);

			AdapterStdinSender = None;

			AdapterChildPID = None;
		},
	}

	// Persist the session in ApplicationState so SendCommand can
	// resolve it. Without this, every subsequent DAP command from the
	// workbench would land on the "session not found" path even though
	// the adapter is alive and listening.
	let SessionEntry =
		crate::ApplicationState::State::FeatureState::Debug::DebugSessionEntry {
			ChildPID:AdapterChildPID,

			DebugType:DebugType.clone(),

			SessionID:SessionID.clone(),

			SideCarIdentifier:TargetSideCar.clone(),

			StdinSender:AdapterStdinSender,
		};

	let Registered = Environment
		.ApplicationState
		.Feature
		.Debug
		.RegisterDebugSession(SessionEntry);

	match Registered {
		Err(RegError) => {
			dev_log!(
				"exthost",
				"warn: [DebugProvider] Failed to register session '{}' in \
				 DebugState: {}",
				SessionID,
				RegError
			);
		},

		Ok(_) => {},
	}

	// Notify Cocoon that the session has started so any
	// `vscode.debug.onDidStartDebugSession` listeners (registered
	// from extensions through `DebugNamespace.ts:124`) fire. The
	// payload mirrors VS Code's wire shape - extensions read
	// `id`, `type`, `name`, and `configuration` off the session
	// object passed to the listener.
	let StartedMethod = format!(
		"{}$onDidStartDebugSession",
		Target::Enum::ExtHostDebug.GetTargetPrefix()
	);

	let StartedSession = json!({
		"configuration": ResolvedConfig.clone(),
		"id": SessionID.clone(),
		"name": M!(ResolvedConfig |> Key("name") |> Texted |> Or(DebugType.as_str())),
		"type": DebugType.clone(),
	});

	match IPCProvider
		.SendNotificationToSideCar(
			TargetSideCar.clone(),
			StartedMethod,
			json!([StartedSession]),
		)
		.await
	{
		Err(error) => {
			dev_log!(
				"exthost",
				"warn: [DebugProvider] StartDebugging notification failed for \
				 '{}': {:?}",
				SessionID,
				error
			);
		},

		Ok(_) => {},
	}

	// Sky-side debug viewlet observers consume this stream so the
	// debug toolbar / call stack panel light up without waiting on
	// the typed `DebugService::ActiveSessions` snapshot. Mirrors
	// `WebviewLifecycle.rs`'s pattern of dual-emitting to Cocoon
	// (typed RPC) and Sky (renderer event).
	let _ = Environment.ApplicationHandle.emit(
		"sky://debug/sessionStart",
		json!({
			"configuration": ResolvedConfig.clone(),
			"sessionId": SessionID.clone(),
			"type": DebugType.clone(),
		}),
	);

	dev_log!(
		"exthost",
		"[DebugProvider] Debug session '{}' started.",
		SessionID
	);

	Ok(SessionID)
}
