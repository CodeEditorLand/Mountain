//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::State::BuiltinLanguageIDs: builtin language ids every Mountain language registry starts with
//!
//! ## Contract
//!
//! - `Const`: the built-in language-id baseline Mountain's language registry
//!   starts with, read from the generated typed language-association tables
//!   (`Configuration/Generated/Fact/LanguageAssociations.rs`: every
//!   `contributes.languages[].id` of the built-in VS Code manifests plus the
//!   supplemental marketplace-only languages and the always-present `plaintext`
//!   id, sorted and deduplicated).
//!
//! ## Limits
//!
//! - No hand-maintained id list lives here; the generated table is the one
//!   source, refreshed by `Maintain LanguageAssociations`.

/// Builtin language ids every Mountain language registry starts with.
pub(crate) const Const: &[&str] =
	crate::Generated_Fact_LanguageAssociations::LANGUAGE_IDS;
