//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Terminal: terminal methods
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: returns true for the `$terminal:` prefix, the
//!   `Terminal.` prefix and the bare MainThread camelCase methods claimed as
//!   exact rows (`registerProfileProvider`, `sendProcessData`,
//!   `setEnvironmentVariableCollection`, `startLinkProvider`, ...).
//! - `CreateEffect<R: Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: handles `$terminal:create`, `$terminal:sendText`,
//!   `$terminal:dispose`, `Terminal.Resize`/`$terminal:resize`,
//!   `Terminal.GetProcessId`, `$terminal:show`/`Terminal.Show` and
//!   `$terminal:hide`/`Terminal.Hide`; the process-event arms also accept the
//!   bare Relay spellings (`sendProcessData`, `sendProcessExit`,
//!   `sendProcessProperty`, `sendProcessReady`).
//! - Terminal creation normalizes both the ext host's
//!   `[extHostTerminalId, launchConfig]` array (from
//!   `MainThreadTerminalServiceShape.$createTerminal` via Relay) and a bare
//!   options object, then injects `extHostTerminalId` into the options passed
//!   to `Terminal::Provider::Trait::CreateTerminal`, so the provider can emit
//!   `$acceptTerminalOpened` with the ext host id and reuse the host id on the
//!   workbench's `localPty:createProcess` follow-up.
//! - `sendProcessExit` (the ext host's `$sendProcessExit`) retires the
//!   Mountain extension-pseudoterminal registry entry and, when it existed,
//!   sends `$acceptTerminalClosed({ id })` and `$closeTerminal([id])` to Cocoon
//!   so `vscode.window.terminals` and shell integration clean up.
//! - The provider-registration arms call the matching
//!   `Terminal::Provider::Trait` defaults: `registerProfileProvider` /
//!   `registerCompletionProvider` / `registerQuickFixProvider` store the
//!   provider handle in `ApplicationState` and return `null`;
//!   `unregister*Provider` remove it; `startLinkProvider` registers a link
//!   provider handle and `stopLinkProvider` removes every terminal-link
//!   registration. String wire ids are hashed into the high handle range so
//!   they never collide with sequentially minted handles.
//! - `Terminal.GetProviders` publishes the registered profile/link/completion/
//!   quick-fix providers plus their tracked callback phases (`phases`) so
//!   Sky's terminal bridge can register matching workbench providers. The
//!   profile registration arm stores the provider id in
//!   `Options.providerId` so the snapshot can name it. The snapshot also
//!   carries `defaultProfile` (`{ name, path, args, automationProfile }`)
//!   resolved by `EnvironmentProvider::ResolveTerminalProfiles` and
//!   `defaultProfilePhase` (`ShellResolved` -> `ProfileSelected` ->
//!   `ChangedNotified`), which the bridge uses to register its built-in
//!   `land.default` profile provider.
//! - `Terminal.ProvideLinks`/`$terminal:provideLinks`,
//!   `Terminal.ActivateLink`/`$terminal:activateLink`,
//!   `Terminal.ProvideTerminalCompletions`/
//!   `$terminal:provideTerminalCompletions`,
//!   `Terminal.ProvideTerminalQuickFixes`/
//!   `$terminal:provideTerminalQuickFixes` and
//!   `Terminal.CreateContributedProfileTerminal`/
//!   `$terminal:createContributedProfileTerminal` route to
//!   `TerminalProvider`'s Cocoon senders.
//! - `setEnvironmentVariableCollection` mirrors the extension host's
//!   serializable collection (`[variable, { type, value }][]`) into the
//!   process-global `Environment::TerminalEnvironmentCollection` registry
//!   (clear then apply `replace`/`append`/`prepend`, plus persistent and
//!   description metadata) so `TerminalProvider::CreateTerminal` applies it and
//!   `$initEnvironmentVariableCollections` can seed a restarted ext host; an
//!   empty extension id is refused with `Err(String)`.
//! - The remaining capability toggles (`registerProcessSupport`,
//!   `start/stopSending*Events`) stay acknowledged with `null`; returns `None`
//!   otherwise.
//! - Refuses a provider registration or unregistration whose provider id is
//!   empty with `Err(String)`; a provider failure is also returned as
//!   `Err(String)` (mechanism: `Result` mapped through `Text`).
//! - `MUST` claim both the `$`-prefixed internal spelling and the dotted public
//!   spelling for resize, show and hide so neither falls through.
//! - Refuses a method matched by prefix but without an arm by returning `None`
//!   (mechanism: `match`; the dispatcher reports matched-without-handler).
//! - Refuses a provider error by returning `Err(String)` (mechanism: `Result`
//!   mapped through `Text`).
//!
//! ## Limits
//!
//! - Does not cover every method under the claimed prefixes; an unlisted
//!   `$terminal:*` or `Terminal.*` method fails in the dispatcher.
//! - Does not reject an unparseable terminal id; it falls back to `0`.
//! - Does not reject missing resize dimensions; they default to 80 columns and
//!   24 rows.
//! - Provider callback arms do not implement `$acceptProcessAckDataEvent` or
//!   `$acceptProcessRequestLatency` (the Sky bridge sends the ack for
//!   custom-PTY extension terminals; the latency callback has no workbench
//!   caller). Completion and quick-fix phases stop at `Reply`; only link
//!   activation and profile creation record `Activated`.
//! - Legacy snake_case `register_terminal_profile_provider` registrations store
//!   no provider id, so `Terminal.GetProviders` omits those profiles; the
//!   camelCase `Terminal.RegisterProfileProvider` arm records the id in
//!   `Options.providerId`.
//!
//! Cohesive mechanism: `Matches` and `CreateEffect` form one `Try!` domain
//! arm.

/// Returns whether `MethodName` is a terminal method.
pub fn Matches(MethodName:&str) -> bool {
	crate::EffectClaims::Matches("Terminal", MethodName)
}

use std::sync::Arc;

use Common::{
	Environment::Requires::Trait as _,
	LanguageFeature::DTO::ProviderType,
	Terminal,
	Terminal::Provider::Trait as _,
};
use serde_json::{Value, json};
use tauri::{Emitter, Runtime};

use crate::{
	Track::Effect::{
		CreateEffectForRequest::Utilities::Params::{
			BoolAt,
			I64At,
			StringAt,
			U64At,
			U64AtOr,
			ValAt,
		},
		MappedEffectType::MappedEffect,
	},
	dev_log,
};

/// Stable handle for a string provider id from the extension host. Numeric
/// ids are used verbatim; non-numeric ids hash into the high half so they
/// never collide with the sequentially minted handles starting at 1.
fn ProviderHandleOf(ProviderID:&str) -> u32 {
	if let Ok(Numeric) = ProviderID.parse::<u32>() {
		if Numeric != 0 {
			return Numeric;
		}
	}

	let mut Hash:u32 = 2_166_136_261;

	for Byte in ProviderID.bytes() {
		Hash ^= u32::from(Byte);

		Hash = Hash.wrapping_mul(16_777_619);
	}

	0x8000_0000 | (Hash & 0x7fff_ffff)
}

/// Reads the provider id from a named `providerId`/`id` field or positional
/// index `0`.
fn ProviderIDOf(Parameters:&Value) -> String {
	if let Some(Text) = Parameters
		.get("providerId")
		.or_else(|| Parameters.get("id"))
		.or_else(|| Parameters.get("provider_id"))
		.and_then(Value::as_str)
	{
		return Text.to_string();
	}

	if let Some(Handle) = Parameters
		.get("handle")
		.or_else(|| Parameters.get("providerHandle"))
		.and_then(Value::as_u64)
	{
		return Handle.to_string();
	}

	match Parameters.get(0) {
		Some(Value::String(Text)) => Text.clone(),

		Some(Value::Number(Number)) => Number.to_string(),

		_ => String::new(),
	}
}

/// Reads the contributing extension id from a named `extensionId` field or
/// positional index `1`.
fn ExtensionIDOf(Parameters:&Value) -> String {
	Parameters
		.get("extensionId")
		.or_else(|| Parameters.get("extension_id"))
		.and_then(Value::as_str)
		.map(str::to_string)
		.unwrap_or_else(|| StringAt(Parameters, 1))
}

/// Reads the terminal id from a named `terminalId`/`id`/`handle` field or
/// positional index `0`.
fn TerminalIDParamOf(Parameters:&Value) -> u64 {
	if let Some(Raw) = Parameters
		.get("terminalId")
		.or_else(|| Parameters.get("id"))
		.or_else(|| Parameters.get("handle"))
	{
		if let Some(ID) = Raw.as_u64() {
			return ID;
		}

		if let Some(ID) = Raw.as_str().and_then(|Text| Text.parse::<u64>().ok())
		{
			return ID;
		}
	}

	U64At(Parameters, 0)
}

/// Reads the provider id from a named `providerId`/`id` field (string or
/// numeric handle) or positional index `0`.
fn ProviderIDParamOf(Parameters:&Value) -> String {
	if let Some(Raw) = Parameters
		.get("providerId")
		.or_else(|| Parameters.get("id"))
		.or_else(|| Parameters.get("provider_id"))
	{
		if let Some(Text) = Raw.as_str() {
			return Text.to_string();
		}

		if let Some(Number) = Raw.as_u64() {
			return Number.to_string();
		}
	}

	StringAt(Parameters, 0)
}

/// Reads an options object from the `options` field or positional index `1`.
fn OptionsParamOf(Parameters:&Value) -> Value {
	Parameters
		.get("options")
		.cloned()
		.unwrap_or_else(|| ValAt(Parameters, 1))
}

/// Reads a quick-fix match result from the `matchResult` field or positional
/// index `1`.
fn MatchResultParamOf(Parameters:&Value) -> Value {
	Parameters
		.get("matchResult")
		.cloned()
		.unwrap_or_else(|| ValAt(Parameters, 1))
}

/// Extracts `(extHostTerminalId, options)` from a terminal creation payload.
///
/// Accepts the ext host's positional `[extHostTerminalId, launchConfig]`, a
/// single options array `[launchConfig]`, an object carrying
/// `extHostTerminalId` plus `config`/`launchConfig`, or a bare options object.
fn TerminalCreateArgumentsOf(Parameters:&Value) -> (Option<String>, Value) {
	if let Some(Items) = Parameters.as_array() {
		let First = Items.first();

		let Second = Items.get(1);

		match (First, Second) {
			(Some(Value::String(Id)), None) => {
				return (Some(Id.clone()), json!({}));
			},

			(Some(Value::String(Id)), Some(Options)) => {
				return (Some(Id.clone()), Options.clone());
			},

			(Some(Options), _) => {
				let Id = Options
					.get("extHostTerminalId")
					.and_then(Value::as_str)
					.map(str::to_string);

				return (Id, Options.clone());
			},

			(None, _) => return (None, json!({})),
		}
	}

	if let Some(Name) = Parameters.as_str() {
		return (None, json!({ "name": Name }));
	}

	let Options = Parameters
		.get("config")
		.or_else(|| Parameters.get("launchConfig"))
		.or_else(|| Parameters.get("options"))
		.cloned()
		.unwrap_or_else(|| Parameters.clone());

	let ExtHostTerminalId = Parameters
		.get("extHostTerminalId")
		.and_then(Value::as_str)
		.or_else(|| {
			Options.get("extHostTerminalId").and_then(Value::as_str)
		})
		.map(str::to_string);

	(ExtHostTerminalId, Options)
}

/// Injects `extHostTerminalId` into a launch-config object for the provider.
fn WithExtHostTerminalId(
	Options:Value,
	ExtHostTerminalId:Option<String>,
) -> Value {
	let mut Object:serde_json::Map<String, Value> = match Options {
		Value::Object(Map) => Map,

		Value::String(Name) => {
			let mut Map:serde_json::Map<String, Value> =
				serde_json::Map::new();

			Map.insert("name".to_string(), json!(Name));

			Map
		},

		_ => serde_json::Map::new(),
	};

	if let Some(ExtHostTerminalId) = ExtHostTerminalId {
		if !ExtHostTerminalId.is_empty() {
			Object.insert(
				"extHostTerminalId".to_string(),
				json!(ExtHostTerminalId),
			);
		}
	}

	Value::Object(Object)
}

/// Builds the effect for a terminal method, or returns `None` when
/// `MethodName` is not matched.
///
/// The returned effect resolves to the provider result or an error string.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		"$terminal:create" => {
			effect!(run_time, {
				let provider:Arc<dyn Terminal::Provider::Trait> =
					run_time.Environment.Require();

				let (ExtHostTerminalId, Options) =
					TerminalCreateArgumentsOf(&Parameters);

				let Options =
					WithExtHostTerminalId(Options, ExtHostTerminalId);

				M!(provider.CreateTerminal(Options).await |> Text)
			})
		},

		// MainThreadTerminalServiceShape.$createTerminal(extHostTerminalId,
		// config): the config is the second argument.
		"Terminal.CreateTerminal"
		| "Terminal.Create"
		| "$terminal:createTerminal" => {
			effect!(run_time, {
				let provider:Arc<dyn Terminal::Provider::Trait> =
					run_time.Environment.Require();

				let (ExtHostTerminalId, Options) =
					TerminalCreateArgumentsOf(&Parameters);

				let Options =
					WithExtHostTerminalId(Options, ExtHostTerminalId);

				M!(provider.CreateTerminal(Options).await |> Text)?;

				Ok(json!(null))
			})
		},

		"$terminal:sendText"
		| "Terminal.SendText"
		| "Terminal.SendTextToTerminal" => {
			effect!(run_time, {
				let provider:Arc<dyn Terminal::Provider::Trait> =
					run_time.Environment.Require();

				let terminal_id = I64At(&Parameters, 0) as u64;

				let text = StringAt(&Parameters, 1);

				M!(provider
					.SendTextToTerminal(terminal_id, text)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		"$terminal:dispose"
		| "Terminal.Dispose"
		| "Terminal.DisposeTerminal" => {
			effect!(run_time, {
				let provider:Arc<dyn Terminal::Provider::Trait> =
					run_time.Environment.Require();

				let terminal_id = I64At(&Parameters, 0) as u64;

				M!(provider
					.DisposeTerminal(terminal_id)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		"Terminal.Resize" | "$terminal:resize" => {
			effect!(run_time, {
				let provider:Arc<dyn Terminal::Provider::Trait> =
					run_time.Environment.Require();

				let terminal_id = match Parameters.get(0) {
					Some(Value::Number(n)) => n.as_u64().unwrap_or(0),
					Some(Value::String(s)) => {
						s.rsplit(':')
							.next()
							.and_then(|token| token.parse::<u64>().ok())
							.unwrap_or(0)
					},
					_ => 0,
				};

				let cols = U64AtOr(&Parameters, 1, 80) as u16;

				let rows = U64AtOr(&Parameters, 2, 24) as u16;

				M!(provider
					.ResizeTerminal(terminal_id, cols, rows)
					.await
					.map(|()| json!(null))
					|> Text)
			})
		},

		"Terminal.GetProcessId" | "Terminal.GetProcessID" => {
			effect!(run_time, {
				let Provider:Arc<dyn Terminal::Provider::Trait> =
					run_time.Environment.Require();

				let Handle = ValAt(&Parameters, 0);

				let ID:u64 = match Handle.as_u64() {
					Some(n) => n,

					_ => {
						match Handle.as_str() {
							Some(s) => {
								s.trim_start_matches("terminal:")
									.parse()
									.unwrap_or(0)
							},

							_ => 0,
						}
					},
				};

				match Provider.GetTerminalProcessID(ID).await {
					Ok(Some(PID)) => Ok(json!(PID)),
					Ok(None) => {
						Store::Discard::Ack(Store::Discard::Reason::New(
							"Effect:Terminal",
						))
					},
					Err(Error) => Err(Error.to_string()),
				}
			})
		},

		// `$terminal:show` / `$terminal:hide` - Cocoon's window namespace shim
		// calls these when extensions invoke `terminal.show(preserveFocus)` or
		// `terminal.hide()`. Wire through the same `ShowTerminal` /
		// `HideTerminal` provider path that the `terminal:show` /
		// `terminal:hide` IPC handlers use so both call sites share one
		// implementation.
		"$terminal:show" | "Terminal.Show" | "Terminal.ShowTerminal" => {
			effect!(run_time, {
				let provider:Arc<dyn Terminal::Provider::Trait> =
					run_time.Environment.Require();

				let terminal_id = U64At(&Parameters, 0);

				let preserve_focus = BoolAt(&Parameters, 1);

				M!(provider
					.ShowTerminal(terminal_id, preserve_focus)
					.await
					.map(|()| json!(null))
					|> Text)
			})
		},

		"$terminal:hide" | "Terminal.Hide" | "Terminal.HideTerminal" => {
			effect!(run_time, {
				let provider:Arc<dyn Terminal::Provider::Trait> =
					run_time.Environment.Require();

				let terminal_id = U64At(&Parameters, 0);

				M!(provider
					.HideTerminal(terminal_id)
					.await
					.map(|()| json!(null))
					|> Text)
			})
		},

		// MainThreadTerminalServiceShape process events. Mountain's provider
		// owns the PTY, so these are mirrored to Sky's terminal channels.
		"Terminal.SendProcessData"
		| "$terminal:sendProcessData"
		| "sendProcessData" => {
			effect!(run_time, {
				let ID = I64At(&Parameters, 0) as u64;

				let Data = StringAt(&Parameters, 1);

				let _ = run_time.Environment.ApplicationHandle.emit(
					"sky://terminal/data",
					json!({ "data": Data, "id": ID }),
				);

				Ok(json!(null))
			})
		},

		"Terminal.SendProcessExit"
		| "$terminal:sendProcessExit"
		| "sendProcessExit" => {
			effect!(run_time, {
				let ID = I64At(&Parameters, 0) as u64;

				let ExitCode =
					Parameters.get(1).cloned().unwrap_or(Value::Null);

				// An extension pseudoterminal exits through its own
				// `ExtHostPseudoterminal.onDidClose`; retire the Mountain
				// registry entry and tell the ext host the terminal closed.
				let WasExtension = crate::Environment::TerminalProvider::RemoveExtensionTerminal(ID);

				let _ = run_time.Environment.ApplicationHandle.emit(
					"sky://terminal/exit",
					json!({ "exitCode": ExitCode, "id": ID }),
				);

				if WasExtension {
					let _ = crate::Vine::Client::SendNotification::Fn(
						"cocoon-main".to_string(),
						"$acceptTerminalClosed".to_string(),
						json!({ "id": ID }),
					)
					.await;

					let _ = crate::Vine::Client::SendNotification::Fn(
						"cocoon-main".to_string(),
						"$closeTerminal".to_string(),
						json!([ID]),
					)
					.await;
				}

				Ok(json!(null))
			})
		},

		"Terminal.SendProcessProperty"
		| "$terminal:sendProcessProperty"
		| "sendProcessProperty" => {
			effect!(run_time, {
				let ID = I64At(&Parameters, 0) as u64;

				let Property =
					Parameters.get(1).cloned().unwrap_or(Value::Null);

				let _ = run_time.Environment.ApplicationHandle.emit(
					"sky://terminal/property-changed",
					json!({ "id": ID, "property": Property }),
				);

				Ok(json!(null))
			})
		},

		"Terminal.SendProcessReady"
		| "$terminal:sendProcessReady"
		| "sendProcessReady" => {
			effect!(run_time, {
				let ID = I64At(&Parameters, 0) as u64;

				let PID =
					Parameters.get(1).and_then(Value::as_u64).unwrap_or(0);

				let Cwd = StringAt(&Parameters, 2);

				let _ = run_time.Environment.ApplicationHandle.emit(
					"sky://terminal/processId",
					json!({ "cwd": Cwd, "id": ID, "pid": PID }),
				);

				Ok(json!(null))
			})
		},

		// Provider registration state snapshot consumed by Sky's terminal
		// bridge (`Terminal.GetProviders`): profile/link registrations live in
		// `ProviderRegistration.LanguageProviders`, completion/quick-fix
		// registrations in the MainThread service registries.
		"Terminal.GetProviders" => {
			effect!(run_time, {
				let Registration = &run_time
					.Environment
					.ApplicationState
					.Extension
					.ProviderRegistration;

				let Services = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let mut Profiles:Vec<Value> = Registration
					.GetProviders()
					.values()
					.filter(|Dto| {
						matches!(
							Dto.ProviderType,
							ProviderType::Enum::TerminalProfile
						)
					})
					.filter_map(|Dto| {
						let ProviderID = Dto
							.Options
							.as_ref()
							.and_then(|Options| Options.get("providerId"))
							.and_then(Value::as_str)?;

						if ProviderID.is_empty() {
							return None;
						}

						Some(json!({
							"extensionId": Dto.ExtensionIdentifier.as_str().unwrap_or(""),
							"handle": Dto.Handle,
							"providerId": ProviderID,
						}))
					})
					.collect();

				Profiles.sort_by_key(|Entry| {
					Entry.get("handle").and_then(Value::as_u64)
				});

				let mut Links:Vec<Value> = Registration
					.GetProviders()
					.values()
					.filter(|Dto| {
						matches!(
							Dto.ProviderType,
							ProviderType::Enum::TerminalLink
						)
					})
					.map(|Dto| json!({ "handle": Dto.Handle }))
					.collect();

				Links.sort_by_key(|Entry| {
					Entry.get("handle").and_then(Value::as_u64)
				});

				let mut Completions:Vec<Value> = Services
					.TerminalCompletionProviders
					.Values()
					.into_iter()
					.map(|Entry| {
						json!({
							"extensionId": Entry.get("extensionId").cloned().unwrap_or(Value::Null),
							"handle": Entry.get("handle").cloned().unwrap_or(Value::Null),
							"providerId": Entry.get("providerId").cloned().unwrap_or(Value::Null),
							"triggerCharacters": Entry
								.get("triggerCharacters")
								.cloned()
								.unwrap_or_else(|| json!([])),
						})
					})
					.collect();

				Completions.sort_by_key(|Entry| {
					Entry.get("handle").and_then(Value::as_u64)
				});

				let mut QuickFixes:Vec<Value> = Services
					.TerminalQuickFixProviders
					.Values()
					.into_iter()
					.map(|Entry| {
						json!({
							"extensionId": Entry.get("extensionId").cloned().unwrap_or(Value::Null),
							"handle": Entry.get("handle").cloned().unwrap_or(Value::Null),
							"providerId": Entry.get("providerId").cloned().unwrap_or(Value::Null),
						})
					})
					.collect();

				QuickFixes.sort_by_key(|Entry| {
					Entry.get("handle").and_then(Value::as_u64)
				});

				let (DefaultProfile, AutomationProfile) =
					crate::Environment::MountainEnvironment::EnvironmentProvider::ResolveTerminalProfiles(
						&run_time.Environment,
					)
					.await;

				Ok(json!({
					"completions": Completions,
					"defaultProfile": {
						"args": DefaultProfile.Args,
						"automationProfile": {
							"args": AutomationProfile.Args,
							"name": AutomationProfile.Name,
							"path": AutomationProfile.Path,
						},
						"name": DefaultProfile.Name,
						"path": DefaultProfile.Path,
					},
					"defaultProfilePhase": crate::Environment::TerminalProvider::DefaultProfilePhase(),
					"links": Links,
					"phases": crate::Environment::TerminalProvider::TerminalProviderPhasesSnapshot(),
					"profiles": Profiles,
					"quickFixes": QuickFixes,
				}))
			})
		},

		// Terminal provider callbacks: Mountain-owned senders for the
		// `$provide*`/`$activateLink` reverse routes. A frontend may invoke
		// these through `DispatchFrontendCommand`; `TerminalProvider` validates
		// the same registration state `Terminal.GetProviders` publishes.
		"Terminal.ProvideLinks" | "$terminal:provideLinks" => {
			effect!(run_time, {
				let TerminalID = TerminalIDParamOf(&Parameters);

				let Line = Parameters
					.get("line")
					.and_then(Value::as_str)
					.map(str::to_string)
					.unwrap_or_else(|| StringAt(&Parameters, 1));

				let Reply = M!(crate::Environment::TerminalProvider::ProvideTerminalLinks(
					&run_time.Environment,
					TerminalID,
					Line
				)
				.await
				|> Text)?;

				Ok(Reply)
			})
		},

		"Terminal.ActivateLink" | "$terminal:activateLink" => {
			effect!(run_time, {
				let TerminalID = TerminalIDParamOf(&Parameters);

				let LinkID = Parameters
					.get("linkId")
					.and_then(Value::as_u64)
					.unwrap_or_else(|| U64At(&Parameters, 1));

				M!(crate::Environment::TerminalProvider::ActivateTerminalLink(
					&run_time.Environment,
					TerminalID,
					LinkID
				)
				.await
				.map(|_| json!(null))
				|> Text)
			})
		},

		"Terminal.ProvideTerminalCompletions"
		| "$terminal:provideTerminalCompletions" => {
			effect!(run_time, {
				let ProviderID = ProviderIDParamOf(&Parameters);

				let Options = OptionsParamOf(&Parameters);

				let Reply = M!(crate::Environment::TerminalProvider::ProvideTerminalCompletions(
					&run_time.Environment,
					ProviderID,
					Options
				)
				.await
				|> Text)?;

				Ok(Reply)
			})
		},

		"Terminal.ProvideTerminalQuickFixes"
		| "$terminal:provideTerminalQuickFixes" => {
			effect!(run_time, {
				let ProviderID = ProviderIDParamOf(&Parameters);

				let MatchResult = MatchResultParamOf(&Parameters);

				let Reply = M!(crate::Environment::TerminalProvider::ProvideTerminalQuickFixes(
					&run_time.Environment,
					ProviderID,
					MatchResult
				)
				.await
				|> Text)?;

				Ok(Reply)
			})
		},

		"Terminal.CreateContributedProfileTerminal"
		| "$terminal:createContributedProfileTerminal" => {
			effect!(run_time, {
				let ProviderID = ProviderIDParamOf(&Parameters);

				let Options = OptionsParamOf(&Parameters);

				let Reply = M!(crate::Environment::TerminalProvider::CreateContributedProfileTerminal(
					&run_time.Environment,
					ProviderID,
					Options
				)
				.await
				|> Text)?;

				Ok(Reply)
			})
		},

		// Terminal provider registrations: the extension host sends string
		// provider ids (profile/quick-fix id, extension id for completions).
		// Map each id to a stable high-range handle and store the handle in
		// the shared registries through the provider defaults.
		"Terminal.RegisterProfileProvider" | "registerProfileProvider" => {
			effect!(run_time, {
				let provider:Arc<dyn Terminal::Provider::Trait> =
					run_time.Environment.Require();

				let ProviderID = ProviderIDOf(&Parameters);

				if ProviderID.is_empty() {
					return Err(
						"registerProfileProvider: empty provider id"
							.to_string(),
					);
				}

				let ExtensionID = ExtensionIDOf(&Parameters);

				let Handle = ProviderHandleOf(&ProviderID);

				M!(provider
					.RegisterTerminalProfileProvider(
						Handle,
						"cocoon-main".to_string()
					)
					.await
					.map(|_| json!(null))
					|> Text)?;

				let Registration = &run_time
					.Environment
					.ApplicationState
					.Extension
					.ProviderRegistration;

				if let Some(mut Dto) = Registration.GetProvider(Handle) {
					Dto.ExtensionIdentifier = json!(ExtensionID);

					Dto.Options =
						Some(json!({ "providerId": ProviderID.clone() }));

					Registration.RegisterProvider(Handle, Dto);
				}

				crate::Environment::TerminalProvider::MarkTerminalProviderPhase(
					&crate::Environment::TerminalProvider::TerminalProviderPhaseKey(
						"profile",
						&ProviderID,
					),
					"ProviderRegistered",
				);

				Ok(json!(null))
			})
		},

		"Terminal.UnregisterProfileProvider" | "unregisterProfileProvider" => {
			effect!(run_time, {
				let ProviderID = ProviderIDOf(&Parameters);

				if ProviderID.is_empty() {
					return Err(
						"unregisterProfileProvider: empty provider id"
							.to_string(),
					);
				}

				let Handle = ProviderHandleOf(&ProviderID);

				crate::Environment::TerminalProvider::ForgetTerminalProviderPhase(
					&crate::Environment::TerminalProvider::TerminalProviderPhaseKey(
						"profile",
						&ProviderID,
					),
				);

				run_time
					.Environment
					.ApplicationState
					.Extension
					.ProviderRegistration
					.UnregisterProvider(Handle);

				Ok(json!(null))
			})
		},

		"Terminal.RegisterCompletionProvider" | "registerCompletionProvider" => {
			effect!(run_time, {
				let provider:Arc<dyn Terminal::Provider::Trait> =
					run_time.Environment.Require();

				let ProviderID = ProviderIDOf(&Parameters);

				if ProviderID.is_empty() {
					return Err(
						"registerCompletionProvider: empty provider id"
							.to_string(),
					);
				}

				let ExtensionID = ExtensionIDOf(&Parameters);

				let Handle = ProviderHandleOf(&ProviderID);

				M!(provider
					.RegisterTerminalCompletionProvider(
						Handle,
						"cocoon-main".to_string()
					)
					.await
					.map(|_| json!(null))
					|> Text)?;

				let TriggerCharacters:Vec<Value> = Parameters
					.get("triggerCharacters")
					.and_then(Value::as_array)
					.cloned()
					.unwrap_or_else(|| {
						Parameters
							.as_array()
							.map(|Items| {
								Items.iter().skip(2).cloned().collect()
							})
							.unwrap_or_default()
					});

				let Registry = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services
					.TerminalCompletionProviders;

				Registry.UpdateEntry(&Handle.to_string(), |Entry| {
					Entry.insert(
						"extensionId".to_string(),
						json!(ExtensionID),
					);

					Entry.insert(
						"providerId".to_string(),
						json!(ProviderID),
					);

					Entry.insert(
						"triggerCharacters".to_string(),
						json!(TriggerCharacters),
					);
				});

				crate::Environment::TerminalProvider::MarkTerminalProviderPhase(
					&crate::Environment::TerminalProvider::TerminalProviderPhaseKey(
						"completion",
						&ProviderID,
					),
					"ProviderRegistered",
				);

				Ok(json!(null))
			})
		},

		"Terminal.UnregisterCompletionProvider" | "unregisterCompletionProvider" => {
			effect!(run_time, {
				let ProviderID = ProviderIDOf(&Parameters);

				if ProviderID.is_empty() {
					return Err(
						"unregisterCompletionProvider: empty provider id"
							.to_string(),
					);
				}

				let Handle = ProviderHandleOf(&ProviderID);

				crate::Environment::TerminalProvider::ForgetTerminalProviderPhase(
					&crate::Environment::TerminalProvider::TerminalProviderPhaseKey(
						"completion",
						&ProviderID,
					),
				);

				run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services
					.TerminalCompletionProviders
					.Remove(&Handle.to_string());

				Ok(json!(null))
			})
		},

		"Terminal.RegisterQuickFixProvider" | "registerQuickFixProvider" => {
			effect!(run_time, {
				let provider:Arc<dyn Terminal::Provider::Trait> =
					run_time.Environment.Require();

				let ProviderID = ProviderIDOf(&Parameters);

				if ProviderID.is_empty() {
					return Err(
						"registerQuickFixProvider: empty provider id"
							.to_string(),
					);
				}

				let ExtensionID = ExtensionIDOf(&Parameters);

				let Handle = ProviderHandleOf(&ProviderID);

				M!(provider
					.RegisterTerminalQuickFixProvider(
						Handle,
						"cocoon-main".to_string()
					)
					.await
					.map(|_| json!(null))
					|> Text)?;

				let Registry = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services
					.TerminalQuickFixProviders;

				Registry.UpdateEntry(&Handle.to_string(), |Entry| {
					Entry.insert(
						"extensionId".to_string(),
						json!(ExtensionID),
					);

					Entry.insert(
						"providerId".to_string(),
						json!(ProviderID),
					);
				});

				crate::Environment::TerminalProvider::MarkTerminalProviderPhase(
					&crate::Environment::TerminalProvider::TerminalProviderPhaseKey(
						"quickFix",
						&ProviderID,
					),
					"ProviderRegistered",
				);

				Ok(json!(null))
			})
		},

		"Terminal.UnregisterQuickFixProvider" | "unregisterQuickFixProvider" => {
			effect!(run_time, {
				let ProviderID = ProviderIDOf(&Parameters);

				if ProviderID.is_empty() {
					return Err(
						"unregisterQuickFixProvider: empty provider id"
							.to_string(),
					);
				}

				let Handle = ProviderHandleOf(&ProviderID);

				crate::Environment::TerminalProvider::ForgetTerminalProviderPhase(
					&crate::Environment::TerminalProvider::TerminalProviderPhaseKey(
						"quickFix",
						&ProviderID,
					),
				);

				run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services
					.TerminalQuickFixProviders
					.Remove(&Handle.to_string());

				Ok(json!(null))
			})
		},

		// The ext host keeps a link-provider set and starts/stops the relay as
		// a whole; mint one handle per start and drop every terminal-link
		// registration on stop.
		"Terminal.StartLinkProvider" | "startLinkProvider" => {
			effect!(run_time, {
				let provider:Arc<dyn Terminal::Provider::Trait> =
					run_time.Environment.Require();

				let Handle = run_time
					.Environment
					.ApplicationState
					.GetNextProviderHandle();

				M!(provider
					.RegisterTerminalLinkProvider(
						Handle,
						"cocoon-main".to_string()
					)
					.await
					.map(|_| json!(null))
					|> Text)?;

				crate::Environment::TerminalProvider::MarkTerminalProviderPhase(
					&crate::Environment::TerminalProvider::TerminalProviderPhaseKey(
						"link",
						"",
					),
					"ProviderRegistered",
				);

				Ok(json!(null))
			})
		},

		"Terminal.StopLinkProvider" | "stopLinkProvider" => {
			effect!(run_time, {
				let Registration = &run_time
					.Environment
					.ApplicationState
					.Extension
					.ProviderRegistration;

				let Handles:Vec<u32> = Registration
					.LanguageProviders
					.range_cloned::<u64, _>(..)
					.filter(|(_, Dto)| {
						matches!(
							Dto.ProviderType,
							ProviderType::Enum::TerminalLink
						)
					})
					.map(|(Handle, _)| Handle as u32)
					.collect();

				for Handle in Handles {
					Registration.UnregisterProvider(Handle);
				}

				crate::Environment::TerminalProvider::ForgetTerminalProviderPhase(
					&crate::Environment::TerminalProvider::TerminalProviderPhaseKey(
						"link",
						"",
					),
				);

				Ok(json!(null))
			})
		},

		// Capability toggles without a Mountain backing service are
		// acknowledged so the extension host proceeds.
		"Terminal.RegisterProcessSupport"
		| "$terminal:registerProcessSupport"
		| "registerProcessSupport"
		| "Terminal.StartSendingDataEvents"
		| "startSendingDataEvents"
		| "Terminal.StopSendingDataEvents"
		| "stopSendingDataEvents"
		| "Terminal.StartSendingCommandEvents"
		| "startSendingCommandEvents"
		| "Terminal.StopSendingCommandEvents"
		| "stopSendingCommandEvents" => {
			effect!(_run_time, { Ok(json!(null)) })
		},

		// MainThreadTerminalServiceShape.$setEnvironmentVariableCollection:
		// mirror one extension's environment-variable collection into the
		// process-global registry `TerminalProvider::CreateTerminal` reads.
		// Payload is the Relay-normalized positional array
		// `[extensionIdentifier, persistent, collection, descriptionMap]`;
		// an object with the same names is accepted too.
		"Terminal.SetEnvironmentVariableCollection"
		| "$terminal:setEnvironmentVariableCollection"
		| "setEnvironmentVariableCollection" => {
			effect!(_run_time, {
				use crate::Environment::TerminalEnvironmentCollection;

				let ExtensionID = match Parameters.get(0) {
					Some(Value::String(Text)) => Text.clone(),

					_ => Parameters
						.get("extensionId")
						.or_else(|| Parameters.get("extension_id"))
						.and_then(Value::as_str)
						.unwrap_or("")
						.to_string(),
				};

				if ExtensionID.is_empty() {
					return Err(
						"setEnvironmentVariableCollection: empty extension \
						 id"
							.to_string(),
					);
				}

				let Persistent = match Parameters.get(1) {
					Some(Value::Bool(Flag)) => *Flag,

					_ => Parameters
						.get("persistent")
						.and_then(Value::as_bool)
						.unwrap_or(false),
				};

				let Collection = Parameters
					.get(2)
					.or_else(|| Parameters.get("collection"))
					.cloned()
					.unwrap_or(Value::Null);

				TerminalEnvironmentCollection::Clear(&ExtensionID);

				TerminalEnvironmentCollection::SetPersistent(
					&ExtensionID,
					Persistent,
				);

				if let Some(Entries) = Collection.as_array() {
					for Entry in Entries {
						let Some(Pair) = Entry.as_array() else {
							continue;
						};

						let Variable = Pair
							.first()
							.and_then(Value::as_str)
							.unwrap_or("")
							.to_string();

						let Mutator =
							Pair.get(1).cloned().unwrap_or(Value::Null);

						let ValueText = Mutator
							.get("value")
							.and_then(Value::as_str)
							.unwrap_or("")
							.to_string();

						let Kind = Mutator
							.get("type")
							.and_then(Value::as_u64)
							.unwrap_or(1);

						if Variable.is_empty() {
							continue;
						}

						match Kind {
							2 => TerminalEnvironmentCollection::Append(
								&ExtensionID,
								Variable,
								ValueText,
							),

							3 => TerminalEnvironmentCollection::Prepend(
								&ExtensionID,
								Variable,
								ValueText,
							),

							_ => TerminalEnvironmentCollection::Replace(
								&ExtensionID,
								Variable,
								ValueText,
							),
						}
					}
				}

				// `descriptionMap` is `[key, { description }][]`; the first
				// description labels the whole collection.
				let Description = Parameters
					.get(3)
					.and_then(Value::as_array)
					.and_then(|Entries| {
						Entries.iter().find_map(|Entry| {
							Entry
								.as_array()
								.and_then(|Pair| Pair.get(1))
								.and_then(|Record| {
									Record.get("description")
								})
								.and_then(Value::as_str)
								.map(str::to_string)
						})
					});

				if let Some(Description) = Description {
					TerminalEnvironmentCollection::SetDescription(
						&ExtensionID,
						Some(Description),
					);
				}

				Ok(json!(null))
			})
		},

		_ => None,
	}
}
