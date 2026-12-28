//! # CreateEffectForRequest::MainThread::CreateEffect: MainThread* shape fallback effect constructor
//!
//! ## Contract
//!
//! - `Fn<R:Runtime>(&str, Value) -> Option<Result<MappedEffect, String>>`:
//!   builds the effect for every claimed method, or returns `None` when the
//!   method is not handled.
//! - MUST answer awaited calls with a typed result rather than an unknown
//!   method error: every method claimed for `MainThread` is either refused by
//!   the generated ownership gate before dispatch (a row with
//!   `MountainForward=false`), handled by one of the stateful family modules,
//!   or delegated to `LanguageFeatures::CreateSupportEffect::Fn` (mechanism:
//!   family predicates and the `match` arms below).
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
//! - Stock-owned local arms covered by a generated MainThread ownership row
//!   (`asBrowserUri`, `createAppUri`, the GitHub client methods,
//!   `releaseClient`, `tryApplyWorkspaceEdit`/`tryApplyWorkspaceEditSequence`,
//!   progress, `registerTextEditorProvider`, `download` and the two provider
//!   file-data resolvers) were deleted; the ownership gate in
//!   `CreateEffectForRequest::Fn` refuses those wire methods first.
//! - The remaining language-feature support arms (`prepare*`/`provide*`) have
//!   no MainThread protocol ownership row, so they stay reachable and delegate
//!   to `LanguageFeatures::CreateSupportEffect::Fn`.
//! - Shared handle/argument/clock/reverse-request helpers live in
//!   `MainThread::Utilities`.

/// Builds the effect for `MethodName`, or returns `None` when the method is
/// not handled.
///
/// # Errors
///
/// Returns `Err(String)` only when a delegated language-feature support
/// handler reports a failure; all other arms return a typed fallback.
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
		// MainThreadLanguageFeaturesShape Split support methods (file-data
		// resolvers and $provide*/$prepare* invocations) delegate to the
		// language-feature support handler. These wire names have no
		// MainThread protocol ownership row.
		"prepareCallHierarchy"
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
		| "provideWorkspaceSymbols" => {
			super::super::LanguageFeatures::CreateSupportEffect::Fn::<R>(
				MethodName, Parameters,
			)
		},

		_ => None,
	}
}

use serde_json::Value;

use tauri::Runtime;

use crate::Track::Effect::MappedEffectType::MappedEffect::Type as MappedEffect;

use super::Families;
