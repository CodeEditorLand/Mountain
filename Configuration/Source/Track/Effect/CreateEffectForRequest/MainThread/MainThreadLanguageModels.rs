//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels: language-model helper family
//!
//! ## Contract
//!
//! - `Matches::Fn(&str) -> bool`: true only for the live
//!   `startAISettingsSearch` trigger.
//! - `CreateEffect::Fn<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the `startAISettingsSearch` effect and returns `None`
//!   for every other method.
//! - `MUST` keep the language-model state and helper modules live:
//!   `ApplicationState.Feature.MainThread.LanguageModels` holds providers,
//!   tools, embedding/AI provider registrations, chat requests, streamed
//!   response parts, tool invocations and settings-search results. The
//!   environment providers and other effect domains call
//!   `NotifyAuthenticationAccessChanged::Fn`,
//!   `RefreshChatModelSetForEnvironment::Fn`,
//!   `RefreshEmbeddingModelSetForEnvironment::Fn`, `Models::*`,
//!   `SettingsSearch::*` and `Values::*` directly.
//! - `MUST` keep the AI settings-search fan-out and cancellation:
//!   `startAISettingsSearch` reads `{ query, option, searchID, cancel }` or
//!   positional arguments, fans the search out through
//!   `SettingsSearch::StartAISettingsSearch::Fn` to every registered
//!   `ExtHostAiSettingsSearch$startSearch` provider, and emits
//!   `sky://aiSettingsSearch/started` (no Sky search bridge consumes it; the
//!   stock renderer's `MainThreadAiSettingsSearch` owns AI settings search). A
//!   `{ cancel: true, searchID }` dispatch records the id in the process-wide
//!   cancellation set and wakes the per-search signal so the in-flight
//!   provider request is cancelled instead of continuing to completion.
//! - Every other language-model family arm was refused by the generated
//!   MainThread ownership gate (`MountainForward=false`, stock renderer owns
//!   the wire method) and was deleted together with its `Matches` entries and
//!   EffectClaims rows.
//!
//! ## Limits
//!
//! - Only `startAISettingsSearch` is constructed here; the stock renderer owns
//!   every other language-model wire method.
//! - Emit failures are logged at warn level and never fail the effect.
//!
//! ## Schema index
//!
//! - `Matches`: live method predicate (`startAISettingsSearch`).
//! - `CreateEffect`: live effect constructor (`startAISettingsSearch`).
//! - `NotifyAuthenticationAccessChanged`: model access-list push after an
//!   internal authentication session changes.
//! - `RefreshChatModelSetForEnvironment`: environment-based chat model-set
//!   refresh wrapper.
//! - `RefreshEmbeddingModelSetForEnvironment`: environment-based embedding
//!   model-set refresh wrapper.
//! - `Models`: chat-model, embedding-model and tool helpers (`ChatModels`,
//!   `Embeddings`, `Tools`).
//! - `SettingsSearch`: AI settings-search fan-out and cancellation state
//!   (`StartAISettingsSearch`, `ReverseRequestCancellable`, `Cancellation`).
//! - `Values`: chat and embedding payload helpers.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// Language-model method predicate.
#[path = "MainThreadLanguageModels/Matches.rs"]
pub mod Matches;

/// Language-model effect constructor.
#[path = "MainThreadLanguageModels/CreateEffect.rs"]
pub mod CreateEffect;

/// Model access-list push after an internal auth-session change.
#[path = "MainThreadLanguageModels/NotifyAuthenticationAccessChanged.rs"]
pub mod NotifyAuthenticationAccessChanged;

/// Environment-based chat model-set refresh wrapper.
#[path = "MainThreadLanguageModels/RefreshChatModelSetForEnvironment.rs"]
pub mod RefreshChatModelSetForEnvironment;

/// Environment-based embedding model-set refresh wrapper.
#[path = "MainThreadLanguageModels/RefreshEmbeddingModelSetForEnvironment.rs"]
pub mod RefreshEmbeddingModelSetForEnvironment;

/// Chat-model, embedding-model and tool helpers.
#[path = "MainThreadLanguageModels/Models.rs"]
pub mod Models;

/// AI settings-search fan-out and cancellation state.
#[path = "MainThreadLanguageModels/SettingsSearch.rs"]
pub mod SettingsSearch;

/// Chat and embedding payload helpers.
#[path = "MainThreadLanguageModels/Values.rs"]
pub mod Values;
