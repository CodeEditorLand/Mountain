//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Types::Kind::FromProvider: maps a provider type to its lifecycle kind, or `None` when the provider kind has no resolve/release lifecycle tracked here

impl Kind {
	/// Maps a provider type to its lifecycle kind, or `None` when the provider
	/// kind has no resolve/release lifecycle tracked here.
	pub(crate) fn FromProvider(
		ProviderKind: ProviderType::DTOProviderType,
	) -> Option<Self> {
		Some(match ProviderKind {
			ProviderType::DTOProviderType::Completion => Kind::Completion,
			ProviderType::DTOProviderType::CodeAction => Kind::CodeAction,
			ProviderType::DTOProviderType::InlayHint => Kind::InlayHint,
			ProviderType::DTOProviderType::DocumentLink => Kind::DocumentLink,
			ProviderType::DTOProviderType::WorkspaceSymbol => {
				Kind::WorkspaceSymbol
			},
			ProviderType::DTOProviderType::DocumentPasteEdit => {
				Kind::DocumentPasteEdit
			},
			ProviderType::DTOProviderType::DocumentDropEdit => {
				Kind::DocumentDropEdit
			},
			ProviderType::DTOProviderType::CodeLens => Kind::CodeLens,
			ProviderType::DTOProviderType::InlineCompletion => {
				Kind::InlineCompletion
			},
			ProviderType::DTOProviderType::Hover => Kind::Hover,
			ProviderType::DTOProviderType::SignatureHelp => Kind::SignatureHelp,
			ProviderType::DTOProviderType::SemanticTokens
			| ProviderType::DTOProviderType::DocumentRangeSemanticTokens => {
				Kind::SemanticTokens
			},
			ProviderType::DTOProviderType::CallHierarchy => Kind::CallHierarchy,
			ProviderType::DTOProviderType::TypeHierarchy => Kind::TypeHierarchy,
			_ => return None,
		})
	}
}

use std::sync::{LazyLock, Mutex};

use Common::LanguageFeature::DTO::ProviderType;
use serde_json::Value;

use crate::dev_log;
use super::TypesKindEnum as Kind;
