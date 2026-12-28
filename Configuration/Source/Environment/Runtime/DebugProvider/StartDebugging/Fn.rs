//! # LibraryMountain::Environment::Runtime::DebugProvider::StartDebugging::Fn: fn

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

	let SessionID = Hosted::Identity::UUID::Mint();

	dev_log!(
		"exthost",

		"[DebugProvider] Starting debug session '{}' with config: {:?}",

		SessionID,

		Configuration
	);

	// A string `nameOrConfig` from `$startDebugging` arrives as `{ name }`;
	// resolve it against cached provider configurations and launch.json.
	let Configuration = ResolveNamedConfiguration::Fn(
		Environment,

		FolderURI.as_ref(),

		Configuration,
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
	// `$registerDebugConfigurationProvider` /
	// `$registerDebugAdapterDescriptorFactory`, not the debug type string. The
	// owning sidecar is taken from the provider (then the factory), falling
	// back to "cocoon-main".
	let Providers = Environment
		.ApplicationState
		.Feature
		.Debug
		.GetDebugConfigurationProviders(&DebugType);

	let ProviderRegistration = Providers.first().cloned();

	let mut ActiveProvider = ProviderRegistration.clone();

	let FactoryRegistration = Environment
		.ApplicationState
		.Feature
		.Debug
		.GetDebugAdapterDescriptorFactory(&DebugType);

	// 1. Resolve configuration (Reverse-RPC to Cocoon)
	dev_log!(
		"exthost",

		"[DebugProvider] Resolving debug configuration for type '{}'",

		DebugType
	);

	dev_log!("exthost", "[DebugProvider] Resolving debug configuration...");

	let FolderURIValue = FolderURI.as_ref().map(|Url| Url.as_str());

	let mut ResolvedConfig = Configuration.clone();

	let mut ResolveCalled = false;

	for Registration in &Providers {
		if !Registration.HasResolveMethod {
			continue;
		}

		ResolveCalled = true;

		let Resolved =
			crate::Environment::Runtime::DebugProvider::SendDebugRequest::Fn(
				&IPCProvider,

				&Registration.SideCarIdentifier,

				&format!(
					"{}$resolveDebugConfiguration",

					Target::Enum::ExtHostDebugService.GetTargetPrefix()
				),

				json!([
					Registration.ProviderHandle,

					FolderURIValue,

					Configuration.clone(),
				]),

				5000,
			)
			.await?;

		if Resolved.is_null() {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"Configuration".into(),

				Reason:"Debug configuration provider returned \
				        null/undefined (launch aborted)."
					.into(),
			});
		}

		ResolvedConfig = Resolved;

		ActiveProvider = Some(Registration.clone());

		break;
	}

	if !ResolveCalled {
		dev_log!(
			"exthost",

			"warn: [DebugProvider] No debug configuration provider with \
			 resolveDebugConfiguration for type '{}' - using the raw \
			 configuration.",
			DebugType
		);
	}

	let ActiveSideCar = ActiveProvider
		.as_ref()
		.map(|Registration| Registration.SideCarIdentifier.clone())
		.or_else(|| {
			ProviderRegistration
				.as_ref()
				.map(|Registration| Registration.SideCarIdentifier.clone())
		})
		.unwrap_or_else(|| "cocoon-main".to_string());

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
	let SubstitutedConfig =
		match crate::Environment::Runtime::DebugProvider::SendDebugRequest::Fn(
			&IPCProvider,

			&ActiveSideCar,

			&format!(
				"{}$substituteVariables",

				Target::Enum::ExtHostDebugService.GetTargetPrefix()
			),

			json!([FolderURIValue, ResolvedConfig.clone()]),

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
	let ResolvedConfig = match ActiveProvider.as_ref() {
		Some(Registration) if Registration.HasResolve2Method => {
			let Resolved =
				crate::Environment::Runtime::DebugProvider::SendDebugRequest::Fn(
					&IPCProvider,

					&ActiveSideCar,

					&format!(
						"{}$resolveDebugConfigurationWithSubstitutedVariables",

						Target::Enum::ExtHostDebugService.GetTargetPrefix()
					),

					json!([
						Registration.ProviderHandle,

						FolderURIValue,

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
			ActiveProvider
				.as_ref()
				.map(|Registration| Registration.SideCarIdentifier.clone())
		})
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

	let SessionDTO = json!({
		"configuration": ResolvedConfig.clone(),
		"folderUri": FolderURIValue,
		"id": SessionID.clone(),
		"name": SessionName.clone(),
		"type": ResolvedType.clone(),
	});

	// 2. Get the Debug Adapter Descriptor (Reverse-RPC to Cocoon)
	dev_log!("exthost", "[DebugProvider] Creating debug adapter descriptor...");

	let Descriptor = match FactoryRegistration.as_ref() {
		Some(Registration) => {
			crate::Environment::Runtime::DebugProvider::SendDebugRequest::Fn(
				&IPCProvider,

				&TargetSideCar,

				&format!(
					"{}$provideDebugAdapter",

					Target::Enum::ExtHostDebugService.GetTargetPrefix()
				),

				json!([Registration.FactoryHandle, SessionDTO.clone()]),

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
	// `vs/workbench/api/common/extHostDebugService.ts::convert*ToDTO`:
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
			let (Sender, PID) = super::super::SpawnExecutableAdapter::Fn(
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
				super::super::ConnectServerAdapter::Fn(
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
				super::super::ConnectPipeServerAdapter::Fn(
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
			#[cfg(not(feature = "ReactorRegistry"))]
			let AdapterHandle =
				Environment.ApplicationState.GetNextProviderHandle();

			#[cfg(feature = "ReactorRegistry")]
			let AdapterHandle =
				Environment.ApplicationState.GetNextProviderHandle().await;

			// Record the handle before `$startDASession` so DAP messages the
			// adapter emits while starting already resolve to this session id
			// through `DebugState.GetDebugSessionIDByAdapterHandle`.
			#[cfg(not(feature = "ReactorDebug"))]
			let AdapterRegistration = Environment
				.ApplicationState
				.Feature
				.Debug
				.RegisterDebugAdapterHandle(&SessionID, AdapterHandle);

			#[cfg(feature = "ReactorDebug")]
			let AdapterRegistration = Environment
				.ApplicationState
				.Feature
				.Debug
				.RegisterDebugAdapterHandle(&SessionID, AdapterHandle)
				.await;

			M!(AdapterRegistration |> Best_Effort(|RegisterError| dev_log!(
				"exthost",

				"warn: [DebugProvider] Failed to record ext-host debug \
				 adapter handle for session '{}': {}",
				SessionID,

				RegisterError
			)));

			match crate::Environment::Runtime::DebugProvider::SendDebugRequest::Fn(
				&IPCProvider,

				&TargetSideCar,

				&format!(
					"{}$startDASession",

					Target::Enum::ExtHostDebugService.GetTargetPrefix()
				),

				json!([AdapterHandle, SessionDTO.clone()]),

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

					#[cfg(not(feature = "ReactorDebug"))]
					let _ = Environment
						.ApplicationState
						.Feature
						.Debug
						.UnregisterDebugAdapterHandle(&SessionID);

					#[cfg(feature = "ReactorDebug")]
					let _ = Environment
						.ApplicationState
						.Feature
						.Debug
						.UnregisterDebugAdapterHandle(&SessionID)
						.await;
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

	#[cfg(not(feature = "ReactorDebug"))]
	let Registration = Environment
		.ApplicationState
		.Feature
		.Debug
		.RegisterDebugSession(crate::ApplicationState::State::FeatureState::Runtime::Debug::DebugSessionEntry::Struct {
			ChildPID:AdapterChildPID,

			DebugType:ResolvedType.clone(),

			SessionID:SessionID.clone(),

			SideCarIdentifier:TargetSideCar.clone(),

			StdinSender:AdapterStdinSender,
		});

	#[cfg(feature = "ReactorDebug")]
	let Registration = Environment
		.ApplicationState
		.Feature
		.Debug
		.RegisterDebugSession(crate::ApplicationState::State::FeatureState::Runtime::Debug::DebugSessionEntry::Struct {
			ChildPID:AdapterChildPID,

			DebugType:ResolvedType.clone(),

			SessionID:SessionID.clone(),

			SideCarIdentifier:TargetSideCar.clone(),

			StdinSender:AdapterStdinSender,
		})
		.await;

	match Registration {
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

	// Record the resolved configuration and session metadata in
	// ApplicationState so `GetDebugSessions`/`GetActiveDebugSession` and later
	// `SessionDTOOf` fan-out reflect what the provider actually resolved, not
	// only the raw launch configuration.
	#[cfg(not(feature = "ReactorDebug"))]
	Environment
		.ApplicationState
		.Feature
		.Debug
		.SetResolvedConfiguration(&ResolvedType, ResolvedConfig.clone());

	#[cfg(feature = "ReactorDebug")]
	Environment
		.ApplicationState
		.Feature
		.Debug
		.SetResolvedConfiguration(&ResolvedType, ResolvedConfig.clone())
		.await;

	let _ = crate::MainThreadWrite!(
		Environment.ApplicationState.Feature.MainThread.Services.DebugSessions,

		Merge(
			SessionID.clone(),

			json!({
				"configuration": ResolvedConfig.clone(),
				"folderUri": FolderURIValue,
				"name": SessionName.clone(),
				"sessionId": SessionID.clone(),
				"type": ResolvedType.clone(),
			}),
		)
	);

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

			json!([SessionDTO.clone()]),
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
	// Sky renderer event (not a Cocoon protocol wire): stays on the direct
	// `emit` path and a failed emit is logged rather than silently discarded.
	if let Err(Error) = Environment.ApplicationHandle.emit(
		"sky://debug/sessionStart",

		json!({
			"configuration": ResolvedConfig.clone(),
			"sessionId": SessionID.clone(),
			"type": ResolvedType.clone(),
		}),
	) {
		dev_log!(
			"exthost",

			"warn: [DebugProvider] sky://debug/sessionStart emit failed for \
			 '{}': {}",
			SessionID,

			Error
		);
	}

	dev_log!(
		"exthost",

		"[DebugProvider] Debug session '{}' started.",

		SessionID
	);

	Ok(SessionID)
}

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

use super::ResolveNamedConfiguration;
