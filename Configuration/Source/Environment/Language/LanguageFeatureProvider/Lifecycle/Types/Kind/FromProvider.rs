//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Types::Kind::FromProvider: leaf

impl Kind {

	/// Maps a provider type to its lifecycle kind, or `None` when the provider
	/// kind has no resolve/release lifecycle tracked here.
	pub(crate) fn FromProvider(
		ProviderKind:ProviderType::Enum,
	) -> Option<Self> {
		Some(match ProviderKind {
			ProviderType::Enum::Completion => Kind::Completion,
			ProviderType::Enum::CodeAction => Kind::CodeAction,
			ProviderType::Enum::InlayHint => Kind::InlayHint,
			ProviderType::Enum::DocumentLink => Kind::DocumentLink,
			ProviderType::Enum::WorkspaceSymbol => Kind::WorkspaceSymbol,
			ProviderType::Enum::DocumentPasteEdit => Kind::DocumentPasteEdit,
			ProviderType::Enum::DocumentDropEdit => Kind::DocumentDropEdit,
			ProviderType::Enum::CodeLens => Kind::CodeLens,
			ProviderType::Enum::InlineCompletion => Kind::InlineCompletion,
			ProviderType::Enum::Hover => Kind::Hover,
			ProviderType::Enum::SignatureHelp => Kind::SignatureHelp,
			ProviderType::Enum::SemanticTokens
			| ProviderType::Enum::DocumentRangeSemanticTokens => Kind::SemanticTokens,
			ProviderType::Enum::CallHierarchy => Kind::CallHierarchy,
			ProviderType::Enum::TypeHierarchy => Kind::TypeHierarchy,
			_ => return None,
		})
	}
}

use std::{
	collections::BTreeMap,
	sync::{LazyLock, Mutex},
};

use Common::LanguageFeature::DTO::ProviderType;

use serde_json::Value;

use crate::dev_log;

use super::Enum as Kind;
