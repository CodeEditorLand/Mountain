//! # CreateEffectForRequest::Languages: the language-list method
//!
//! ## Contract
//!
//! - `Matches::Fn(&str) -> bool`: true for `Languages.GetAll`, the
//!   language-configuration / language-status methods
//!   `setLanguageConfiguration`, `changeLanguage`, `setLanguageStatus` and
//!   `removeLanguageStatus`. The tokenization queries
//!   `computeFullSyntaxHighlighting` and `tokensAtPosition` are retired from
//!   Mountain's claims so the upstream `MainThreadLanguages` original serves
//!   them: `GenericRequest::Dispatcher::Routes` forwards both wire names to
//!   `GenericRequest::Languages::{ComputeFullSyntaxHighlighting,
//!   TokensAtPosition}`, which await Sky's round-trip to the upstream workbench
//!   implementation.
//! - `CreateEffect::Fn<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect that merges contributed languages from all
//!   scanned extensions into one list.
//! - `MUST` merge `aliases`, `extensions`, `filenames`, `filenamePatterns` and
//!   `mimetypes` as de-duplicated arrays and keep the first non-null
//!   `configuration`.
//! - `setLanguageConfiguration`, `changeLanguage`, `setLanguageStatus` and
//!   `removeLanguageStatus` delegate to the matching
//!   `LanguageFeature::Registry::ContractRegistryTrait` method on the run-time
//!   environment; provider errors propagate as effect error strings.
//! - `setLanguageConfiguration` also mirrors the configuration's `wordPattern`
//!   (`{ pattern, flags }` from the ext host `IRegExpDTO`) to the ext host
//!   through `MainThread::Families::MainThreadServices::SendSetWordDefinitions::Fn`
//!   (`ExtHostLanguageFeatures$setWordDefinitions([{ languageId, regexSource,
//!   regexFlags }])`) so `ExtHostDocuments` uses the real word definition.
//!   Configurations without a `wordPattern` send nothing.
//! - Refuses any other method with `Matches::Fn == false` and `CreateEffect::Fn
//!   == None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not write the merged list back or cache it; each call re-scans the
//!   extension snapshot.
//! - Skips entries with a missing or empty `id` or a non-array `languages`
//!   contribution.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Language method predicate.
#[path = "Languages/Matches.rs"]
pub mod Matches;

/// Language effect constructors.
#[path = "Languages/CreateEffect.rs"]
pub mod CreateEffect;

/// Value-to-DTO mapping helpers.
#[path = "Languages/Mapping.rs"]
pub mod Mapping;

/// Parameter readers for language-status and tokenization payloads.
#[path = "Languages/Parameters.rs"]
pub mod Parameters;
