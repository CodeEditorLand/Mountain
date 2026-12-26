//! # LibraryMountain::Environment::Language: language provider group
//!
//! ## Contract
//!
//! - Declares the `{cat}` provider modules: `LanguageFeatureProvider`,
//!   `LanguageModelProvider`, `LocalizationProvider`, `KeybindingProvider`,
//!   `ChatProvider`, `CommentsProvider`, `AuthenticationProvider`,
//!   `SecretProvider`.
//! - `MUST` keep each provider at its declared module path; the module tree is
//!   the provider registry.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its provider.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// `LanguageFeatureProviderRegistry`: dispatches LSP-like language features.
pub mod LanguageFeatureProvider;

/// `LanguageModelProvider`: implements `LanguageModel::Trait` over the
/// language-model, tool, embedding and ignore-provider registries.
pub mod LanguageModelProvider;

/// `LocalizationProvider`: implements `Localization::Trait` over the
/// localization bundle registry and extension `l10n` directories.
pub mod LocalizationProvider;

/// `Keybinding::Trait`: resolves keybinding contributions and chord
/// sequences.
pub mod KeybindingProvider;

/// `ChatProvider`: implements `Chat::Trait` over the MainThread chat and
/// service registries.
pub mod ChatProvider;

/// `CommentsProvider`: implements `Comments::Trait` over the comment
/// controller/thread registries.
pub mod CommentsProvider;

/// `AuthenticationProvider`: implements `Authentication::Trait` over the
/// authentication provider/session registries and the ext-host reverse routes.
pub mod AuthenticationProvider;

/// `SecretProvider`: implements `Secret::Provider::Trait`.
pub mod SecretProvider;

/// Detached embedding model-set refresh scheduled after a synchronous
/// `EmbeddingProviders` prune.
pub mod EmbeddingProviderRefresh;

/// Opt-in provider/language-feature operation proactors and coverage.
#[cfg(feature = "ReactorProviders")]
pub mod ReactorProviders;
