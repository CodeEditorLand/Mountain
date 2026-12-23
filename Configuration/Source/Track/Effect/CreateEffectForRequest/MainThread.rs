//! # CreateEffectForRequest::MainThread: MainThread* shape fallbacks
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: true for every method the generated
//!   `EffectClaims` table claims for `MainThread`: the MainThread shape methods
//!   Relay forwards as bare camelCase wire names that no dedicated domain owns
//!   (chat, notebook, testing, language-model, GitHub, power, tunnel,
//!   text-editor, bulk-edit, progress and provider-registration families), plus
//!   the `MainThreadLanguageFeaturesShape` camelCase registrations and support
//!   methods that the `LanguageFeatures` domain cannot claim without widening
//!   its `register_*_provider` predicate.
//! - `CreateEffect<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for every claimed method, or returns `None`
//!   when the method is not handled.
//! - MUST answer awaited calls with a typed result rather than an unknown
//!   method error: list queries return `[]`, counters return `0`, boolean
//!   predicates return `false`, optional lookups return `null`, and
//!   `Promise<void>` notifications are acknowledged with `null`.
//! - MUST route where a real backend exists: workspace edits go through
//!   `sky://workspace/applyEdit`, progress through the progress Sky-emits,
//!   decoration and text-editor operations through `sky://decoration/*` and
//!   `sky://editor/*`, `registerTextEditorProvider` through the Webview domain,
//!   `download` through HTTP, and `register*` provider notifications are
//!   acknowledged. Language-feature registrations and support methods delegate
//!   to `LanguageFeatures::CreateMainThreadRegistration` and
//!   `LanguageFeatures::CreateSupportEffect`.
//! - MUST consult the stateful family modules before the fallback match, in
//!   this order: `MainThreadTesting`, `MainThreadNotebooks`, `MainThreadChat`,
//!   `MainThreadLanguageModels`, `MainThreadEditors` and `MainThreadServices`.
//!   Those modules keep registries in
//!   `ApplicationState.Feature.MainThread` (testing controllers/items/runs,
//!   notebook documents/editors/kernels/executions, chat agents/sessions/
//!   context, language-model providers/tools/requests, editor tabs/insets/
//!   decorations, and power/tunnel/MCP/speech/timeline/localization/logger/
//!   socket/comment/automation providers), fan lifecycle events out to the
//!   existing `sky://tests/*` channels, and resolve URIs through those
//!   registries before emitting editor channels.
//!   The power family (`MainThreadServices`) additionally polls the OS power
//!   state and pushes `ExtHostPower$onDidChangeOnBatteryPower`,
//!   `$onDidChangeThermalState`, `$onDidLockScreen`, `$onDidUnlockScreen`,
//!   `$onDidSuspend` and `$onDidResume` to the extension host.
//! - Refuses a method outside the claimed set with `None` (mechanism: `match`
//!   fall-through).
//!
//! ## Limits
//!
//! - The fallback match arms for methods now owned by the family modules are
//!   retained as a defensive fallback; because the family modules are
//!   consulted first, they are not reached for claimed names.
//! - GitHub, browser/CDP, network and extension-service queries still have no
//!   Mountain backend beyond the in-memory registries: GitHub returns an error
//!   result and list queries return empty typed results.
//! - `tryApplyEdits` resolves the editor id through the notebook/text editor
//!   registries; an untracked id that does not look like a URI falls back to
//!   `sky://editor/applyEdits` with the opaque id.
//! - `tryInsertSnippet` is implemented by `MainThreadEditors::TryInsertSnippet`:
//!   the snippet is expanded to plain text (placeholders to defaults, choices
//!   to the first option) and applied through `sky://editor/apply-text-edits`.
//!   The fallback arm below delegates to the same helper, so it stays
//!   behaviorally identical if the family dispatch is bypassed. Full snippet
//!   sessions (tabstop navigation, transformations, variables) are not
//!   modelled.
//! - Tab/group records are populated from extHost close/move calls; Sky's
//!   workbench tab feed is not consumed by the fallback.

/// Stateful testing family (controllers, items, runs, profiles, coverage).
pub mod MainThreadTesting;

/// Stateful notebook family (documents, editors, kernels, executions).
pub mod MainThreadNotebooks;

/// Stateful chat family (agents, sessions, context, debug, status, quotas).
pub mod MainThreadChat;

/// Stateful language-model and tool family.
pub mod MainThreadLanguageModels;

/// Stateful editor, tab and inset family.
pub mod MainThreadEditors;

/// Stateful power, tunnel, MCP, speech, timeline, localization, logger and
/// comment/automation service family.
pub mod MainThreadServices;

/// Returns `true` when `MethodName` is claimed by the `MainThread` domain.
pub fn Matches(MethodName:&str) -> bool {
	crate::EffectClaims::Claims("MainThread").contains(&MethodName)
}

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use tauri::{Emitter, Runtime};

use crate::{
	Track::Effect::{
		CreateEffectForRequest::Utilities::Params::StringAt,
		MappedEffectType::MappedEffect,
	},
	dev_log,
};

/// Reads a URI-shaped value (bare string or `UriComponents` object) into its
/// string form.
fn UriText(Value:&Value) -> String {
	match Value {
		Value::String(Text) => Text.clone(),

		Value::Object(Object) => {
			Object
				.get("external")
				.or_else(|| Object.get("value"))
				.or_else(|| Object.get("path"))
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string()
		},

		_ => String::new(),
	}
}

/// Reads the URI argument at `Index` as text.
fn UriAt(Parameters:&Value, Index:usize) -> String {
	UriText(&Parameters.get(Index).cloned().unwrap_or(Value::Null))
}

/// Estimates token count from the serialized length of a value.
fn EstimateTokens(Value:&Value) -> u64 {
	let Length = match Value {
		Value::String(Text) => Text.len(),

		_ => Value.to_string().len(),
	};

	((Length / 4) as u64).max(1)
}

/// Builds the effect for `MethodName`, or returns `None` when the method is
/// not handled.
///
/// # Errors
///
/// Returns `Err(String)` only for the operations whose backend reports a
/// failure (workspace edit application, HTTP download); all other arms return
/// a typed fallback.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {
	// Stateful families are consulted before the fallback match. Each family
	// owns a disjoint set of method names, so the first `Matches` hit answers.
	if MainThreadTesting::Matches(MethodName) {
		return MainThreadTesting::CreateEffect::<R>(MethodName, Parameters);
	}

	if MainThreadNotebooks::Matches(MethodName) {
		return MainThreadNotebooks::CreateEffect::<R>(MethodName, Parameters);
	}

	if MainThreadChat::Matches(MethodName) {
		return MainThreadChat::CreateEffect::<R>(MethodName, Parameters);
	}

	if MainThreadLanguageModels::Matches(MethodName) {
		return MainThreadLanguageModels::CreateEffect::<R>(MethodName, Parameters);
	}

	if MainThreadEditors::Matches(MethodName) {
		return MainThreadEditors::CreateEffect::<R>(MethodName, Parameters);
	}

	if MainThreadServices::Matches(MethodName) {
		return MainThreadServices::CreateEffect::<R>(MethodName, Parameters);
	}

	match MethodName {
		// ---- List queries and provider families without a Mountain
		// backend: empty arrays instead of a missing-method error. ----
		"getAiRelatedInformation"
		| "provideCustomAgents"
		| "provideHooks"
		| "provideInstructions"
		| "providePlugins"
		| "provideSkills"
		| "provideSlashCommands"
		| "getTools"
		| "selectChatModels"
		| "computeEmbeddings"
		| "getCoverageDetails"
		| "getDiffInformation"
		| "getTunnels" => {
			effect!(_run_time, { Ok(json!([])) })
		},

		// ---- Typed scalar defaults. ----
		"countTokens" => {
			effect!(_run_time, {
				Ok(json!(EstimateTokens(
					&Parameters.get(1).cloned().unwrap_or(Value::Null)
				)))
			})
		},

		"countTokensForInvocation" => {
			effect!(_run_time, {
				Ok(json!(EstimateTokens(
					&Parameters.get(1).cloned().unwrap_or(Value::Null)
				)))
			})
		},

		"getSystemIdleTime" => {
			effect!(_run_time, { Ok(json!(0)) })
		},

		"getCurrentThermalState" => {
			effect!(_run_time, { Ok(json!("unknown")) })
		},

		"getSystemIdleState" => {
			effect!(_run_time, { Ok(json!("unknown")) })
		},

		"isOnBatteryPower"
		| "isPowerSaveBlockerStarted"
		| "fileIsIgnored"
		| "hasTunnelProvider" => {
			effect!(_run_time, { Ok(json!(false)) })
		},

		"startPowerSaveBlocker" => {
			effect!(_run_time, { Ok(json!(0)) })
		},

		"stopPowerSaveBlocker" => {
			effect!(_run_time, { Ok(json!(false)) })
		},

		"openNetworkConnection" => {
			effect!(_run_time, { Ok(json!(0)) })
		},

		"openBrowserTab"
		| "readNetworkConnection"
		| "openTunnel"
		| "checkMcpServerAllowed"
		| "getTokenForProviderId"
		| "getTokenFromServerMetadata"
		| "fetchBuiltInBundleUri"
		| "computeDocumentDiff"
		| "createCommentThread"
		| "invokeTool"
		| "runAutomation"
		| "writeAutomationState" => {
			effect!(_run_time, { Ok(json!(null)) })
		},

		"fetchBundleContents" => {
			effect!(_run_time, { Ok(json!("{}")) })
		},

		// ---- Extension service and URI helpers. ----
		"asBrowserUri" | "createAppUri" => {
			effect!(_run_time, {
				Ok(Parameters.get(0).cloned().unwrap_or(Value::Null))
			})
		},

		"getExtension" => {
			effect!(_run_time, { Ok(json!(null)) })
		},

		// ---- Console / error / telemetry logging. ----
		"logExtensionHostMessage"
		| "onUnexpectedError"
		| "publicLog"
		| "publicLog2" => {
			let MethodNameOwned = MethodName.to_string();

			effect!(_run_time, {
				dev_log!(
					"cocoon",
					"[MainThread] {}: {}",
					MethodNameOwned,
					Parameters
				);

				Ok(json!(null))
			})
		},

		// ---- GitHub integration: no token/API client in Mountain. Return
		// the typed error result every GitHubResultDto caller handles. ----
		"createGist"
		| "createGitHubPullRequest"
		| "createGitHubRepository"
		| "forkGitHubRepository"
		| "getAnonymousClient"
		| "getClient"
		| "getGist"
		| "getGitHubCommitAuthor"
		| "getGitHubRepository"
		| "getGitHubRepositoryViewerInfo"
		| "getGitHubUser"
		| "listGitHubAssignableUsers"
		| "listGitHubBranches"
		| "listGitHubPullRequests"
		| "listGitHubRepositories"
		| "listGitHubRulesetConnection"
		| "searchGitHubRepositories" => {
			effect!(_run_time, {
				Ok(json!({
					"kind": "error",
					"error": {
						"code": "unknown",
						"message": "GitHub integration is not available in Mountain",
					},
				}))
			})
		},

		"releaseClient" => {
			effect!(_run_time, { Ok(json!(null)) })
		},

		// ---- Bulk edits: apply through Sky's workspace edit round trip. ----
		"tryApplyWorkspaceEdit" => {
			effect!(run_time, {
				let Payload = Parameters.get(0).cloned().unwrap_or(Value::Null);

				match crate::Environment::UserInterfaceProvider::SendUserInterfaceRequest(
					&run_time.Environment,

					"sky://workspace/applyEdit",

					Payload,
				)
				.await
				{
					Ok(Value_) => Ok(json!(Value_.as_bool().unwrap_or(true))),

					Err(Error) => {
						dev_log!(
							"ipc",

							"warn: [tryApplyWorkspaceEdit] Sky did not \
							 answer ({:?}); returning false",
							Error
						);

						Ok(json!(false))
					},
				}
			})
		},

		"tryApplyWorkspaceEditSequence" => {
			effect!(run_time, {
				let Steps = Parameters
					.get(0)
					.and_then(Value::as_array)
					.cloned()
					.unwrap_or_default();

				let mut Applied = true;

				for Step in Steps {
					let Payload = Step.get("edit").cloned().unwrap_or(Step);

					match crate::Environment::UserInterfaceProvider::SendUserInterfaceRequest(
						&run_time.Environment,

						"sky://workspace/applyEdit",

						Payload,
					)
					.await
					{
						Ok(Value_) => {
							if Value_.as_bool() == Some(false) {
								Applied = false;

								break;
							}
						},

						Err(Error) => {
							dev_log!(
								"ipc",

								"warn: [tryApplyWorkspaceEditSequence] \
								 step failed ({:?})",
								Error
							);

							Applied = false;

							break;
						},
					}
				}

				Ok(json!(Applied))
			})
		},

		// ---- Text editors: route the operations Sky supports. ----
		"registerTextEditorDecorationType" => {
			effect!(run_time, {
				let Key = Parameters
					.get(1)
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				let Options =
					Parameters.get(2).cloned().unwrap_or_else(|| json!({}));

				let _ = run_time.Environment.ApplicationHandle.emit_to(
					"main",
					"sky://decoration/createTextEditorDecorationType",
					json!({ "batch": [{ "key": Key, "options": Options }] }),
				);

				Ok(json!(null))
			})
		},

		"removeTextEditorDecorationType" => {
			effect!(run_time, {
				let Key = Parameters
					.get(0)
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				let _ = run_time.Environment.ApplicationHandle.emit_to(
					"main",
					"sky://decoration/disposeTextEditorDecorationType",
					json!({ "batch": [{ "key": Key }] }),
				);

				Ok(json!(null))
			})
		},

		"trySetDecorations" | "trySetDecorationsFast" => {
			effect!(run_time, {
				let ID = StringAt(&Parameters, 0);

				let Key = Parameters
					.get(1)
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				let Ranges =
					Parameters.get(2).cloned().unwrap_or_else(|| json!([]));

				let _ = run_time.Environment.ApplicationHandle.emit_to(
					"main",
					"sky://decoration/set-ranges",
					json!({
						"batch": [{
							"decorationTypeKey": Key,
							"uri": ID,
							"rangesOrOptions": Ranges,
						}],
					}),
				);

				Ok(json!(null))
			})
		},

		"tryRevealRange" => {
			effect!(run_time, {
				let _ = run_time.Environment.ApplicationHandle.emit_to(
					"main",
					"sky://editor/revealRange",
					json!({
						"id": Parameters.get(0).cloned().unwrap_or(Value::Null),
						"range": Parameters.get(1).cloned().unwrap_or(Value::Null),
						"revealType": Parameters.get(2).cloned().unwrap_or(Value::Null),
					}),
				);

				Ok(json!(null))
			})
		},

		"tryApplyEdits" => {
			effect!(run_time, {
				let URI = StringAt(&Parameters, 0);

				let Edits =
					Parameters.get(2).cloned().unwrap_or_else(|| json!([]));

				match run_time.Environment.ApplicationHandle.emit_to(
					"main",
					"sky://editor/applyEdits",
					json!({ "edits": Edits, "uri": URI }),
				) {
					Ok(()) => Ok(json!(true)),

					Err(Error) => {
						dev_log!(
							"ipc",
							"warn: [tryApplyEdits] emit failed: {}",
							Error
						);

						Ok(json!(false))
					},
				}
			})
		},

		"tryInsertSnippet" => {
			effect!(run_time, {
				MainThreadEditors::TryInsertSnippet(&run_time, &Parameters)
			})
		},

		"tryHideEditor" | "trySetOptions" | "trySetSelections"
		| "tryShowEditor" => {
			effect!(_run_time, { Ok(json!(null)) })
		},

		// ---- Editor tabs: no tab-id registry in Mountain. ----
		"closeTab" | "closeGroup" => {
			let MethodNameOwned = MethodName.to_string();

			effect!(_run_time, {
				dev_log!(
					"ipc",
					"warn: [{}] tab ids are not tracked by Mountain; \
					 returning false",
					MethodNameOwned
				);

				Ok(json!(false))
			})
		},

		"moveTab" => {
			effect!(_run_time, { Ok(json!(null)) })
		},

		// ---- Progress: map the MainThread progress handles to the Sky
		// progress channels. ----
		"startProgress" => {
			effect!(run_time, {
				let Options =
					Parameters.get(1).cloned().unwrap_or_else(|| json!({}));

				crate::RPC::CocoonService::GenericNotification::SkyEmit::ProgressStart::Fn(
					json!({
						"id": Parameters.get(0).cloned().unwrap_or(Value::Null),
						"title": Options.get("title").cloned().unwrap_or(Value::Null),
						"location": Options.get("location").cloned().unwrap_or(Value::Null),
						"cancellable": Options.get("cancellable").and_then(Value::as_bool).unwrap_or(false),
					}),

					&run_time.Environment,
				);

				Ok(json!(null))
			})
		},

		"progressReport" => {
			effect!(run_time, {
				let Step =
					Parameters.get(1).cloned().unwrap_or_else(|| json!({}));

				crate::RPC::CocoonService::GenericNotification::SkyEmit::ProgressUpdate::Fn(
					json!({
						"id": Parameters.get(0).cloned().unwrap_or(Value::Null),
						"message": Step.get("message").cloned().unwrap_or(Value::Null),
						"increment": Step.get("increment").cloned().unwrap_or(Value::Null),
					}),

					&run_time.Environment,
				);

				Ok(json!(null))
			})
		},

		"progressEnd" => {
			effect!(run_time, {
				crate::RPC::CocoonService::GenericNotification::SkyEmit::ProgressComplete::Fn(
					json!({ "id": Parameters.get(0).cloned().unwrap_or(Value::Null) }),

					&run_time.Environment,
				);

				Ok(json!(null))
			})
		},

		// ---- Editor insets: bridge the webview-like operations to Sky's
		// webview channels; creation/disposal have no inset channel. ----
		"MainThreadEditorInsetsShape.postMessage" => {
			effect!(run_time, {
				let Handle = Parameters.get(0).cloned().unwrap_or(Value::Null);

				let Message = Parameters.get(1).cloned().unwrap_or(Value::Null);

				// Editor insets share the webview message envelope: a
				// `{ message, buffers | transfer | arrayBuffers }` wrapper is
				// split, and a raw byte array is base64-encoded into the
				// `buffers` list so Sky revives binary payloads instead of
				// posting a number array as the message.
				let (MessageValue, Buffers) = match &Message {
					Value::Object(Object)
						if Object.contains_key("message")
							&& (Object.contains_key("buffers")
								|| Object.contains_key("transfer")
								|| Object.contains_key("arrayBuffers")) =>
					{
						(
							Object
								.get("message")
								.cloned()
								.unwrap_or(Value::Null),
							Object
								.get("buffers")
								.or_else(|| Object.get("transfer"))
								.or_else(|| Object.get("arrayBuffers"))
								.cloned()
								.unwrap_or_else(|| json!([])),
						)
					},

					Value::Array(Items)
						if !Items.is_empty()
							&& Items.iter().all(|Item| {
								Item.as_u64()
									.map(|N| N <= 255)
									.unwrap_or(false)
							}) =>
					{
						let Bytes:Vec<u8> = Items
							.iter()
							.filter_map(|Item| {
								Item.as_u64().map(|N| N as u8)
							})
							.collect();

						(
							Value::Null,
							json!([STANDARD.encode(Bytes)]),
						)
					},

					_ => (Message.clone(), json!([])),
				};

				match run_time.Environment.ApplicationHandle.emit_to(
					"main",
					"sky://webview/post-message",
					json!({
						"handle": Handle,
						"message": MessageValue,
						"buffers": Buffers
					}),
				) {
					Ok(()) => Ok(json!(true)),

					Err(_) => Ok(json!(false)),
				}
			})
		},

		"MainThreadEditorInsetsShape.setHtml" => {
			effect!(run_time, {
				let Handle = Parameters.get(0).cloned().unwrap_or(Value::Null);

				let HTML = Parameters.get(1).cloned().unwrap_or(Value::Null);

				let _ = run_time.Environment.ApplicationHandle.emit_to(
					"main",
					"sky://webview/set-html",
					json!({ "handle": Handle, "html": HTML }),
				);

				Ok(json!(null))
			})
		},

		"MainThreadEditorInsetsShape.setOptions" => {
			effect!(run_time, {
				let Handle = Parameters.get(0).cloned().unwrap_or(Value::Null);

				let Options = Parameters.get(1).cloned().unwrap_or(Value::Null);

				let _ = run_time.Environment.ApplicationHandle.emit_to(
					"main",
					"sky://webview/setOptions",
					json!({ "handle": Handle, "options": Options }),
				);

				Ok(json!(null))
			})
		},

		"createEditorInset" | "disposeEditorInset" => {
			effect!(_run_time, { Ok(json!(null)) })
		},

		// ---- Custom editors: text editor providers share the custom-editor
		// registration payload. ----
		"registerTextEditorProvider" => {
			super::Webview::CreateEffect::<R>(
				"registerCustomEditorProvider",
				Parameters,
			)
		},

		// ---- Notebook documents/editors. ----
		"tryCreateNotebook" => {
			effect!(_run_time, {
				let Stamp = std::time::SystemTime::now()
					.duration_since(std::time::UNIX_EPOCH)
					.map(|D| D.as_millis())
					.unwrap_or(0);

				Ok(json!({
					"scheme": "untitled",
					"path": format!("/Untitled-{}.ipynb", Stamp),
				}))
			})
		},

		"tryOpenNotebook" => {
			effect!(_run_time, {
				Ok(Parameters.get(0).cloned().unwrap_or(Value::Null))
			})
		},

		"trySaveNotebook" => {
			effect!(run_time, {
				let URI = Parameters.get(0).cloned().unwrap_or(Value::Null);

				match crate::Environment::UserInterfaceProvider::SendUserInterfaceRequest(
					&run_time.Environment,

					"sky://workspace/save",

					URI,
				)
				.await
				{
					Ok(_) => Ok(json!(true)),

					Err(Error) => {
						dev_log!(
							"ipc",

							"warn: [trySaveNotebook] Sky did not answer \
							 ({:?}); returning false",
							Error
						);

						Ok(json!(false))
					},
				}
			})
		},

		"tryShowNotebookDocument" => {
			effect!(run_time, {
				let URI = Parameters.get(0).cloned().unwrap_or(Value::Null);

				let _ = run_time.Environment.ApplicationHandle.emit(
					"sky://editor/openDocument",
					json!({
						"preserveFocus": false,
						"uri": URI,
						"viewColumn": Value::Null,
					}),
				);

				Ok(json!(StringAt(&Parameters, 0)))
			})
		},

		"MainThreadNotebookKernelsShape.postMessage"
		| "MainThreadNotebookRenderersShape.postMessage" => {
			let MethodNameOwned = MethodName.to_string();

			effect!(_run_time, {
				dev_log!(
					"notebook",
					"warn: [{}] no notebook webview channel; returning \
					 false",
					MethodNameOwned
				);

				Ok(json!(false))
			})
		},

		// ---- Testing: mint a run id; coverage is empty. ----
		"runTests" => {
			effect!(_run_time, {
				let Stamp = std::time::SystemTime::now()
					.duration_since(std::time::UNIX_EPOCH)
					.map(|D| D.as_millis())
					.unwrap_or(0);

				Ok(json!(format!("test-run-{}", Stamp)))
			})
		},

		// ---- Download service: fetch through HTTP and write the target. ----
		"download" => {
			effect!(_run_time, {
				let Source = UriAt(&Parameters, 0);

				let Target = UriAt(&Parameters, 1);

				if Source.is_empty() || Target.is_empty() {
					return Err(
						"download: missing source or target URI".to_string()
					);
				}

				let Response =
					reqwest::get(Source.as_str()).await.map_err(|Error| {
						format!("download: request failed: {}", Error)
					})?;

				let Bytes = Response.bytes().await.map_err(|Error| {
					format!("download: body read failed: {}", Error)
				})?;

				let Path =
					crate::IPC::URIComponents::FromFilePath::ToPath(&Target);

				if let Some(Parent) = Path.parent() {
					let _ = tokio::fs::create_dir_all(Parent).await;
				}

				tokio::fs::write(&Path, &Bytes).await.map_err(|Error| {
					format!("download: write failed: {}", Error)
				})?;

				Ok(json!(null))
			})
		},

		// ---- Everything else is an event, registration or state update
		// with no Mountain backend: acknowledge with `null`. ----
		"registerAiEmbeddingVectorProvider"
		| "unregisterAiEmbeddingVectorProvider"
		| "registerAiRelatedInformationProvider"
		| "unregisterAiRelatedInformationProvider"
		| "handleSearchResult"
		| "registerAiSettingsSearchProvider"
		| "unregisterAiSettingsSearchProvider"
		| "closeBrowserTab"
		| "closeCDPSession"
		| "sendCDPMessage"
		| "startCDPSession"
		| "closeNetworkConnection"
		| "endNetworkConnection"
		| "writeNetworkConnection"
		| "onDidChangeCustomizations"
		| "onDidChangePromptFiles"
		| "registerAgent"
		| "registerAgentCompletionsProvider"
		| "registerChatParticipantDetectionProvider"
		| "registerChatSessionCustomizationProvider"
		| "registerPromptFileProvider"
		| "transferActiveChatSession"
		| "unregisterAgent"
		| "unregisterAgentCompletionsProvider"
		| "unregisterChatParticipantDetectionProvider"
		| "unregisterChatSessionCustomizationProvider"
		| "unregisterPromptFileProvider"
		| "updateAgent"
		| "disableAutomation"
		| "onDidChangeDetails"
		| "onDidChangeIntegration"
		| "onDidChangeProvider"
		| "reconcileAutomationRun"
		| "registerProvider"
		| "executeChatContextItemCommand"
		| "registerChatExplicitContextProvider"
		| "registerChatResourceContextProvider"
		| "registerChatWorkspaceContextProvider"
		| "unregisterChatContextProvider"
		| "updateWorkspaceContextItems"
		| "acceptChatDebugEvent"
		| "registerChatDebugLogProvider"
		| "subscribeToCoreDebugEvents"
		| "unregisterChatDebugLogProvider"
		| "unsubscribeFromCoreDebugEvents"
		| "disposeNotification"
		| "setNotification"
		| "registerChatOutputRenderer"
		| "unregisterChatOutputRenderer"
		| "updateQuotas"
		| "addOrUpdateChatSessionItem"
		| "handleAnchorResolve"
		| "handleProgressChunk"
		| "handleProgressComplete"
		| "onDidChangeChatSessionOptions"
		| "onDidChangeChatSessionProviderOptions"
		| "onDidCommitChatSessionItem"
		| "registerChatSessionContentProvider"
		| "registerChatSessionItemController"
		| "unregisterChatSessionContentProvider"
		| "unregisterChatSessionItemController"
		| "updateChatSessionInputState"
		| "updateChatSessionItemControllerCapabilities"
		| "updateChatSessionItems"
		| "disposeEntry"
		| "setEntry"
		| "handleProgress"
		| "registerCodeMapperProvider"
		| "unregisterCodeMapperProvider"
		| "deleteCommentThread"
		| "hideCommentThread"
		| "registerCommentController"
		| "revealCommentThread"
		| "unregisterCommentController"
		| "updateCommentControllerFeatures"
		| "updateCommentThread"
		| "updateCommentingRanges"
		| "createCommentThreadsView"
		| "disposeCommentThreadsView"
		| "runCommentThreadAction"
		| "onContentChange"
		| "onDidChangeCustomEditorOutline"
		| "onDidChangeCustomTextEditorSelection"
		| "onDidEdit"
		| "acceptLinkPresentationProviderData"
		| "createLinkPresentationWatcher"
		| "disposeLinkPresentationWatcher"
		| "registerLinkPresentationProvider"
		| "unregisterLinkPresentationProvider"
		| "onVirtualDocumentChange"
		| "registerEmbeddingProvider"
		| "unregisterEmbeddingProvider"
		| "acquireExtensionLock"
		| "activateExtension"
		| "onDidActivateExtension"
		| "onExtensionActivationError"
		| "onExtensionRuntimeError"
		| "onWillActivateExtension"
		| "releaseExtensionLock"
		| "setPerformanceMarks"
		| "registerResourceLabelFormatter"
		| "unregisterResourceLabelFormatter"
		| "cancelLanguageModelChatRequest"
		| "onLMProviderChange"
		| "registerFileIgnoreProvider"
		| "registerLanguageModelProvider"
		| "reportResponseDone"
		| "reportResponsePart"
		| "tryStartChatRequest"
		| "unregisterFileIgnoreProvider"
		| "acceptToolProgress"
		| "registerTool"
		| "registerToolWithDefinition"
		| "unregisterTool"
		| "createLogger"
		| "deregisterLogger"
		| "flush"
		| "log"
		| "registerLogger"
		| "setVisibility"
		| "onDidManagedSocketClose"
		| "onDidManagedSocketEnd"
		| "onDidManagedSocketHaveData"
		| "registerSocketFactory"
		| "unregisterSocketFactory"
		| "deleteMcpCollection"
		| "logMcpAuthSetup"
		| "onDidChangeState"
		| "onDidPublishLog"
		| "onDidReceiveMessage"
		| "upsertMcpCollection"
		| "addKernel"
		| "addKernelDetectionTask"
		| "addKernelSourceActionProvider"
		| "beginNotebookExecution"
		| "completeExecution"
		| "completeNotebookExecution"
		| "createExecution"
		| "createNotebookExecution"
		| "emitNotebookKernelSourceActionsChangeEvent"
		| "receiveVariable"
		| "removeKernel"
		| "removeKernelDetectionTask"
		| "removeKernelSourceActionProvider"
		| "updateExecution"
		| "updateKernel"
		| "updateNotebookPriority"
		| "variablesUpdated"
		| "emitCellStatusBarEvent"
		| "registerNotebookCellStatusBarItemProvider"
		| "registerNotebookSerializer"
		| "unregisterNotebookCellStatusBarItemProvider"
		| "unregisterNotebookSerializer"
		| "registerProfileContentHandler"
		| "unregisterProfileContentHandler"
		| "registerRemoteAgentHost"
		| "unregisterRemoteAgentHost"
		| "registerShareProvider"
		| "unregisterShareProvider"
		| "emitKeywordRecognitionEvent"
		| "emitSpeechToTextEvent"
		| "emitTextToSpeechEvent"
		| "registerVoiceLiveSessionProvider"
		| "addTestsToRun"
		| "appendCoverage"
		| "appendOutputToRun"
		| "appendTestMessagesInRun"
		| "applyTestRunUpdates"
		| "finishedExtensionTestRun"
		| "finishedTestRunTask"
		| "markTestRetired"
		| "publishDiff"
		| "publishTestRunProfile"
		| "registerTestController"
		| "removeTestProfile"
		| "startedExtensionTestRun"
		| "startedTestRunTask"
		| "subscribeToDiffs"
		| "unregisterTestController"
		| "unsubscribeFromDiffs"
		| "updateController"
		| "updateTestRunConfig"
		| "updateTestStateInRun"
		| "emitTimelineChangeEvent"
		| "emitWorkspaceTimelineChangeEvent"
		| "registerTimelineProvider"
		| "registerWorkspaceTimelineProvider"
		| "unregisterTimelineProvider"
		| "unregisterWorkspaceTimelineProvider"
		| "closeTunnel"
		| "onFoundNewCandidates"
		| "registerPortsAttributesProvider"
		| "setCandidateFilter"
		| "setCandidatePortSource"
		| "setRemoteTunnelService"
		| "setTunnelProvider"
		| "unregisterPortsAttributesProvider"
		| "registerUriOpener"
		| "unregisterUriOpener" => {
			effect!(run_time, {
				let _ = run_time;

				Ok(json!(null))
			})
		},

		// MainThreadLanguageFeaturesShape camelCase registrations delegate to
		// the shared provider-registration effect.
		"registerCallHierarchyProvider"
		| "registerCodeActionSupport"
		| "registerCodeLensSupport"
		| "registerCompletionsProvider"
		| "registerDeclarationSupport"
		| "registerDefinitionSupport"
		| "registerDocumentColorProvider"
		| "registerDocumentFormattingSupport"
		| "registerDocumentHighlightProvider"
		| "registerDocumentLinkProvider"
		| "registerDocumentOnDropEditProvider"
		| "registerDocumentRangeSemanticTokensProvider"
		| "registerDocumentSemanticTokensProvider"
		| "registerDocumentSymbolProvider"
		| "registerEvaluatableExpressionProvider"
		| "registerFoldingRangeProvider"
		| "registerHoverProvider"
		| "registerImplementationSupport"
		| "registerInlayHintsProvider"
		| "registerInlineCompletionsSupport"
		| "registerInlineValuesProvider"
		| "registerLinkedEditingRangeProvider"
		| "registerMultiDocumentHighlightProvider"
		| "registerNavigateTypeSupport"
		| "registerNewSymbolNamesProvider"
		| "registerOnTypeFormattingSupport"
		| "registerPasteEditProvider"
		| "registerRangeFormattingSupport"
		| "registerReferenceSupport"
		| "registerRenameSupport"
		| "registerSelectionRangeProvider"
		| "registerSignatureHelpProvider"
		| "registerStructuralDiffProvider"
		| "registerTypeDefinitionSupport"
		| "registerTypeHierarchyProvider" => {
			super::LanguageFeatures::CreateMainThreadRegistration(
				&Parameters,
				MethodName,
			)
		},

		// MainThreadLanguageFeaturesShape support methods (events, file-data
		// resolvers, unregister and $provide*/$prepare* invocations) delegate
		// to the language-feature support handler.
		"emitCodeLensEvent"
		| "emitDocumentRangeSemanticTokensEvent"
		| "emitDocumentSemanticTokensEvent"
		| "emitFoldingRangeEvent"
		| "emitInlayHintsEvent"
		| "emitInlineCompletionModelInfoChange"
		| "emitInlineCompletionProviderOptionsChange"
		| "emitInlineCompletionsChange"
		| "emitInlineValuesEvent"
		| "prepareCallHierarchy"
		| "prepareDocumentPaste"
		| "prepareRename"
		| "prepareTypeHierarchy"
		| "provideCallHierarchyIncomingCalls"
		| "provideCallHierarchyOutgoingCalls"
		| "provideCodeActions"
		| "provideCodeLenses"
		| "provideColorPresentations"
		| "provideCompletionItems"
		| "provideDeclaration"
		| "provideDefinition"
		| "provideDocumentColors"
		| "provideDocumentFormattingEdits"
		| "provideDocumentHighlights"
		| "provideDocumentLinks"
		| "provideDocumentOnDropEdits"
		| "provideDocumentRangeFormattingEdits"
		| "provideDocumentRangeSemanticTokens"
		| "provideDocumentRangesFormattingEdits"
		| "provideDocumentSemanticTokens"
		| "provideDocumentSymbols"
		| "provideEvaluatableExpression"
		| "provideFoldingRanges"
		| "provideHover"
		| "provideImplementation"
		| "provideInlayHints"
		| "provideInlineCompletionItems"
		| "provideInlineValues"
		| "provideLinkedEditingRanges"
		| "provideMultiDocumentHighlights"
		| "provideNewSymbolNames"
		| "provideOnTypeFormattingEdits"
		| "providePasteEdits"
		| "provideReferences"
		| "provideRenameEdits"
		| "provideSelectionRanges"
		| "provideSemanticTokensFull"
		| "provideSignatureHelp"
		| "provideStructuralDiff"
		| "provideTypeDefinition"
		| "provideTypeHierarchySubtypes"
		| "provideTypeHierarchySupertypes"
		| "provideWorkspaceSymbols"
		| "resolveDocumentOnDropFileData"
		| "resolvePasteFileData"
		| "unregister" => {
			super::LanguageFeatures::CreateSupportEffect::<R>(
				MethodName, Parameters,
			)
		},

		_ => None,
	}
}
