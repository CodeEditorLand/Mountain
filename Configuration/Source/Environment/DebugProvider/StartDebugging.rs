//! # LibraryMountain::Environment::DebugProvider::StartDebugging: session start
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <FolderURI>, <Configuration>) -> Result<String,
//!   Error_Common::Enum>`: mints a UUID session id, resolves configuration and
//!   adapter descriptor via Cocoon reverse-RPC using the provider/factory
//!   handles stored by `RegisterDebugConfigurationProvider` /
//!   `RegisterDebugAdapterDescriptorFactory`:
//!   `ExtHostDebugService.$resolveDebugConfiguration(handle, folderUri,
//!   configuration)` (5 s), `ExtHostDebugService.$substituteVariables(
//!   folderUri, configuration)` (15 s, best effort), and, when the provider
//!   registration recorded `HasResolve2Method`,
//!   `ExtHostDebugService.$resolveDebugConfigurationWithSubstitutedVariables(
//!   handle, folderUri, configuration)` (5 s); then
//!   `ExtHostDebugService.$provideDebugAdapter(factoryHandle, sessionDto)` (5
//!   s). The session DTO carries `{ id, type, name, folderUri, configuration }`
//!   so the ext host can revive the workspace folder. Spawns or connects by
//!   descriptor type (`executable`, `server`, `pipeServer`, `implementation`),
//!   registers the session in `DebugState`, notifies Cocoon
//!   `ExtHostDebugService.$acceptDebugSessionStarted(sessionDto)` and emits
//!   `sky://debug/sessionStart`. For an `implementation` descriptor it also
//!   starts the ext-host adapter with
//!   `ExtHostDebugService.$startDASession(handle, sessionDto)` and records
//!   that numeric handle for `SendCommand`.
//! - Refuses a missing `type` field (mechanism: `Result` returning
//!   `InvalidArgument`) and a null/undefined configuration-provider result
//!   (mechanism: `Result` returning `InvalidArgument`); adapter setup and
//!   reverse-RPC errors propagate.
//! - `MUST` register unknown descriptor types without a spawn and log a warning
//!   (mechanism: `match` default arm).
//!
//! ## Limits
//!
//! - When no configuration provider or adapter descriptor factory is
//!   registered for the debug type, or the provider did not advertise
//!   `resolveDebugConfiguration`, the corresponding reverse call is skipped
//!   (the raw configuration is used / the descriptor stays `null`).
//! - A failed `$substituteVariables` call only logs a warning; the
//!   unsubstituted resolved configuration is used so a missing variable
//!   resolver cannot block the session.
//! - Does not fail when session registration or the start notification fails;
//!   both only log a warning.
//! - A failed `$startDASession` call only logs a warning; the handle recorded
//!   before the call is removed and the session is still registered without an
//!   ext-host adapter handle (preserving the legacy `SendCommand` fallback).
//! - `implementation` adapters stay inside Cocoon; `SendCommand` routes their
//!   frames through `ExtHostDebugService.$sendDAMessage` with the handle
//!   allocated here.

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

	FolderURI:Option<Url>,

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

	// Look up the registered configuration provider and adapter descriptor
	// factory. The ext host requires the numeric handles it minted in
	// `$registerDebugConfigurationProvider` / `$registerDebugAdapterDescriptorFactory`,
	// not the debug type string. The owning sidecar is taken from the provider
	// (then the factory), falling back to "cocoon-main".
	let ProviderRegistration = Environment
		.ApplicationState
		.Feature
		.Debug
		.GetDebugConfigurationProvider(&DebugType);

	let FactoryRegistration = Environment
		.ApplicationState
		.Feature
		.Debug
		.GetDebugAdapterDescriptorFactory(&DebugType);

	let TargetSideCar = ProviderRegistration
		.as_ref()
		.map(|Registration| Registration.SideCarIdentifier.clone())
		.or_else(|| {
			FactoryRegistration
				.as_ref()
				.map(|Registration| Registration.SideCarIdentifier.clone())
		})
		.unwrap_or_else(|| "cocoon-main".to_string());

	// 1. Resolve configuration (Reverse-RPC to Cocoon)
	dev_log!(
		"exthost",
		"[DebugProvider] Resolving debug configuration for type '{}'",
		DebugType
	);

	dev_log!("exthost", "[DebugProvider] Resolving debug configuration...");

	let FolderUriValue = FolderURI.as_ref().map(|Url| Url.as_str());

	let ResolvedConfig = match ProviderRegistration.as_ref() {
		Some(Registration) if Registration.HasResolveMethod => {
			IPCProvider
				.SendRequestToSideCar(
					TargetSideCar.clone(),
					format!(
						"{}$resolveDebugConfiguration",
						Target::Enum::ExtHostDebugService.GetTargetPrefix()
					),
					json!([
						Registration.ProviderHandle,
						FolderUriValue,
						Configuration.clone(),
					]),
					5000,
				)
				.await?
		},

		Some(_) => {
			dev_log!(
				"exthost",
				"warn: [DebugProvider] Debug configuration provider for type \
				 '{}' has no resolveDebugConfiguration method - using the raw \
				 configuration.",
				DebugType
			);

			Configuration.clone()
		},

		None => {
			dev_log!(
				"exthost",
				"warn: [DebugProvider] No debug configuration provider \
				 registered for type '{}' - using the raw configuration.",
				DebugType
			);

			Configuration.clone()
		},
	};

	if ResolvedConfig.is_null() {
		return Err(Error_Common::Enum::InvalidArgument {
			ArgumentName:"Configuration".into(),

			Reason:"Debug configuration provider returned null/undefined \
			        (launch aborted)."
				.into(),
		});
	}

	// Substitute variables exactly like the workbench does between the two
	// configuration-provider passes. Best effort: a missing resolver must not
	// block a session whose configuration has no variables.
	let SubstitutedConfig = match IPCProvider
		.SendRequestToSideCar(
			TargetSideCar.clone(),
			format!(
				"{}$substituteVariables",
				Target::Enum::ExtHostDebugService.GetTargetPrefix()
			),
			json!([FolderUriValue, ResolvedConfig.clone()]),
			15000,
		)
		.await
	{
		Ok(Substituted) if !Substituted.is_null() => Substituted,

		Ok(_) => ResolvedConfig.clone(),

		Err(Error) => {
			dev_log!(
				"exthost",
				"warn: [DebugProvider] $substituteVariables failed for type \
				 '{}' - using the unsubstituted configuration: {:?}",
				DebugType,
				Error
			);

			ResolvedConfig.clone()
		},
	};

	// Second provider pass, only when the registration advertised
	// `resolveDebugConfigurationWithSubstitutedVariables` (`hasResolve2`).
	let ResolvedConfig = match ProviderRegistration.as_ref() {
		Some(Registration) if Registration.HasResolve2Method => {
			let Resolved = IPCProvider
				.SendRequestToSideCar(
					TargetSideCar.clone(),
					format!(
						"{}$resolveDebugConfigurationWithSubstitutedVariables",
						Target::Enum::ExtHostDebugService.GetTargetPrefix()
					),
					json!([
						Registration.ProviderHandle,
						FolderUriValue,
						SubstitutedConfig.clone(),
					]),
					5000,
				)
				.await?;

			if Resolved.is_null() {
				return Err(Error_Common::Enum::InvalidArgument {
					ArgumentName:"Configuration".into(),

					Reason:"Debug configuration provider returned \
					        null/undefined after variable substitution \
					        (launch aborted)."
						.into(),
				});
			}

			Resolved
		},

		_ => SubstitutedConfig,
	};

	// A configuration provider may rewrite `type`. Re-resolve the adapter
	// factory for the final type so the handle sent to `$provideDebugAdapter`
	// belongs to the type the session actually starts as, and keep the
	// session/adapter sidecar aligned with that factory.
	let ResolvedType = M!(ResolvedConfig
		|> Key("type")
		|> Texted
		|> Or(DebugType.as_str())
		|> Genic);

	let FactoryRegistration = if ResolvedType == DebugType {
		FactoryRegistration
	} else {
		Environment
			.ApplicationState
			.Feature
			.Debug
			.GetDebugAdapterDescriptorFactory(&ResolvedType)
	};

	let TargetSideCar = FactoryRegistration
		.as_ref()
		.map(|Registration| Registration.SideCarIdentifier.clone())
		.or_else(|| {
			ProviderRegistration
				.as_ref()
				.map(|Registration| Registration.SideCarIdentifier.clone())
		})
		.unwrap_or_else(|| "cocoon-main".to_string());

	// Session DTO shared by `$provideDebugAdapter`, `$startDASession` and
	// `$acceptDebugSessionStarted`; matches `IDebugSessionDTO` in
	// extHostDebugService. `folderUri` lets the ext host revive the workspace
	// folder for the session.
	let SessionName = M!(ResolvedConfig
		|> Key("name")
		|> Texted
		|> Or(ResolvedType.as_str())
		|> Genic);

	let SessionDto = json!({
		"configuration": ResolvedConfig.clone(),
		"folderUri": FolderUriValue,
		"id": SessionID.clone(),
		"name": SessionName,
		"type": ResolvedType.clone(),
	});

	// 2. Get the Debug Adapter Descriptor (Reverse-RPC to Cocoon)
	dev_log!("exthost", "[DebugProvider] Creating debug adapter descriptor...");

	let Descriptor = match FactoryRegistration.as_ref() {
		Some(Registration) => {
			IPCProvider
				.SendRequestToSideCar(
					TargetSideCar.clone(),
					format!(
						"{}$provideDebugAdapter",
						Target::Enum::ExtHostDebugService.GetTargetPrefix()
					),
					json!([Registration.FactoryHandle, SessionDto.clone()]),
					5000,
				)
				.await?
		},

		None => {
			dev_log!(
				"exthost",
				"warn: [DebugProvider] No debug adapter descriptor factory \
				 registered for type '{}' - continuing without a descriptor.",
				ResolvedType
			);

			Value::Null
		},
	};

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
	// `$sendDAMessage` reverse-RPC with the handle allocated below.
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
			AdapterStdinSender = Some(
				super::ConnectServerAdapter::Fn(
					Environment,
					&Descriptor,
					&SessionID,
					&TargetSideCar,
				)
				.await?,
			);

			AdapterChildPID = None;
		},

		"pipeServer" => {
			AdapterStdinSender = Some(
				super::ConnectPipeServerAdapter::Fn(
					Environment,
					&Descriptor,
					&SessionID,
					&TargetSideCar,
				)
				.await?,
			);

			AdapterChildPID = None;
		},

		"implementation" => {
			let AdapterHandle =
				Environment.ApplicationState.GetNextProviderHandle();

			// Record the handle before `$startDASession` so DAP messages the
			// adapter emits while starting already resolve to this session id
			// through `DebugState.GetDebugSessionIDByAdapterHandle`.
			if let Err(RegisterError) = Environment
				.ApplicationState
				.Feature
				.Debug
				.RegisterDebugAdapterHandle(&SessionID, AdapterHandle)
			{
				dev_log!(
					"exthost",
					"warn: [DebugProvider] Failed to record ext-host debug \
					 adapter handle for session '{}': {}",
					SessionID,
					RegisterError
				);
			}

			match IPCProvider
				.SendRequestToSideCar(
					TargetSideCar.clone(),
					format!(
						"{}$startDASession",
						Target::Enum::ExtHostDebugService.GetTargetPrefix()
					),
					json!([AdapterHandle, SessionDto.clone()]),
					10000,
				)
				.await
			{
				Ok(_) => {},

				Err(Error) => {
					dev_log!(
						"exthost",
						"warn: [DebugProvider] $startDASession failed for \
						 session '{}': {:?}",
						SessionID,
						Error
					);

					let _ = Environment
						.ApplicationState
						.Feature
						.Debug
						.UnregisterDebugAdapterHandle(&SessionID);
				},
			}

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

	match Environment
		.ApplicationState
		.Feature
		.Debug
		.RegisterDebugSession(crate::ApplicationState::State::FeatureState::Debug::DebugSessionEntry {
			ChildPID:AdapterChildPID,

			DebugType:ResolvedType.clone(),

			SessionID:SessionID.clone(),

			SideCarIdentifier:TargetSideCar.clone(),

			StdinSender:AdapterStdinSender,
		}) {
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

	match IPCProvider
		.SendNotificationToSideCar(
			TargetSideCar.clone(),

		format!(
		"{}$acceptDebugSessionStarted",

		Target::Enum::ExtHostDebugService.GetTargetPrefix()
	),

			json!([SessionDto.clone()]),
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
			"type": ResolvedType.clone(),
		}),
	);

	dev_log!(
		"exthost",
		"[DebugProvider] Debug session '{}' started.",
		SessionID
	);

	Ok(SessionID)
}
