//! # Mountain::Environment::DebugProvider::StartDebugging
//!
//! ## What this is
//!
//! Starts a debug session: mints a UUID session id, resolves configuration and
//! the adapter descriptor via Cocoon reverse-RPC (5 s each), spawns/connects
//! by descriptor type (`executable`, `server`, `pipeServer`, inline
//! `implementation`), registers the session in `DebugState`, notifies Cocoon
//! `$onDidStartDebugSession` and emits `sky://debug/sessionStart`.
//!
//! ## What it refuses
//!
//! - Missing `type`: `InvalidArgument`; adapter setup errors propagate;
//!   unknown descriptor types register without a spawn (warned).

use std::sync::Arc;

use CommonLibrary::{
	Environment::Requires::Trait as _,
	Error::Common,
	IPC,
	IPC::{DTO::Target, Provider::Trait as _},
};
use serde_json::{Value, json};
use tauri::Emitter;
use url::Url;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};

pub(crate) async fn Fn(
	Environment:&MountainEnvironment,

	_FolderURI:Option<Url>,

	Configuration:Value,
) -> Result<String, Common::Enum> {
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
			Common::Enum::InvalidArgument {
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
	// Phase 1 supports `executable` only - covers every JS/TS debug adapter
	// (vscode-js-debug, node) and most language-server-driven adapters that
	// ship as a CLI binary. Server/pipeServer connections are stubbed with a
	// warn-log + a session-registry entry without a StdinSender, so SendCommand
	// can surface "adapter type unsupported" instead of a silent no-op.
	// TODO: Wire server / pipeServer adapter connection (TCP / named-pipe).
	// TODO: Wire reverse-RPC `$sendDAPRequest` Cocoon handler for inline-impl
	// adapters.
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
		crate::ApplicationState::State::FeatureState::Debug::DebugState::DebugSessionEntry {
			SessionID:SessionID.clone(),

			DebugType:DebugType.clone(),

			SideCarIdentifier:TargetSideCar.clone(),

			StdinSender:AdapterStdinSender,

			ChildPID:AdapterChildPID,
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
	// object passed to the listener. Until full session tracking
	// lands in ApplicationState we synthesise from the resolved
	// configuration so extensions can observe activation even
	// while the adapter spawn path is still a stub.
	let StartedMethod = format!(
		"{}$onDidStartDebugSession",
		Target::Enum::ExtHostDebug.GetTargetPrefix()
	);

	let StartedSession = json!({
		"id": SessionID.clone(),
		"type": DebugType.clone(),
		"name": M!(ResolvedConfig |> Key("name") |> Texted |> Or(DebugType.as_str())),
		"configuration": ResolvedConfig.clone(),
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
			"sessionId": SessionID.clone(),
			"type": DebugType.clone(),
			"configuration": ResolvedConfig.clone(),
		}),
	);

	dev_log!(
		"exthost",
		"[DebugProvider] Debug session '{}' started (simulation).",
		SessionID
	);

	Ok(SessionID)
}
