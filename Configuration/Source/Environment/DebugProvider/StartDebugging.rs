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
//!   configuration)` (5 s) for each registered provider with a resolve method
//!   (the first non-null result wins),
//!   `ExtHostDebugService.$substituteVariables( folderUri, configuration)` (15
//!   s, best effort), and, when the resolving provider recorded
//!   `HasResolve2Method`,
//!   `ExtHostDebugService.$resolveDebugConfigurationWithSubstitutedVariables(
//!   handle, folderUri, configuration)` (5 s); then
//!   `ExtHostDebugService.$provideDebugAdapter(factoryHandle, sessionDto)` (5
//!   s). The session DTO carries `{ id, type, name, folderUri, configuration }`
//!   so the ext host can revive the workspace folder. If a provider rewrites
//!   `type`, the factory lookup, session DTO type and `DebugState` session
//!   entry all use the resolved type. Spawns or connects by descriptor type
//!   (`executable`, `server`, `pipeServer`, `implementation`), registers the
//!   session in `DebugState`, notifies Cocoon
//!   `ExtHostDebugService.$acceptDebugSessionStarted(sessionDto)` and emits
//!   `sky://debug/sessionStart`. For an `implementation` descriptor it also
//!   starts the ext-host adapter with
//!   `ExtHostDebugService.$startDASession(handle, sessionDto)` and records that
//!   numeric handle for `SendCommand`.
//! - A configuration given only by `name` (the string `nameOrConfig` form of
//!   `$startDebugging`) is resolved against cached
//!   `ProvidedConfigurations`/`ResolvedConfigurations` and
//!   `<folder>/.vscode/launch.json` (JSONC comments and trailing commas
//!   stripped) before the `type` lookup.
//! - Refuses a missing `type` field (mechanism: `Result` returning
//!   `InvalidArgument`) and a null/undefined configuration-provider result
//!   (mechanism: `Result` returning `InvalidArgument`); adapter setup and
//!   reverse-RPC errors propagate.
//! - `MUST` register unknown descriptor types without a spawn and log a warning
//!   (mechanism: `match` default arm).
//!
//! ## Limits
//!
//! - When no configuration provider or adapter descriptor factory is registered
//!   for the debug type, or no provider advertised `resolveDebugConfiguration`,
//!   the corresponding reverse call is skipped (the raw configuration is used /
//!   the descriptor stays `null`).
//! - A named configuration that matches neither a cached provider configuration
//!   nor launch.json is left unchanged (the `type` lookup then fails as
//!   before).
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

/// Strips JSONC `//`/`/* */` comments and trailing commas so `serde_json` can
/// parse `.vscode/launch.json`.
fn StripJsonc(Text:&str) -> String {
	let Source:Vec<char> = Text.chars().collect();

	let mut WithoutComments = String::with_capacity(Text.len());

	let mut Index = 0usize;

	let mut InString = false;

	let mut Escaped = false;

	while Index < Source.len() {
		let Current = Source[Index];

		if InString {
			WithoutComments.push(Current);

			if Escaped {
				Escaped = false;
			} else if Current == '\\' {
				Escaped = true;
			} else if Current == '"' {
				InString = false;
			}

			Index += 1;

			continue;
		}

		if Current == '"' {
			InString = true;

			WithoutComments.push(Current);

			Index += 1;

			continue;
		}

		if Current == '/' && Index + 1 < Source.len() {
			if Source[Index + 1] == '/' {
				Index += 2;

				while Index < Source.len() && Source[Index] != '\n' {
					Index += 1;
				}

				continue;
			}

			if Source[Index + 1] == '*' {
				Index += 2;

				while Index + 1 < Source.len()
					&& !(Source[Index] == '*' && Source[Index + 1] == '/')
				{
					Index += 1;
				}

				Index = (Index + 2).min(Source.len());

				continue;
			}
		}

		WithoutComments.push(Current);

		Index += 1;
	}

	let Source:Vec<char> = WithoutComments.chars().collect();

	let mut Clean = String::with_capacity(WithoutComments.len());

	let mut Index = 0usize;

	let mut InString = false;

	let mut Escaped = false;

	while Index < Source.len() {
		let Current = Source[Index];

		if InString {
			Clean.push(Current);

			if Escaped {
				Escaped = false;
			} else if Current == '\\' {
				Escaped = true;
			} else if Current == '"' {
				InString = false;
			}

			Index += 1;

			continue;
		}

		if Current == '"' {
			InString = true;

			Clean.push(Current);

			Index += 1;

			continue;
		}

		if Current == ',' {
			let mut Lookahead = Index + 1;

			while Lookahead < Source.len() && Source[Lookahead].is_whitespace()
			{
				Lookahead += 1;
			}

			if Lookahead < Source.len()
				&& (Source[Lookahead] == '}' || Source[Lookahead] == ']')
			{
				Index += 1;

				continue;
			}
		}

		Clean.push(Current);

		Index += 1;
	}

	Clean
}

/// Resolves a configuration given by name against cached provider
/// configurations and `<folder>/.vscode/launch.json`.
fn ResolveNamedConfiguration(
	Environment:&MountainEnvironment,

	FolderURI:Option<&Url>,

	Configuration:Value,
) -> Value {
	if Configuration.get("type").and_then(Value::as_str).is_some() {
		return Configuration;
	}

	let Some(Name) = Configuration.get("name").and_then(Value::as_str) else {
		return Configuration;
	};

	if Name.is_empty() {
		return Configuration;
	}

	let Debug = &Environment.ApplicationState.Feature.Debug;

	let mut Candidates:Vec<Value> = Vec::new();

	for (_, Cached) in
		Debug.ProvidedConfigurations.range_cloned::<String, _>(..)
	{
		match Cached {
			Value::Array(Items) => Candidates.extend(Items),

			Value::Object(_) => Candidates.push(Cached),

			_ => {},
		}
	}

	for (_, Cached) in
		Debug.ResolvedConfigurations.range_cloned::<String, _>(..)
	{
		if let Value::Object(_) = Cached {
			Candidates.push(Cached);
		}
	}

	if let Some(Found) = Candidates.into_iter().find(|Candidate| {
		Candidate.get("name").and_then(Value::as_str) == Some(Name)
			&& Candidate.get("type").and_then(Value::as_str).is_some()
	}) {
		return Found;
	}

	if let Some(Folder) = FolderURI {
		if Folder.scheme() == "file" {
			if let Ok(Base) = Folder.to_file_path() {
				let LaunchPath = Base.join(".vscode").join("launch.json");

				if let Ok(Text) = std::fs::read_to_string(&LaunchPath) {
					if let Ok(Parsed) =
						serde_json::from_str::<Value>(&StripJsonc(&Text))
					{
						if let Some(Items) = Parsed
							.get("configurations")
							.and_then(Value::as_array)
						{
							if let Some(Found) =
								Items.iter().find(|Candidate| {
									Candidate
										.get("name")
										.and_then(Value::as_str)
										== Some(Name)
										&& Candidate
											.get("type")
											.and_then(Value::as_str)
											.is_some()
								}) {
								return Found.clone();
							}
						}
					}
				}
			}
		}
	}

	Configuration
}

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

	// A string `nameOrConfig` from `$startDebugging` arrives as `{ name }`;
	// resolve it against cached provider configurations and launch.json.
	let Configuration = ResolveNamedConfiguration(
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

	let FolderUriValue = FolderURI.as_ref().map(|Url| Url.as_str());

	let mut ResolvedConfig = Configuration.clone();

	let mut ResolveCalled = false;

	for Registration in &Providers {
		if !Registration.HasResolveMethod {
			continue;
		}

		ResolveCalled = true;

		let Resolved = IPCProvider
			.SendRequestToSideCar(
				Registration.SideCarIdentifier.clone(),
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
	let SubstitutedConfig = match IPCProvider
		.SendRequestToSideCar(
			ActiveSideCar.clone(),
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
	let ResolvedConfig = match ActiveProvider.as_ref() {
		Some(Registration) if Registration.HasResolve2Method => {
			let Resolved = IPCProvider
				.SendRequestToSideCar(
					ActiveSideCar.clone(),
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

	let SessionDto = json!({
		"configuration": ResolvedConfig.clone(),
		"folderUri": FolderUriValue,
		"id": SessionID.clone(),
		"name": SessionName.clone(),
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

	// Record the resolved configuration and session metadata in
	// ApplicationState so `GetDebugSessions`/`GetActiveDebugSession` and later
	// `SessionDtoOf` fan-out reflect what the provider actually resolved, not
	// only the raw launch configuration.
	Environment
		.ApplicationState
		.Feature
		.Debug
		.SetResolvedConfiguration(&ResolvedType, ResolvedConfig.clone());

	let _ = Environment
		.ApplicationState
		.Feature
		.MainThread
		.Services
		.DebugSessions
		.Merge(
			SessionID.clone(),
			json!({
				"configuration": ResolvedConfig.clone(),
				"folderUri": FolderUriValue,
				"name": SessionName.clone(),
				"sessionId": SessionID.clone(),
				"type": ResolvedType.clone(),
			}),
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

#[cfg(test)]
mod Test {
	use super::StripJsonc;

	/// JSONC comments and trailing commas are stripped before launch.json is
	/// parsed.
	#[test]
	fn strips_jsonc_comments_and_trailing_commas() {
		let Text = r#"{
			// line comment
			"version": "0.2.0",
			/* block comment */
			"configurations": [
				{ "name": "Run", "type": "node", "request": "launch", },
			],
		}"#;

		let Clean = StripJsonc(Text);

		let Parsed:serde_json::Value =
			serde_json::from_str(&Clean).expect("clean JSON parses");

		assert_eq!(Parsed["version"], "0.2.0");

		assert_eq!(Parsed["configurations"][0]["name"], "Run");
	}
}
