//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Terminal::CreateEffect: terminal effect constructor
//!
//! ## Contract
//!
//! - `Fn<R: Runtime>(&str, Value) -> Option<Result<MappedEffect, String>>`:
//!   handles `$terminal:create`, `$terminal:sendText`, `$terminal:dispose`,
//!   `Terminal.Resize`/`$terminal:resize`, `Terminal.GetProcessID`,
//!   `Terminal.Show`/`$terminal:show`, `Terminal.Hide`/`$terminal:hide` and the
//!   terminal provider, process-event, profile/link/completion/quick-fix and
//!   environment-variable-collection arms; returns `None` otherwise.
//!
//! ## Limits
//!
//! - Does not cover every method under the claimed prefixes; an unlisted
//!   `$terminal:*` or `Terminal.*` method fails in the dispatcher.
//! - The router contract in `Terminal.rs` is the source of truth for the arm
//!   semantics; the helper leaves under `Provider`, `TerminalID`, `Params` and
//!   `Create` parse the payload shapes.

/// Builds the effect for a terminal method, or returns `None` when
/// `MethodName` is not matched.
///
/// The returned effect resolves to the provider result or an error string.
pub fn Fn<R: Runtime>(
	MethodName: &str,

	Parameters: Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		"$terminal:create" => {
			effect!(run_time, {
				let provider: Arc<
					dyn Terminal::Provider::TerminalProviderTrait,
				> = run_time.Environment.Require();

				let (ExtHostTerminalID, Options) =
					TerminalCreateArgumentsOf(&Parameters);

				let Options = WithExtHostTerminalID(Options, ExtHostTerminalID);

				M!(provider.CreateTerminal(Options).await |> Text)
			})
		},

		// MainThreadTerminalServiceShape.$createTerminal(extHostTerminalId,
		// config): the config is the second argument.
		"Terminal.CreateTerminal"
		| "Terminal.Create"
		| "$terminal:createTerminal" => {
			effect!(run_time, {
				let provider: Arc<
					dyn Terminal::Provider::TerminalProviderTrait,
				> = run_time.Environment.Require();

				let (ExtHostTerminalID, Options) =
					TerminalCreateArgumentsOf(&Parameters);

				let Options = WithExtHostTerminalID(Options, ExtHostTerminalID);

				M!(provider.CreateTerminal(Options).await |> Text)?;

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Terminal",
					),
				)
			})
		},

		"$terminal:sendText"
		| "Terminal.SendText"
		| "Terminal.SendTextToTerminal" => {
			effect!(run_time, {
				let provider: Arc<
					dyn Terminal::Provider::TerminalProviderTrait,
				> = run_time.Environment.Require();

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
				let provider: Arc<
					dyn Terminal::Provider::TerminalProviderTrait,
				> = run_time.Environment.Require();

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
				let provider: Arc<
					dyn Terminal::Provider::TerminalProviderTrait,
				> = run_time.Environment.Require();

				let terminal_id =
					Parameters.get(0).and_then(TerminalIDOf).unwrap_or(0);

				let cols = U64AtOr(&Parameters, 1, 80) as u16;

				let rows = U64AtOr(&Parameters, 2, 24) as u16;

				M!(provider
					.ResizeTerminal(terminal_id, cols, rows)
					.await
					.map(|()| json!(null))
					|> Text)
			})
		},

		"Terminal.GetProcessID" | "Terminal.GetProcessId" => {
			effect!(run_time, {
				let Provider: Arc<
					dyn Terminal::Provider::TerminalProviderTrait,
				> = run_time.Environment.Require();

				let Handle = ValAt(&Parameters, 0);

				let ID: u64 = TerminalIDOf(&Handle).unwrap_or(0);

				match Provider.GetTerminalProcessID(ID).await {
					Ok(Some(PID)) => Ok(json!(PID)),
					Ok(None) => {
						Store::Foundation::Discard::Ack::Fn(
							Store::Foundation::Discard::Reason::DiscardReasonRow::New(
								"Effect:Terminal",
							),
						)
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
				let provider: Arc<
					dyn Terminal::Provider::TerminalProviderTrait,
				> = run_time.Environment.Require();

				let terminal_id =
					Parameters.get(0).and_then(TerminalIDOf).unwrap_or(0);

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
				let provider: Arc<
					dyn Terminal::Provider::TerminalProviderTrait,
				> = run_time.Environment.Require();

				let terminal_id =
					Parameters.get(0).and_then(TerminalIDOf).unwrap_or(0);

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

				let _ = crate::IPC::SkyEmit::LogSkyEmit(
					&run_time.Environment.ApplicationHandle,
					"sky://terminal/data",
					json!({ "data": Data, "id": ID }),
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Terminal",
					),
				)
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
				let WasExtension = crate::Environment::TerminalProvider::Extensions::RemoveExtensionTerminal::Fn(ID);

				let _ = crate::IPC::SkyEmit::LogSkyEmit(
					&run_time.Environment.ApplicationHandle,
					"sky://terminal/exit",
					json!({ "exitCode": ExitCode, "id": ID }),
				);

				if WasExtension {
					#[cfg(feature = "ReactorBestEffort")]
					{
						crate::IPC::WindServiceHandlers::Shared::Utilities::ReactorNotify::Notify(
							"cocoon-main",

							&("$acceptTerminalClosed".to_string()),

							json!({ "id": ID }),
						);
					}

					#[cfg(not(feature = "ReactorBestEffort"))]
					{
						match Vine::Client::Dispatch::SendNotification::Fn(
							"cocoon-main".to_string(),
							"$acceptTerminalClosed".to_string(),
							json!({ "id": ID }),
						)
						.await
						{
							Ok(()) => {},

							Err(Error) => {
								crate::dev_log!(
									"ipc",
									"warn: [SkyEmit] Cocoon notification failed: {:?}",
									Error
								);
							},
						}
					}

					#[cfg(feature = "ReactorBestEffort")]
					{
						crate::IPC::WindServiceHandlers::Shared::Utilities::ReactorNotify::Notify(
							"cocoon-main",

							&("$closeTerminal".to_string()),

							json!([ID]),
						);
					}

					#[cfg(not(feature = "ReactorBestEffort"))]
					{
						match Vine::Client::Dispatch::SendNotification::Fn(
							"cocoon-main".to_string(),
							"$closeTerminal".to_string(),
							json!([ID]),
						)
						.await
						{
							Ok(()) => {},

							Err(Error) => {
								crate::dev_log!(
									"ipc",
									"warn: [SkyEmit] Cocoon notification failed: {:?}",
									Error
								);
							},
						}
					}
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Terminal",
					),
				)
			})
		},

		"Terminal.SendProcessProperty"
		| "$terminal:sendProcessProperty"
		| "sendProcessProperty" => {
			effect!(run_time, {
				let ID = I64At(&Parameters, 0) as u64;

				let Property =
					Parameters.get(1).cloned().unwrap_or(Value::Null);

				let _ = crate::IPC::SkyEmit::LogSkyEmit(
					&run_time.Environment.ApplicationHandle,
					"sky://terminal/property-changed",
					json!({ "id": ID, "property": Property }),
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Terminal",
					),
				)
			})
		},

		"Terminal.SendProcessReady"
		| "$terminal:sendProcessReady"
		| "sendProcessReady" => {
			effect!(run_time, {
				let ID = I64At(&Parameters, 0) as u64;

				let PID =
					Parameters.get(1).and_then(Value::as_u64).unwrap_or(0);

				let CWD = StringAt(&Parameters, 2);

				let _ = crate::IPC::SkyEmit::LogSkyEmit(
					&run_time.Environment.ApplicationHandle,
					"sky://terminal/processId",
					json!({ "cwd": CWD, "id": ID, "pid": PID }),
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Terminal",
					),
				)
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

				let mut Profiles: Vec<Value> = Registration
					.GetProviders()
					.values()
					.filter(|DTO| {
						matches!(
							DTO.ProviderType,
							ProviderType::DTOProviderType::TerminalProfile
						)
					})
					.filter_map(|DTO| {
						let ProviderID = DTO
							.Options
							.as_ref()
							.and_then(|Options| Options.get("providerId"))
							.and_then(Value::as_str)?;

						if ProviderID.is_empty() {
							return None;
						}

						Some(json!({
							"extensionId": DTO.ExtensionIdentifier.as_str().unwrap_or(""),
							"handle": DTO.Handle,
							"providerId": ProviderID,
						}))
					})
					.collect();

				Profiles.sort_by_key(|Entry| {
					Entry.get("handle").and_then(Value::as_u64)
				});

				let mut Links: Vec<Value> = Registration
					.GetProviders()
					.values()
					.filter(|DTO| {
						matches!(
							DTO.ProviderType,
							ProviderType::DTOProviderType::TerminalLink
						)
					})
					.map(|DTO| json!({ "handle": DTO.Handle }))
					.collect();

				Links.sort_by_key(|Entry| {
					Entry.get("handle").and_then(Value::as_u64)
				});

				let mut Completions: Vec<Value> = Services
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

				let mut QuickFixes: Vec<Value> = Services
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
					crate::Environment::MountainEnvironment::EnvironmentProvider::Identity::ResolveTerminalProfiles::Fn(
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
					"defaultProfilePhase": crate::Environment::TerminalProvider::Profiles::Default::DefaultProfilePhase::Fn(),
					"links": Links,
					"phases": crate::Environment::TerminalProvider::Providers::Phase::TerminalProviderPhasesSnapshot::Fn(),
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

				let Reply = M!(crate::Environment::TerminalProvider::Providers::Requests::ProvideTerminalLinks::Fn(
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

				M!(crate::Environment::TerminalProvider::Providers::Requests::ActivateTerminalLink::Fn(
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
				let ProviderID = ProviderIDOf(&Parameters);

				let Options = OptionsParamOf(&Parameters);

				let Reply = M!(crate::Environment::TerminalProvider::Providers::Requests::ProvideTerminalCompletions::Fn(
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
				let ProviderID = ProviderIDOf(&Parameters);

				let MatchResult = MatchResultParamOf(&Parameters);

				let Reply = M!(crate::Environment::TerminalProvider::Providers::Requests::ProvideTerminalQuickFixes::Fn(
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
				let ProviderID = ProviderIDOf(&Parameters);

				let Options = OptionsParamOf(&Parameters);

				let Reply = M!(crate::Environment::TerminalProvider::Providers::Requests::CreateContributedProfileTerminal::Fn(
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
				let provider: Arc<
					dyn Terminal::Provider::TerminalProviderTrait,
				> = run_time.Environment.Require();

				let ProviderID = ProviderIDOf(&Parameters);

				if ProviderID.is_empty() {
					return Err("registerProfileProvider: empty provider id"
						.to_string());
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

				if let Some(mut DTO) = Registration.GetProvider(Handle) {
					DTO.ExtensionIdentifier = json!(ExtensionID);

					DTO.Options =
						Some(json!({ "providerId": ProviderID.clone() }));

					#[cfg(not(feature = "ReactorExtensionState"))]
					Registration.RegisterProvider(Handle, DTO);

					#[cfg(feature = "ReactorExtensionState")]
					Registration.RegisterProvider(Handle, DTO).await;
				}

				crate::Environment::TerminalProvider::Providers::Phase::MarkTerminalProviderPhase::Fn(
					&crate::Environment::TerminalProvider::Providers::Phase::TerminalProviderPhaseKey::Fn(
						"profile",

						&ProviderID,
					),

					"ProviderRegistered",
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Terminal",
					),
				)
			})
		},

		"Terminal.UnregisterProfileProvider" | "unregisterProfileProvider" => {
			effect!(run_time, {
				let ProviderID = ProviderIDOf(&Parameters);

				if ProviderID.is_empty() {
					return Err("unregisterProfileProvider: empty provider id"
						.to_string());
				}

				let Handle = ProviderHandleOf(&ProviderID);

				crate::Environment::TerminalProvider::Providers::Phase::ForgetTerminalProviderPhase::Fn(
					&crate::Environment::TerminalProvider::Providers::Phase::TerminalProviderPhaseKey::Fn(
						"profile",

						&ProviderID,
					),
				);

				#[cfg(not(feature = "ReactorExtensionState"))]
				run_time
					.Environment
					.ApplicationState
					.Extension
					.ProviderRegistration
					.UnregisterProvider(Handle);

				#[cfg(feature = "ReactorExtensionState")]
				run_time
					.Environment
					.ApplicationState
					.Extension
					.ProviderRegistration
					.UnregisterProvider(Handle)
					.await;

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Terminal",
					),
				)
			})
		},

		"Terminal.RegisterCompletionProvider"
		| "registerCompletionProvider" => {
			effect!(run_time, {
				let provider: Arc<
					dyn Terminal::Provider::TerminalProviderTrait,
				> = run_time.Environment.Require();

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

				let TriggerCharacters: Vec<Value> = Parameters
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

				// The reactor command closure owns its captures; the phase
				// marker below still reads `ProviderID`.
				let ProviderIDForUpdate = ProviderID.clone();

				crate::MainThreadWrite!(
					Registry,
					UpdateEntry(&Handle.to_string(), move |Entry| {
						Entry.insert(
							"extensionId".to_string(),
							json!(ExtensionID),
						);

						Entry.insert(
							"providerId".to_string(),
							json!(ProviderIDForUpdate),
						);

						Entry.insert(
							"triggerCharacters".to_string(),
							json!(TriggerCharacters),
						);
					})
				);

				crate::Environment::TerminalProvider::Providers::Phase::MarkTerminalProviderPhase::Fn(
					&crate::Environment::TerminalProvider::Providers::Phase::TerminalProviderPhaseKey::Fn(
						"completion",

						&ProviderID,
					),

					"ProviderRegistered",
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Terminal",
					),
				)
			})
		},

		"Terminal.UnregisterCompletionProvider"
		| "unregisterCompletionProvider" => {
			effect!(run_time, {
				let ProviderID = ProviderIDOf(&Parameters);

				if ProviderID.is_empty() {
					return Err(
						"unregisterCompletionProvider: empty provider id"
							.to_string(),
					);
				}

				let Handle = ProviderHandleOf(&ProviderID);

				crate::Environment::TerminalProvider::Providers::Phase::ForgetTerminalProviderPhase::Fn(
					&crate::Environment::TerminalProvider::Providers::Phase::TerminalProviderPhaseKey::Fn(
						"completion",

						&ProviderID,
					),
				);

				crate::MainThreadWrite!(
					run_time
						.Environment
						.ApplicationState
						.Feature
						.MainThread
						.Services
						.TerminalCompletionProviders,
					Remove(&Handle.to_string())
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Terminal",
					),
				)
			})
		},

		"Terminal.RegisterQuickFixProvider" | "registerQuickFixProvider" => {
			effect!(run_time, {
				let provider: Arc<
					dyn Terminal::Provider::TerminalProviderTrait,
				> = run_time.Environment.Require();

				let ProviderID = ProviderIDOf(&Parameters);

				if ProviderID.is_empty() {
					return Err("registerQuickFixProvider: empty provider id"
						.to_string());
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

				// The reactor command closure owns its captures; the phase
				// marker below still reads `ProviderID`.
				let ProviderIDForUpdate = ProviderID.clone();

				crate::MainThreadWrite!(
					Registry,
					UpdateEntry(&Handle.to_string(), move |Entry| {
						Entry.insert(
							"extensionId".to_string(),
							json!(ExtensionID),
						);

						Entry.insert(
							"providerId".to_string(),
							json!(ProviderIDForUpdate),
						);
					})
				);

				crate::Environment::TerminalProvider::Providers::Phase::MarkTerminalProviderPhase::Fn(
					&crate::Environment::TerminalProvider::Providers::Phase::TerminalProviderPhaseKey::Fn(
						"quickFix",

						&ProviderID,
					),

					"ProviderRegistered",
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Terminal",
					),
				)
			})
		},

		"Terminal.UnregisterQuickFixProvider"
		| "unregisterQuickFixProvider" => {
			effect!(run_time, {
				let ProviderID = ProviderIDOf(&Parameters);

				if ProviderID.is_empty() {
					return Err(
						"unregisterQuickFixProvider: empty provider id"
							.to_string(),
					);
				}

				let Handle = ProviderHandleOf(&ProviderID);

				crate::Environment::TerminalProvider::Providers::Phase::ForgetTerminalProviderPhase::Fn(
					&crate::Environment::TerminalProvider::Providers::Phase::TerminalProviderPhaseKey::Fn(
						"quickFix",

						&ProviderID,
					),
				);

				crate::MainThreadWrite!(
					run_time
						.Environment
						.ApplicationState
						.Feature
						.MainThread
						.Services
						.TerminalQuickFixProviders,
					Remove(&Handle.to_string())
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Terminal",
					),
				)
			})
		},

		// The ext host keeps a link-provider set and starts/stops the relay as
		// a whole; mint one handle per start and drop every terminal-link
		// registration on stop.
		"Terminal.StartLinkProvider" | "startLinkProvider" => {
			effect!(run_time, {
				let provider: Arc<
					dyn Terminal::Provider::TerminalProviderTrait,
				> = run_time.Environment.Require();

				#[cfg(not(feature = "ReactorRegistry"))]
				let Handle = run_time
					.Environment
					.ApplicationState
					.GetNextProviderHandle();

				#[cfg(feature = "ReactorRegistry")]
				let Handle = run_time
					.Environment
					.ApplicationState
					.GetNextProviderHandle()
					.await;

				M!(provider
					.RegisterTerminalLinkProvider(
						Handle,

						"cocoon-main".to_string()
					)
					.await
					.map(|_| json!(null))
					|> Text)?;

				crate::Environment::TerminalProvider::Providers::Phase::MarkTerminalProviderPhase::Fn(
					&crate::Environment::TerminalProvider::Providers::Phase::TerminalProviderPhaseKey::Fn(
						"link",

						"",
					),

					"ProviderRegistered",
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Terminal",
					),
				)
			})
		},

		"Terminal.StopLinkProvider" | "stopLinkProvider" => {
			effect!(run_time, {
				let Registration = &run_time
					.Environment
					.ApplicationState
					.Extension
					.ProviderRegistration;

				let Handles: Vec<u32> = Registration
					.LanguageProviders
					.range_cloned::<u64, _>(..)
					.filter(|(_, DTO)| {
						matches!(
							DTO.ProviderType,
							ProviderType::DTOProviderType::TerminalLink
						)
					})
					.map(|(Handle, _)| Handle as u32)
					.collect();

				for Handle in Handles {
					#[cfg(not(feature = "ReactorExtensionState"))]
					Registration.UnregisterProvider(Handle);

					#[cfg(feature = "ReactorExtensionState")]
					Registration.UnregisterProvider(Handle).await;
				}

				crate::Environment::TerminalProvider::Providers::Phase::ForgetTerminalProviderPhase::Fn(
					&crate::Environment::TerminalProvider::Providers::Phase::TerminalProviderPhaseKey::Fn(
						"link",

						"",
					),
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Terminal",
					),
				)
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
			effect!(_run_time, {
				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Terminal",
					),
				)
			})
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

					_ => {
						Parameters
							.get("extensionId")
							.or_else(|| Parameters.get("extension_id"))
							.and_then(Value::as_str)
							.unwrap_or("")
							.to_string()
					},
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

					_ => {
						Parameters
							.get("persistent")
							.and_then(Value::as_bool)
							.unwrap_or(false)
					},
				};

				let Collection = Parameters
					.get(2)
					.or_else(|| Parameters.get("collection"))
					.cloned()
					.unwrap_or(Value::Null);

				TerminalEnvironmentCollection::Mutations::Clear::Fn(
					&ExtensionID,
				);

				TerminalEnvironmentCollection::Mutations::SetPersistent::Fn(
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
							2 => {
								TerminalEnvironmentCollection::Mutations::Append::Fn(
									&ExtensionID,

									Variable,

									ValueText,
								)
							},

							3 => {
								TerminalEnvironmentCollection::Mutations::Prepend::Fn(
									&ExtensionID,

									Variable,

									ValueText,
								)
							},

							_ => {
								TerminalEnvironmentCollection::Mutations::Replace::Fn(
									&ExtensionID,

									Variable,

									ValueText,
								)
							},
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
								.and_then(|Record| Record.get("description"))
								.and_then(Value::as_str)
								.map(str::to_string)
						})
					});

				if let Some(Description) = Description {
					TerminalEnvironmentCollection::Mutations::SetDescription::Fn(
						&ExtensionID,

						Some(Description),
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Terminal",
					),
				)
			})
		},

		_ => None,
	}
}

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	LanguageFeature::DTO::ProviderType,
	Services::Surface::{
		Terminal,
		Terminal::Provider::TerminalProviderTrait as _,
	},
};
use serde_json::{Value, json};
use tauri::{Emitter, Runtime};

use crate::{
	Track::Effect::{
		CreateEffectForRequest::Utilities::Params::{
			Flag::BoolAt::Fn as BoolAt,
			Number::{
				I64At::Fn as I64At,
				U64At::Fn as U64At,
				U64AtOr::Fn as U64AtOr,
			},
			Text::StringAt::Fn as StringAt,
			Value::ValAt::Fn as ValAt,
		},
		MappedEffectType::MappedEffect::MappedEffectTypeMappedEffect as MappedEffect,
	},
	dev_log,
};
use super::{
	Create::{
		TerminalCreateArgumentsOf::Fn as TerminalCreateArgumentsOf,
		WithExtHostTerminalID::Fn as WithExtHostTerminalID,
	},
	Params::{
		MatchResultParamOf::Fn as MatchResultParamOf,
		OptionsParamOf::Fn as OptionsParamOf,
	},
	Provider::{
		ExtensionIDOf::Fn as ExtensionIDOf,
		ProviderHandleOf::Fn as ProviderHandleOf,
		ProviderIDOf::Fn as ProviderIDOf,
	},
	TerminalID::{
		TerminalIDOf::Fn as TerminalIDOf,
		TerminalIDParamOf::Fn as TerminalIDParamOf,
	},
};
