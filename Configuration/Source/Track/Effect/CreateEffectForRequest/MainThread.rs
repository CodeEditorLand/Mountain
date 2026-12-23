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
//!   method error: every method claimed for `MainThread` is owned by one of the
//!   stateful family modules or by the remaining fallback arms below (GitHub
//!   returns its typed error result, URI helpers echo their argument,
//!   `releaseClient` acknowledges with `null`).
//! - MUST route where a real backend exists: workspace edits go through
//!   `sky://workspace/applyEdit`, progress through the progress Sky-emits,
//!   `registerTextEditorProvider` through the Webview domain, `download`
//!   through HTTP. Language-feature registrations and support methods delegate
//!   to `LanguageFeatures::CreateMainThreadRegistration` and
//!   `LanguageFeatures::CreateSupportEffect`.
//! - MUST consult the stateful family modules before the fallback match, in
//!   this order: `MainThreadTesting`, `MainThreadNotebooks`, `MainThreadChat`,
//!   `MainThreadLanguageModels`, `MainThreadEditors` and `MainThreadServices`.
//!   Those modules keep registries in `ApplicationState.Feature.MainThread`
//!   (testing controllers/items/runs, notebook
//!   documents/editors/kernels/executions, chat agents/sessions/ context,
//!   language-model providers/tools/requests, editor tabs/insets/ decorations,
//!   and power/tunnel/MCP/speech/timeline/localization/logger/
//!   socket/comment/automation providers), fan lifecycle events out to the
//!   existing `sky://tests/*` channels, and resolve URIs through those
//!   registries before emitting editor channels. The power family
//!   (`MainThreadServices`) additionally polls the OS power state and pushes
//!   `ExtHostPower$onDidChangeOnBatteryPower`, `$onDidChangeThermalState`,
//!   `$onDidLockScreen`, `$onDidUnlockScreen`, `$onDidSuspend` and
//!   `$onDidResume` to the extension host.
//! - Refuses a method outside the claimed set with `None` (mechanism: `match`
//!   fall-through).
//!
//! ## Limits
//!
//! - Methods owned by the family modules are handled only there; the fallback
//!   match no longer carries duplicate arms for chat, notebook, testing,
//!   language-model, editor/tab/inset, comment or service methods.
//! - GitHub integration has no Mountain backend: the fallback returns the typed
//!   error result every `GitHubResultDto` caller handles.
//! - Shared handle/argument/clock/reverse-request helpers live in `Utilities`;
//!   the fallback keeps its own URI reader because `download` accepts both a
//!   bare string and a `UriComponents` object.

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

/// Shared MainThread family helpers (handle keys, argument reads, clock,
/// reverse requests).
pub mod Utilities;

/// Returns `true` when `MethodName` is claimed by the `MainThread` domain.
pub fn Matches(MethodName:&str) -> bool {
	crate::EffectClaims::Claims("MainThread").contains(&MethodName)
}

use serde_json::{Value, json};
use tauri::Runtime;

use crate::{Track::Effect::MappedEffectType::MappedEffect, dev_log};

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
		return MainThreadLanguageModels::CreateEffect::<R>(
			MethodName, Parameters,
		);
	}

	if MainThreadEditors::Matches(MethodName) {
		return MainThreadEditors::CreateEffect::<R>(MethodName, Parameters);
	}

	if MainThreadServices::Matches(MethodName) {
		return MainThreadServices::CreateEffect::<R>(MethodName, Parameters);
	}

	match MethodName {
		// ---- Extension service and URI helpers. ----
		"asBrowserUri" | "createAppUri" => {
			effect!(_run_time, {
				Ok(Parameters.get(0).cloned().unwrap_or(Value::Null))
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

		// ---- Custom editors: text editor providers share the custom-editor
		// registration payload. ----
		"registerTextEditorProvider" => {
			super::Webview::CreateEffect::<R>(
				"registerCustomEditorProvider",
				Parameters,
			)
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

				let Path = crate::VSCode::base::common::uri::URI::file::ToPath(
					&Target,
				);

				if let Some(Parent) = Path.parent() {
					let _ = tokio::fs::create_dir_all(Parent).await;
				}

				tokio::fs::write(&Path, &Bytes).await.map_err(|Error| {
					format!("download: write failed: {}", Error)
				})?;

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
