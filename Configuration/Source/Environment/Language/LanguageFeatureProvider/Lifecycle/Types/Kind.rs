//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Types::Kind: the lifecycle-relevant provider kinds

/// The lifecycle-relevant provider kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum TypesKindEnum {
	/// Completion item provider (`$resolveCompletionItem`).
	Completion,

	/// Code action provider (`$resolveCodeAction`).
	CodeAction,

	/// Inlay hint provider (`$resolveInlayHint`).
	InlayHint,

	/// Document link provider (`$resolveDocumentLink`).
	DocumentLink,

	/// Workspace symbol provider (`$resolveWorkspaceSymbol`).
	WorkspaceSymbol,

	/// Document paste edit provider (`$resolvePasteEdit`).
	DocumentPasteEdit,

	/// Document drop edit provider (`$resolveDropEdit`).
	DocumentDropEdit,

	/// Code lens provider (`$resolveCodeLens`).
	CodeLens,

	/// Inline completion provider (`$handleInlineCompletion*`).
	InlineCompletion,

	/// Hover provider (`$releaseHover`).
	Hover,

	/// Signature help provider (`$releaseSignatureHelp`).
	SignatureHelp,

	/// Semantic tokens provider (`$releaseDocumentSemanticTokens`).
	SemanticTokens,

	/// Call hierarchy provider (`$releaseCallHierarchy`).
	CallHierarchy,

	/// Type hierarchy provider (`$releaseTypeHierarchy`).
	TypeHierarchy,
}

pub mod FromProvider;

use std::sync::{LazyLock, Mutex};

use Common::LanguageFeature::DTO::ProviderType;
use serde_json::Value;

use crate::dev_log;
