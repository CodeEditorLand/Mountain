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
//!   `MountainForward=false`), handled by the two remaining live family modules
//!   (`MainThreadTesting::cancelExtensionTestRun` and
//!   `MainThreadLanguageModels::startAISettingsSearch`), or delegated to
//!   `LanguageFeatures::CreateSupportEffect::Fn` (mechanism: family predicates
//!   and the `match` arms below).
//! - MUST consult the live family modules before the fallback match, in this
//!   order: `Families::MainThreadTesting` and
//!   `Families::MainThreadLanguageModels`. They keep the testing cancel command
//!   and the AI settings-search trigger reachable; their state stays in
//!   `ApplicationState.Feature.MainThread`.
//! - Refuses a method outside the claimed set with `None` (mechanism: `match`
//!   fall-through).
//!
//! ## Limits
//!
//! - The refused notebook, editor/tab/inset, service, chat and other
//!   language-model families were deleted: every one of their wire methods is
//!   stock-renderer-owned (`MountainForward=false`) and refused by the
//!   generated ownership gate. Their helper/state submodules stay declared by
//!   their family routers where other owners call them.
//! - Stock-owned local arms covered by a generated MainThread ownership row
//!   were deleted; the ownership gate in `CreateEffectForRequest::Fn` refuses
//!   those wire methods first.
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
pub fn Fn<R: Runtime>(
	MethodName: &str,

	Parameters: Value,
) -> Option<Result<MappedEffect, String>> {
	// Stateful families are consulted before the fallback match. Each family
	// owns a disjoint set of method names, so the first `Matches` hit answers.
	if Families::MainThreadTesting::Matches::Fn(MethodName) {
		return Families::MainThreadTesting::CreateEffect::Fn::<R>(
			MethodName, Parameters,
		);
	}

	if Families::MainThreadLanguageModels::Matches::Fn(MethodName) {
		return Families::MainThreadLanguageModels::CreateEffect::Fn::<R>(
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

use crate::Track::Effect::MappedEffectType::MappedEffect::MappedEffectTypeMappedEffect as MappedEffect;
use super::Families;
