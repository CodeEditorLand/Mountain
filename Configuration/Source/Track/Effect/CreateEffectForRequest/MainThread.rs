//! # CreateEffectForRequest::MainThread: MainThread* shape fallbacks
//!
//! ## Contract
//!
//! - `Matches::Fn(&str) -> bool`: true for every method the generated
//!   `EffectClaims` table claims for `MainThread`: the 44
//!   `MainThreadLanguageFeaturesShape` camelCase support methods
//!   (`prepare*`/`provide*`) plus the two live family methods
//!   `cancelExtensionTestRun` and `startAISettingsSearch`.
//! - `CreateEffect::Fn<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for every claimed method, or returns `None`
//!   when the method is not handled.
//! - MUST answer awaited calls with a typed result rather than an unknown
//!   method error: every method claimed for `MainThread` is either refused by
//!   the generated ownership gate before dispatch (its generated
//!   `MountainForward` is false), handled by the live testing/language-model
//!   families, or handled by the language-feature support arms in
//!   `CreateEffect`.
//! - MUST delegate the uncovered `prepare*`/`provide*` language-feature support
//!   methods to `LanguageFeatures::CreateSupportEffect::Fn`.
//! - MUST consult the live family modules before the fallback match, in this
//!   order: `Families::MainThreadTesting` (`cancelExtensionTestRun`) and
//!   `Families::MainThreadLanguageModels` (`startAISettingsSearch`).
//! - Refuses a method outside the claimed set with `None` (mechanism: `match`
//!   fall-through).
//! - Declares only its children: `Matches`, `CreateEffect`, `URIText`, `URIAt`,
//!   `Utilities` and the `Families` category router; this file holds no
//!   definition of its own.
//!
//! ## Limits
//!
//! - Chat, notebooks, editors, services and every other language-model wire
//!   method are stock-renderer-owned (`MountainForward=false`) and refused by
//!   the generated ownership gate; their refused `Matches`/`CreateEffect`
//!   leaves and EffectClaims rows were deleted. Their live helper/state
//!   submodules stay declared by the family routers where other owners call
//!   them.
//! - Stock-owned local arms covered by a generated ownership row were deleted
//!   from `CreateEffect`; the dispatcher refuses those methods before any
//!   domain runs.
//! - Shared handle/argument/clock/reverse-request helpers live in `Utilities`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// MainThread method predicate.
pub mod Matches;

/// MainThread fallback effect constructor.
pub mod CreateEffect;

/// URI-shaped value reader.
pub mod URIText;

/// Positional URI argument reader.
pub mod URIAt;

/// Shared MainThread family helpers (handle keys, argument reads, clock,
/// reverse requests).
pub mod Utilities;

/// Category router for the stateful MainThread family modules.
pub mod Families;
