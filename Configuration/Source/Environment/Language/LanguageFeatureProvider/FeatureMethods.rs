//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods: feature method dispatch
//!
//! ## Contract
//!
//! - `Provide*`/`Prepare*` operations live in `Provide`/`Prepare` leaves; the
//!   `Registry::ContractRegistryTrait` impl in `LanguageFeatureProvider` calls each child's
//!   `Fn` directly.
//! - `ProvideNewSymbolNames` and `ProvideStructuralDiff` cover the two provider
//!   kinds the `Registry::ContractRegistryTrait` contract does not declare.
//! - `Resolve::Fn` owns the two-phase `$resolve*`/`$release*` callbacks and the
//!   inline-completion `$handleInlineCompletion*`/`$freeInlineCompletionsList`
//!   notifications; the resolve-capable `Provide*` modules call
//!   `Resolve::RecordAndAnnotate` so the reply carries `_providerHandle` and
//!   its cache id is recorded in `Lifecycle`.
//! - `NextRequestIdentifier::Fn() -> u64` returns the next monotonic numeric
//!   request identifier for the drop/paste edit provider calls, so the extHost
//!   can echo it in `$resolveDocumentOnDropFileData` / `$resolvePasteFileData`.
//! - Every child that sends a `Position::DTOPosition` or range to the sidecar MUST
//!   convert it through `Wire`: positions become the one-based `{lineNumber,
//!   column}` extHost wire shape and ranges become the flat one-based
//!   `{startLineNumber, startColumn, endLineNumber, endColumn}` shape
//!   (mechanism: `Wire::Position`, `Wire::Range`).
//! - `MUST` propagate child errors as `Error_Common::Enum`.
//!
//! ## Limits
//!
//! - The child modules own each operation; no wrapper adds validation, fallback
//!   or error mapping.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "FeatureMethods/Dispatch.rs"]
pub mod Dispatch;

#[path = "FeatureMethods/Prepare.rs"]
pub mod Prepare;

#[path = "FeatureMethods/Provide.rs"]
pub mod Provide;

#[path = "FeatureMethods/NextRequestIdentifier.rs"]
pub mod NextRequestIdentifier;

#[path = "FeatureMethods/RequestIdentifierCounter.rs"]
pub mod RequestIdentifierCounter;

pub use Dispatch::*;

pub use Prepare::*;

pub use Provide::*;
