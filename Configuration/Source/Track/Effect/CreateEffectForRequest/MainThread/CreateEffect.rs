//! # CreateEffectForRequest::MainThread::CreateEffect: MainThread* shape fallback effect constructor
//!
//! ## Contract
//!
//! - `Fn<R:Runtime>(&str, Value) -> Option<Result<MappedEffect, String>>`:
//!   builds the effect for every claimed method, or returns `None` when the
//!   method is not handled.
//! - MUST answer awaited calls with a typed result rather than an unknown
//!   method error: every method claimed for `MainThread` is owned by one of the
//!   stateful family modules or by the remaining fallback arms here (GitHub
//!   returns its typed error result, URI helpers echo their argument,
//!   `releaseClient` acknowledges with `null`).
//! - MUST route where a real backend exists: workspace edits go through
//!   `sky://workspace/applyEdit`, progress through the progress Sky-emits,
//!   `registerTextEditorProvider` through the Webview domain, `download`
//!   through HTTP. Language-feature registrations and support methods delegate
//!   to `LanguageFeatures::CreateMainThreadRegistration::Fn` and
//!   `LanguageFeatures::CreateSupportEffect::Fn`.
//! - MUST consult the stateful family modules before the fallback match, in
//!   this order: `Families::MainThreadTesting`,
//!   `Families::MainThreadNotebooks`, `Families::MainThreadChat`,
//!   `Families::MainThreadLanguageModels`, `Families::MainThreadEditors` and
//!   `Families::MainThreadServices`. Those modules keep registries in
//!   `ApplicationState.Feature.MainThread` (testing controllers/items/runs,
//!   notebook documents/editors/kernels/executions, chat agents/sessions/
//!   context, language-model providers/tools/requests, editor tabs/insets/
//!   decorations, and power/tunnel/MCP/speech/timeline/localization/logger/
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
//!   error result every `GitHubResultDTO` caller handles.
//! - Shared handle/argument/clock/reverse-request helpers live in
//!   `MainThread::Utilities`; the URI reader used by `download` lives in
//!   `MainThread::URIText` and `MainThread::URIAt` because `download` accepts
//!   both a bare string and a `URIComponents` object.

/// Builds the effect for `MethodName`, or returns `None` when the method is
/// not handled.
///
/// # Errors
///
/// Returns `Err(String)` only for the operations whose backend reports a
/// failure (workspace edit application, HTTP download); all other arms return
/// a typed fallback.
pub fn Fn<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {
	// Stateful families are consulted before the fallback match. Each family
	// owns a disjoint set of method names, so the first `Matches` hit answers.
	if Families::MainThreadTesting::Matches::Fn(MethodName) {
		return Families::MainThreadTesting::CreateEffect::Fn::<R>(
			MethodName, Parameters,
		);
	}

	if Families::MainThreadNotebooks::Matches::Fn(MethodName) {
		return Families::MainThreadNotebooks::CreateEffect::Fn::<R>(
			MethodName, Parameters,
		);
	}

	if Families::MainThreadChat::Matches::Fn(MethodName) {
		return Families::MainThreadChat::CreateEffect::Fn::<R>(
			MethodName, Parameters,
		);
	}

	if Families::MainThreadLanguageModels::Matches::Fn(MethodName) {
		return Families::MainThreadLanguageModels::CreateEffect::Fn::<R>(
			MethodName, Parameters,
		);
	}

	if Families::MainThreadEditors::Matches::Fn(MethodName) {
		return Families::MainThreadEditors::CreateEffect::Fn::<R>(
			MethodName, Parameters,
		);
	}

	if Families::MainThreadServices::Matches::Fn(MethodName) {
		return Families::MainThreadServices::CreateEffect::Fn::<R>(
			MethodName, Parameters,
		);
	}

	match MethodName {
		// ---- Extension service and URI helpers. ----
		"asBrowserUri" | "createAppUri" => {
			effect!(_run_time, {
				Ok(Parameters.get(0).cloned().unwrap_or(Value::Null))
			})
		},

		// ---- GitHub integration: no token/API client in Mountain. Return
		// the typed error result every GitHubResultDTO caller handles. ----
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

				match crate::Environment::UserInterfaceProvider::Request::SendUserInterfaceRequest::Fn(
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

					match crate::Environment::UserInterfaceProvider::Request::SendUserInterfaceRequest::Fn(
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

				crate::RPC::CocoonService::Protocol::GenericNotification::SkyEmit::Progress::ProgressStart::Fn(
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

				crate::RPC::CocoonService::Protocol::GenericNotification::SkyEmit::Progress::ProgressUpdate::Fn(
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
				crate::RPC::CocoonService::Protocol::GenericNotification::SkyEmit::Progress::ProgressComplete::Fn(
					json!({ "id": Parameters.get(0).cloned().unwrap_or(Value::Null) }),

					&run_time.Environment,
				);

				Ok(json!(null))
			})
		},

		// ---- Custom editors: text editor providers share the custom-editor
		// registration payload. ----
		"registerTextEditorProvider" => {
			super::super::Webview::CreateEffect::Fn::<R>(
				"registerCustomEditorProvider",
				Parameters,
			)
		},

		// ---- Download service: fetch through HTTP and write the target. ----
		"download" => {
			effect!(_run_time, {
				let Source = URIAt(&Parameters, 0);

				let Target = URIAt(&Parameters, 1);

				if Source.is_empty() || Target.is_empty() {
					return Err(
						"download: missing source or target URI".to_string()
					);
				}

				let Response = tokio::time::timeout(
					Duration::from_secs(30),
					reqwest::get(Source.as_str()),
				)
				.await
				.map_err(|_| "download: request timed out".to_string())?
				.map_err(|Error| {
					format!("download: request failed: {}", Error)
				})?;

				let Bytes = tokio::time::timeout(
					Duration::from_secs(30),
					Response.bytes(),
				)
				.await
				.map_err(|_| "download: body read timed out".to_string())?
				.map_err(|Error| {
					format!("download: body read failed: {}", Error)
				})?;

				let Path =
					crate::VSCode::base::common::uri::URI::file::ToPath::Fn(
						&Target,
					);

				if let Some(Parent) = Path.parent() {
					tokio::fs::create_dir_all(Parent).await.map_err(
						|Error| {
							format!(
								"download: create directory {} failed: {}",
								Parent.display(),
								Error
							)
						},
					)?;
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
			super::super::LanguageFeatures::CreateMainThreadRegistration::Fn(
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
			super::super::LanguageFeatures::CreateSupportEffect::Fn::<R>(
				MethodName, Parameters,
			)
		},

		_ => None,
	}
}

use std::time::Duration;

use serde_json::{Value, json};
use tauri::Runtime;

use crate::{
	Track::Effect::MappedEffectType::MappedEffect::Type as MappedEffect,
	dev_log,
};
use super::{Families, URIAt::Fn as URIAt};
