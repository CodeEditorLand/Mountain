//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::LanguageFeatures::Routing::Channels::Const: Channels

/// Channels this bridge owns.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::LanguageFeatures) const Const:&[&str] = &[
	"language:provideHover",

	"language:provideCompletions",

	"language:provideDefinition",

	"language:provideTypeDefinition",

	"language:provideDeclaration",

	"language:provideImplementation",

	"language:provideReferences",

	"language:provideDocumentSymbols",

	"language:provideCodeActions",

	"language:provideCodeLenses",

	"language:provideDocumentFormattingEdits",

	"language:provideDocumentRangeFormattingEdits",

	"language:provideDocumentRangesFormattingEdits",

	"language:provideOnTypeFormattingEdits",

	"language:provideRenameEdits",

	"language:prepareRename",

	"language:provideInlayHints",

	"language:provideFoldingRanges",

	"language:provideSemanticTokens",

	"language:provideDocumentRangeSemanticTokens",

	"language:provideSignatureHelp",

	"language:provideSelectionRanges",

	"language:provideLinkedEditingRanges",

	"language:provideDocumentHighlights",

	"language:provideDocumentLinks",

	"language:provideDocumentColors",

	"language:provideColorPresentations",

	"language:provideMultiDocumentHighlights",

	"language:provideDocumentOnDropEdits",

	"language:prepareDocumentPaste",

	"language:providePasteEdits",

	"language:provideInlineValues",

	"language:provideEvaluatableExpression",

	"language:provideNewSymbolNames",

	"language:provideStructuralDiff",

	"language:provideWorkspaceSymbols",

	"language:prepareCallHierarchy",

	"language:provideCallHierarchyIncomingCalls",

	"language:provideCallHierarchyOutgoingCalls",

	"language:prepareTypeHierarchy",

	"language:provideTypeHierarchySupertypes",

	"language:provideTypeHierarchySubtypes",

	"language:resolveCompletionItem",

	"language:resolveCodeAction",

	"language:resolveInlayHint",

	"language:resolveDocumentLink",

	"language:resolveWorkspaceSymbol",

	"language:resolvePasteEdit",

	"language:resolveDropEdit",

	"language:resolveCodeLens",

	"language:releaseCompletionItems",

	"language:releaseCodeActions",

	"language:releaseInlayHints",

	"language:releaseDocumentLinks",

	"language:releaseWorkspaceSymbols",

	"language:releasePasteEdits",

	"language:releaseDocumentOnDropEdits",

	"language:releaseCodeLenses",

	"language:releaseHover",

	"language:releaseSignatureHelp",

	"language:releaseDocumentSemanticTokens",

	"language:releaseCallHierarchy",

	"language:releaseTypeHierarchy",

	"language:handleInlineCompletionDidShow",

	"language:handleInlineCompletionPartialAccept",

	"language:handleInlineCompletionEndOfLifetime",

	"language:handleInlineCompletionRejection",

	"language:freeInlineCompletionsList",

	"language:handleInlineCompletionSetCurrentModelId",

	"language:handleInlineCompletionSetProviderOption",

	"language:getRegistrationMetadata",
];

use std::sync::Arc;

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::{
		DTO::{Position, ProviderType},
		Registry::Trait as _,
	},
};

use serde::Serialize;

use serde_json::{Value, json};

use url::Url;

use crate::{
	Environment::Language::LanguageFeatureProvider::{
		FeatureMethods::Dispatch::{Forward, Resolve, Wire},
		ProviderLookup::Lookup::ProvideRawValue::Fn as ProvideRawValue,
	},
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
